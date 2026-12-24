//! Deadlines, cancellation, duplicates, validation, reserves and rollback.
extern crate std;

use super::*;
use crate::types::DataKey;
use crate::{Error, Phase, Reserves, Slot};
use soroban_sdk::{
    contract, contractimpl,
    testutils::storage::{Instance as _, Persistent as _},
};

/// soroban-env-host SAC `ContractError::BalanceDeauthorizedError`.
const SAC_BALANCE_DEAUTHORIZED: u32 = 11;

#[test]
fn deadline_is_exclusive_for_trading_and_inclusive_for_expiry() {
    let w = World::new();
    let key = w.treasury(1);
    w.ef.seal(&key, &800);
    w.set_time(DEADLINE - 1);
    assert_eq!(w.ef.try_expire(&key), Err(Ok(Error::TooEarly)));
    assert_eq!(w.ef.preview(&key, &800, &7).mask, 7);

    w.set_time(DEADLINE);
    assert_eq!(
        w.ef.try_preview(&key, &800, &7),
        Err(Ok(Error::DeadlinePassed))
    );
    assert_eq!(
        w.ef.try_settle(&key, &800, &7, &7_900_000_000),
        Err(Ok(Error::DeadlinePassed))
    );
    assert_eq!(w.ef.try_cancel(&key), Err(Ok(Error::DeadlinePassed)));
    // Claims are closed until someone records the expiry.
    assert_eq!(w.ef.try_claim(&key, &0), Err(Ok(Error::WrongPhase)));

    w.ef.expire(&key);
    let order = w.ef.order(&key).unwrap();
    assert_eq!(order.phase, Phase::Expired);
    assert!(order.seal().is_some());
    assert_eq!(order.receipt(), None);
    assert_eq!(
        w.try_claim_all(&key),
        [
            Some(5_940_000_000),
            Some(3_920_000_000),
            Some(5_760_000_000)
        ]
    );
    assert_eq!(w.ef.try_claim(&key, &0), Err(Ok(Error::NoRefund)));
    assert_eq!(w.ef.try_expire(&key), Err(Ok(Error::WrongPhase)));
    assert_eq!(
        w.ef.reserves(),
        Reserves {
            owed_atoms: 0,
            balance_atoms: 0,
        }
    );
}

#[test]
fn no_funding_or_quote_after_deadline() {
    let w = World::new();
    let key = w.open(1, 1_000, FLOOR);
    w.fund(&key, 0, 600, 9_900_000);
    w.set_time(DEADLINE);
    w.quote.admin.mint(&w.buyers[1], &3_920_000_000);
    assert_eq!(
        w.ef.try_fund(&key, &1, &400, &9_800_000, &DEADLINE),
        Err(Ok(Error::DeadlinePassed))
    );
    assert_eq!(w.ef.try_quote(&key), Err(Ok(Error::DeadlinePassed)));
    // Expiry from Funding returns the one deposit.
    w.ef.expire(&key);
    assert_eq!(w.try_claim_all(&key), [Some(5_940_000_000), None, None]);
}

#[test]
fn cancel_releases_claims_without_moving_tokens() {
    let w = World::new();
    let key = w.treasury(1);
    w.ef.seal(&key, &800);
    let escrow = w.quote_bal(&w.id);
    w.ef.cancel(&key);
    assert_eq!(w.quote_bal(&w.id), escrow);
    let order = w.ef.order(&key).unwrap();
    assert_eq!(order.phase, Phase::Cancelled);
    assert!(order.seal().is_some());
    assert_eq!(
        w.ef.try_settle(&key, &800, &7, &7_900_000_000),
        Err(Ok(Error::WrongPhase))
    );
    assert_eq!(w.ef.try_cancel(&key), Err(Ok(Error::WrongPhase)));
    assert_eq!(
        w.try_claim_all(&key),
        [
            Some(5_940_000_000),
            Some(3_920_000_000),
            Some(5_760_000_000)
        ]
    );
    assert_eq!(w.base_bal(&w.seller), 1_000 * SCALE);
}

