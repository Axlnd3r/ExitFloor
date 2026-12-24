//! A redemption desk as the first way out, with the order's buyers behind it.

use soroban_sdk::{contract, contractimpl, symbol_short};

use super::*;

/// A desk that takes the asset, claims to have paid what was asked, and pays `extra` more.
#[contract]
pub struct OddDesk;

#[contractimpl]
impl OddDesk {
    pub fn __constructor(env: Env, base: Address, quote: Address, extra: i128) {
        let store = env.storage().instance();
        store.set(&symbol_short!("terms"), &(base, quote, extra));
    }
    pub fn redeem(env: Env, from: Address, shares: i128, min_out: i128) -> i128 {
        from.require_auth();
        let me = env.current_contract_address();
        let (base, quote, extra): (Address, Address, i128) = env
            .storage()
            .instance()
            .get(&symbol_short!("terms"))
            .unwrap();
        TokenClient::new(&env, &base).transfer(&from, &me, &shares);
        TokenClient::new(&env, &quote).transfer(&me, &from, &(min_out + extra).max(0));
        min_out
    }
}

/// Pays nothing at all.
const NOTHING: i128 = -1_000_000 * SCALE;

fn cash(m: &Market) -> [i128; 3] {
    [0, 1, 2].map(|i: usize| m.quote.units(&m.buyers[i]))
}

#[test]
fn a_working_desk_pays_the_buyers_for_standing_by() {
    let m = Market::with(Exit::BuyersAndDesk);
    let nonce = m.armed();
    m.go_bad();
    let done = m.liquidate(nonce);
    // The desk pays 799.20, the buyers would have paid 790. The caller earns the same.
    assert!(done.desk);
    assert_eq!((done.received, done.standby), (790 * SCALE, 92_000_000));
    // 600 of the 800 units would have gone to A and 200 to B.
    assert_eq!(cash(&m), [69_000_000, 23_000_000, 0]);
    assert_eq!(m.base.units(&m.desk.address), 800 * SCALE);
    // The order is untouched and waits for the next loan.
    assert_eq!(m.keeper.run(&nonce).unwrap().left, 800);
    assert_eq!(m.floor.reserves().owed_atoms, 1_562 * SCALE);
    m.assert_nothing_left_behind();
}

#[test]
fn a_desk_that_cannot_buy_does_not_stop_the_liquidation() {
    for lost in [None, Some(0)] {
        for trouble in ["frozen", "out of cash"] {
            let m = Market::with(Exit::BuyersAndDesk);
            let nonce = m.armed();
            m.go_bad();
            match trouble {
                "frozen" => m.base.freeze(&m.desk.address),
                _ => m
                    .quote
                    .token
                    .transfer(&m.desk.address, &m.operator, &(1_201 * SCALE)),
            }
            if let Some(slot) = lost {
                m.revoke(slot);
            }
            let done = m.liquidate(nonce);
            assert!(!done.desk, "{trouble}");
            let price = if lost.is_some() { 776 } else { 790 };
            assert_eq!((done.received, done.standby), (price * SCALE, 0));
            assert_eq!(m.keeper.run(&nonce), None);
            m.assert_nothing_left_behind();
        }
    }
}

#[test]
fn a_desk_that_pays_less_than_the_buyers_does_not_get_the_asset() {
    let m = Market::with(Exit::BuyersAndDesk);
    let nonce = m.open();
    let book = [(600, 10_000_000), (400, 10_000_000), (600, 9_600_000)];
    m.fund_with(nonce, book);
    m.keeper.arm(&nonce, &800);
    m.go_bad();
    let done = m.liquidate(nonce);
    assert_eq!((done.desk, done.received), (false, 800 * SCALE));
    assert_eq!(m.base.units(&m.desk.address), 0);
}