#[test]
fn duplicate_calls_are_rejected() {
    let w = World::new();
    let key = w.treasury(1);
    assert_eq!(
        w.ef.try_open(&key, &w.terms(1_000, FLOOR)),
        Err(Ok(Error::AlreadyExists))
    );
    w.quote.admin.mint(&w.buyers[0], &5_940_000_000);
    assert_eq!(
        w.ef.try_fund(&key, &0, &600, &9_900_000, &DEADLINE),
        Err(Ok(Error::SlotFunded))
    );
    w.ef.seal(&key, &800);
    assert_eq!(w.ef.try_seal(&key, &800), Err(Ok(Error::WrongPhase)));
    assert_eq!(w.ef.try_quote(&key), Err(Ok(Error::WrongPhase)));
    w.ef.settle(&key, &800, &7, &7_900_000_000);
    assert_eq!(
        w.ef.try_settle(&key, &800, &7, &7_900_000_000),
        Err(Ok(Error::WrongPhase))
    );
    assert_eq!(w.ef.try_cancel(&key), Err(Ok(Error::WrongPhase)));
    assert_eq!(w.ef.claim(&key, &1), 1_960_000_000);
    assert_eq!(w.ef.try_claim(&key, &1), Err(Ok(Error::NoRefund)));
    w.set_time(DEADLINE);
    assert_eq!(w.ef.try_expire(&key), Err(Ok(Error::WrongPhase)));
    // A terminal key is a tombstone; it cannot be reopened.
    assert_eq!(
        w.ef.try_open(&key, &w.terms(1_000, FLOOR)),
        Err(Ok(Error::AlreadyExists))
    );
}

#[test]
fn open_validates_key_bounds_deadline_and_parties() {
    let w = World::new();
    let ok = w.terms(1_000, FLOOR);
    assert_eq!(w.ef.try_open(&w.key(0), &ok), Err(Ok(Error::BadKey)));

    let mut t = ok.clone();
    t.requested = 0;
    assert_eq!(w.ef.try_open(&w.key(1), &t), Err(Ok(Error::BadQty)));
    t.requested = 1_000_001;
    assert_eq!(w.ef.try_open(&w.key(1), &t), Err(Ok(Error::BadQty)));

    let mut t = ok.clone();
    t.floor_atoms = 0;
    assert_eq!(w.ef.try_open(&w.key(1), &t), Err(Ok(Error::BadPrice)));
    t.floor_atoms = 100_000_000_001;
    assert_eq!(w.ef.try_open(&w.key(1), &t), Err(Ok(Error::BadPrice)));

    let mut t = ok.clone();
    t.expires_at = T0;
    assert_eq!(w.ef.try_open(&w.key(1), &t), Err(Ok(Error::BadDeadline)));
    t.expires_at = T0 + 5 * 86_400 + 1;
    assert_eq!(w.ef.try_open(&w.key(1), &t), Err(Ok(Error::BadDeadline)));
    t.expires_at = T0 + 5 * 86_400;
    assert_eq!(w.ef.try_open(&w.key(9), &t), Ok(Ok(())));

    let party_cases = [
        (
            w.buyers[0].clone(),
            w.buyers[0].clone(),
            w.buyers[2].clone(),
        ),
        (
            w.buyers[0].clone(),
            w.buyers[1].clone(),
            w.buyers[0].clone(),
        ),
        (w.seller.clone(), w.buyers[1].clone(), w.buyers[2].clone()),
        (w.buyers[0].clone(), w.id.clone(), w.buyers[2].clone()),
        (w.buyers[0].clone(), w.buyers[1].clone(), w.base.id.clone()),
        (w.quote.id.clone(), w.buyers[1].clone(), w.buyers[2].clone()),
    ];
    for (a, b, c) in party_cases {
        let mut t = ok.clone();
        t.buyers = Buyers { a, b, c };
        assert_eq!(w.ef.try_open(&w.key(2), &t), Err(Ok(Error::BadParty)));
    }
    assert_eq!(w.ef.order(&w.key(1)), None);
    assert_eq!(w.ef.order(&w.key(2)), None);
}

#[test]
fn fund_validates_slot_bounds_deadline_and_eligibility() {
    let w = World::new();
    let key = w.open(1, 1_000, FLOOR);
    w.quote.admin.mint(&w.buyers[0], &(10 * 5_940_000_000));
    assert_eq!(
        w.ef.try_fund(&key, &3, &600, &9_900_000, &DEADLINE),
        Err(Ok(Error::BadSlot))
    );
    assert_eq!(
        w.ef.try_fund(&key, &0, &600, &9_900_000, &(DEADLINE - 1)),
        Err(Ok(Error::BadDeadline))
    );
    assert_eq!(
        w.ef.try_fund(&key, &0, &0, &9_900_000, &DEADLINE),
        Err(Ok(Error::BadQty))
    );
    assert_eq!(
        w.ef.try_fund(&key, &0, &1_000_001, &9_900_000, &DEADLINE),
        Err(Ok(Error::BadQty))
    );
    assert_eq!(
        w.ef.try_fund(&key, &0, &600, &0, &DEADLINE),
        Err(Ok(Error::BadPrice))
    );
    w.set_base_auth(0, false);
    assert_eq!(
        w.ef.try_fund(&key, &0, &600, &9_900_000, &DEADLINE),
        Err(Ok(Error::Ineligible))
    );
    w.set_base_auth(0, true);
    assert_eq!(
        w.ef.try_fund(&w.key(77), &0, &600, &9_900_000, &DEADLINE),
        Err(Ok(Error::NotFound))
    );
    assert_eq!(
        w.ef.fund(&key, &0, &600, &9_900_000, &DEADLINE),
        5_940_000_000
    );
    assert_eq!(w.ef.reserves().owed_atoms, 5_940_000_000);
}

#[test]
fn quote_and_seal_require_a_complete_fully_eligible_book() {
    let w = World::new();
    let key = w.open(1, 1_000, FLOOR);
    w.fund(&key, 0, 600, 9_900_000);
    w.fund(&key, 1, 400, 9_800_000);
    assert_eq!(w.ef.try_quote(&key), Err(Ok(Error::Incomplete)));
    assert_eq!(w.ef.try_seal(&key, &100), Err(Ok(Error::Incomplete)));
    w.fund(&key, 2, 600, 9_600_000);
    // No early fallback: an exclusion before sealing blocks the order.
    w.set_base_auth(1, false);
    assert_eq!(w.ef.try_quote(&key), Err(Ok(Error::Ineligible)));
    assert_eq!(w.ef.try_seal(&key, &800), Err(Ok(Error::Ineligible)));
    w.set_base_auth(1, true);
    w.base.admin.set_authorized(&w.seller, &false);
    assert_eq!(w.ef.try_quote(&key), Err(Ok(Error::Ineligible)));
    w.base.admin.set_authorized(&w.seller, &true);
    assert_eq!(w.ef.try_seal(&key, &0), Err(Ok(Error::BadQty)));
    assert_eq!(w.ef.try_seal(&key, &1_001), Err(Ok(Error::BadQty)));
    assert_eq!(w.ef.seal(&key, &1).qty, 1);
}

#[test]
fn a_size_can_be_locked_before_the_seller_holds_the_asset() {
    let w = World::new();
    let key = w.treasury(1);
    w.base.token.burn(&w.seller, &(1_000 * SCALE));
    assert_eq!(w.ef.seal(&key, &800).worst_atoms, 7_760_000_000);
    // The sale itself needs the asset, for as many units as it sells.
    w.base.admin.mint(&w.seller, &(300 * SCALE));
    assert_eq!(
        w.ef.try_preview(&key, &301, &7),
        Err(Ok(Error::ShortInventory))
    );
    w.ef.settle(&key, &300, &7, &2_970_000_000);
    assert_eq!(w.base_bal(&w.seller), 0);
    assert_eq!(w.base_bal(&w.id), 0);
}

#[test]
fn no_safe_size_means_nothing_can_be_sealed() {
    let w = World::new();
    let key = w.open(1, 100, 10_000_000);
    w.fund(&key, 0, 100, 20_000_000);
    w.fund(&key, 1, 100, 5_000_000);
    w.fund(&key, 2, 100, 5_000_000);
    let s = w.ef.quote(&key);
    assert_eq!(s.q_max, 0);
    assert_eq!(s.worst_at_max, None);
    assert_eq!(w.ef.try_seal(&key, &1), Err(Ok(Error::UnsafeSize)));
}

#[test]
fn unsolicited_cash_disturbs_no_step_of_an_order() {
    let w = World::new();
    w.quote.admin.mint(&w.id, &SCALE);
    let key = w.treasury(1);
    w.ef.seal(&key, &800);
    w.ef.settle(&key, &800, &7, &7_900_000_000);
    w.ef.claim(&key, &2);
    assert_eq!(w.ef.reserves().owed_atoms, 1_960_000_000);
    assert_eq!(w.ef.reserves().balance_atoms, 1_960_000_000 + SCALE);
}

#[test]
fn unsolicited_transfer_is_surplus_not_a_bid() {
    let w = World::new();
    let key = w.open(1, 1_000, FLOOR);
    w.fund(&key, 0, 600, 9_900_000);
    let stranger = Address::generate(&w.env);
    w.quote.admin.mint(&stranger, &50_000_000);
    w.quote.token.transfer(&stranger, &w.id, &50_000_000);
    assert_eq!(
        w.ef.reserves(),
        Reserves {
            owed_atoms: 5_940_000_000,
            balance_atoms: 5_990_000_000,
        }
    );
    let order = w.ef.order(&key).unwrap();
    assert_eq!(order.book.b, Slot::Empty);
    assert_eq!(order.book.c, Slot::Empty);
    assert_eq!(w.ef.try_quote(&key), Err(Ok(Error::Incomplete)));
    // The surplus is never withdrawable through v1.
    w.set_time(DEADLINE);
    w.ef.expire(&key);
    assert_eq!(w.try_claim_all(&key), [Some(5_940_000_000), None, None]);
    assert_eq!(w.ef.reserves().balance_atoms, 50_000_000);
}