#[test]
fn the_caller_decides_whether_the_desk_is_asked() {
    let m = Market::with(Exit::BuyersAndDesk);
    let nonce = m.armed();
    m.go_bad();
    let done = m.attempt(nonce, 800, 0, false).unwrap();
    assert_eq!((done.desk, done.received), (false, 790 * SCALE));
}

#[test]
fn the_desk_saves_the_loan_when_two_buyers_are_lost() {
    let m = Market::with(Exit::BuyersAndDesk);
    let nonce = m.armed();
    m.revoke(0);
    m.revoke(1);
    m.go_bad();
    let done = m.liquidate(nonce);
    assert_eq!((done.desk, done.received), (true, 7_992_000_000));
    assert_eq!(done.standby, 0);
    assert_eq!(cash(&m), [0; 3]);
    m.assert_nothing_left_behind();
}

#[test]
fn the_desk_has_to_meet_the_floor_when_no_buyers_are_left() {
    let m = Market::with(Exit::BuyersAndDesk);
    let nonce = m.open_at(10_000_000);
    m.fund_with(nonce, [(800, 10_000_000); 3]);
    m.keeper.arm(&nonce, &800);
    (0..3).for_each(|slot| m.revoke(slot));
    m.go_bad();
    // It pays 0.999, and the order asks for 1.00.
    assert!(m.try_liquidate(nonce, 800).is_err());
    m.assert_nothing_left_behind();
}

#[test]
fn one_buyer_is_enough_if_it_can_pay_for_everything() {
    let m = Market::with(Exit::BuyersAndDesk);
    let nonce = m.open();
    m.fund_with(nonce, [(800, 9_900_000); 3]);
    m.keeper.arm(&nonce, &800);
    m.base.freeze(&m.desk.address);
    m.revoke(0);
    m.revoke(1);
    m.go_bad();
    assert_eq!(m.liquidate(nonce).received, 792 * SCALE);
    m.assert_nothing_left_behind();
}

#[test]
fn the_desk_still_buys_after_the_order_is_over() {
    let m = Market::with(Exit::BuyersAndDesk);
    let nonce = m.armed();
    m.wait(5 * 17_280);
    m.go_bad();
    m.floor.expire(&m.key(nonce));
    assert_eq!(m.claims(nonce), [Some(594), Some(392), Some(576)]);
    assert!(m.liquidate(nonce).desk);
}

#[test]
fn a_buyer_who_cannot_receive_standby_pay_blocks_nothing() {
    let m = Market::with(Exit::BuyersAndDesk);
    let nonce = m.armed();
    m.go_bad();
    // The issuer of the payment asset freezes A.
    m.quote.freeze(&m.buyers[0]);
    let done = m.liquidate(nonce);
    assert_eq!((done.received, done.standby), (7_969_000_000, 23_000_000));
    assert_eq!(cash(&m), [0, 23_000_000, 0]);
    m.assert_nothing_left_behind();
}

/// What the desk says does not count, only what arrives.
#[test]
fn a_desk_that_takes_the_asset_and_pays_too_little_can_be_skipped() {
    for short in [NOTHING, -1] {
        let m = Market::with(Exit::BuyersAndOddDesk(short));
        let nonce = m.armed();
        m.go_bad();
        // With the desk everything is undone, also the theft.
        assert!(m.attempt(nonce, 800, 0, true).is_err());
        m.assert_nothing_left_behind();
        let done = m.attempt(nonce, 800, 0, false).unwrap();
        assert_eq!((done.desk, done.received), (false, 790 * SCALE));
        m.assert_nothing_left_behind();
    }
}

#[test]
fn a_desk_that_pays_exactly_what_the_buyers_would_is_good_enough() {
    let m = Market::with(Exit::BuyersAndOddDesk(0));
    let nonce = m.armed();
    m.go_bad();
    let done = m.liquidate(nonce);
    assert!(done.desk);
    assert_eq!((done.received, done.standby), (790 * SCALE, 0));
    m.assert_nothing_left_behind();
}