#[test]
fn failed_final_payout_rolls_back_every_trade_effect() {
    let w = World::with_restricted_quote();
    let key = w.treasury(1);
    w.ef.seal(&key, &800);
    w.set_base_auth(0, false);
    let plan = w.ef.preview(&key, &800, &7);
    assert_eq!(plan.mask, 6);
    // The seller's right to receive tUSD breaks after both tBILL deliveries
    // would have happened, at the final quote transfer.
    w.quote.admin.set_authorized(&w.seller, &false);
    let order_before = w.ef.order(&key).unwrap();
    let reserves_before = w.ef.reserves();

    let r = w.ef.try_settle(&key, &800, &6, &7_760_000_000);
    // The failure comes from the final quote transfer: SAC contract error 11
    // is BalanceDeauthorizedError on the seller's tUSD balance. The B and C
    // tBILL transfers before it had succeeded inside the same invocation.
    // SAC codes share the Error(Contract, #n) space, so the test client
    // decodes 11 into this crate's enum; check the raw code, not the name.
    match r {
        Err(Ok(e)) => assert_eq!(e as u32, SAC_BALANCE_DEAUTHORIZED),
        other => panic!("settle must fail at the payout, got {other:?}"),
    }

    assert_eq!(w.ef.order(&key).unwrap(), order_before);
    assert_eq!(w.ef.reserves(), reserves_before);
    assert_eq!(w.base_bal(&w.seller), 1_000 * SCALE);
    assert_eq!(w.base_bal(&w.buyers[1]), 0);
    assert_eq!(w.base_bal(&w.buyers[2]), 0);
    assert_eq!(w.quote_bal(&w.seller), 0);

    // Sealed state stays usable; once fixed, a fresh submission settles.
    w.quote.admin.set_authorized(&w.seller, &true);
    let receipt = w.ef.settle(&key, &800, &6, &7_760_000_000);
    assert_eq!(receipt.plan, plan);
    assert_eq!(w.quote_bal(&w.seller), 7_760_000_000);
}

#[test]
fn failed_claim_rolls_back_only_that_claim() {
    let w = World::with_restricted_quote();
    let key = w.treasury(1);
    w.ef.cancel(&key);
    w.quote.admin.set_authorized(&w.buyers[0], &false);
    match w.ef.try_claim(&key, &0) {
        Err(Ok(e)) => assert_eq!(e as u32, SAC_BALANCE_DEAUTHORIZED),
        other => panic!("claim must fail at the refund transfer, got {other:?}"),
    }
    assert_eq!(w.remaining(&key), 15_620_000_000);
    assert_eq!(w.ef.claim(&key, &1), 3_920_000_000);
    w.quote.admin.set_authorized(&w.buyers[0], &true);
    assert_eq!(w.ef.claim(&key, &0), 5_940_000_000);
}

#[test]
fn ttl_is_extended_on_creation_and_mutation() {
    let w = World::new();
    let key = w.treasury(1);
    let ttl = w.env.as_contract(&w.id, || {
        (
            w.env.storage().instance().get_ttl(),
            w.env
                .storage()
                .persistent()
                .get_ttl(&DataKey::Order(key.clone())),
        )
    });
    assert_eq!(ttl, (120_960, 120_960));
}

#[test]
fn an_order_outlives_its_longest_window_on_any_network() {
    // A network that gives new entries a little less than the longest window.
    let w = World::new();
    w.env
        .ledger()
        .with_mut(|l| l.min_persistent_entry_ttl = 86_000);
    let key = w.open(1, 1_000, FLOOR);
    let ttl = w.env.as_contract(&w.id, || {
        let store = w.env.storage().persistent();
        store.get_ttl(&DataKey::Order(key.clone()))
    });
    assert_eq!(ttl, 120_960);
}

/// A token with six decimals.
#[contract]
struct SixDecimals;

#[contractimpl]
impl SixDecimals {
    pub fn decimals(_env: Env) -> u32 {
        6
    }
}

#[test]
fn constructor_accepts_only_two_different_seven_decimal_tokens() {
    let env = test_env();
    let asset = || {
        let contract = env.register_stellar_asset_contract_v2(Address::generate(&env));
        contract.address()
    };
    let (base, quote, six) = (asset(), asset(), env.register(SixDecimals, ()));
    let me = Address::generate(&env);
    let works = |base: &Address, quote: &Address| {
        let args = (base.clone(), quote.clone());
        let register = || env.register_at(&me, ExitFloor, args);
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(register)).is_ok()
    };
    for (bad_base, bad_quote) in [
        (&base, &base),
        (&me, &quote),
        (&base, &me),
        (&six, &quote),
        (&base, &six),
    ] {
        assert!(!works(bad_base, bad_quote));
    }
    assert!(works(&base, &quote));
}
