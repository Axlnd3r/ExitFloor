//! One locked size may be sold in parts, for as many loans as go bad before the deadline.
extern crate std;

use soroban_sdk::{contract, contractimpl};

use super::*;
use crate::{Error, Fills, Phase};

/// A gated asset that shows what an approved holder can do on its own: delete its trustline,
/// which makes every question about it fail, or leave no room on it.
#[contract]
struct HeldAsset;

#[contractimpl]
impl HeldAsset {
    pub fn decimals(_env: Env) -> u32 {
        7
    }
    pub fn delete_line(env: Env, who: Address) {
        env.storage().temporary().set(&who, &true);
    }
    pub fn fill_line(env: Env, who: Address) {
        env.storage().temporary().set(&who, &false);
    }
    pub fn authorized(env: Env, id: Address) -> bool {
        let deleted: bool = env.storage().temporary().get(&id).unwrap_or(false);
        assert!(!deleted, "trustline entry is missing for account");
        true
    }
    pub fn balance(_env: Env, _id: Address) -> i128 {
        1_000 * SCALE
    }
    pub fn transfer(env: Env, from: Address, to: Address, _amount: i128) {
        from.require_auth();
        assert!(!env.storage().temporary().has(&to), "no room");
    }
}

#[test]
fn one_order_serves_several_sales_until_its_size_is_used() {
    let w = World::new();
    let key = w.treasury(1);
    w.ef.seal(&key, &800);

    let first = w.ef.settle(&key, &300, &7, &2_970_000_000);
    assert_eq!(first.plan.fills, Fills { a: 300, b: 0, c: 0 });
    let order = w.ef.order(&key).unwrap();
    assert_eq!(order.phase, Phase::Sealed);
    assert_eq!(order.receipt(), Some(&first));
    // Every bid still open counts in full. Nobody gets cash back while the order stands.
    assert_eq!(w.ef.try_claim(&key, &2), Err(Ok(Error::WrongPhase)));
    assert_eq!(w.ef.reserves().owed_atoms, 15_620_000_000 - 2_970_000_000);

    // 300 more from A, then 200 from B.
    let second = w.ef.settle(&key, &500, &7, &4_930_000_000);
    assert_eq!(
        second.plan.fills,
        Fills {
            a: 300,
            b: 200,
            c: 0
        }
    );
    assert_eq!(w.ef.order(&key).unwrap().phase, Phase::Settled);
    assert_eq!(w.quote_bal(&w.seller), 7_900_000_000);
    assert_eq!(w.base_bal(&w.buyers[0]), 600 * SCALE);
    assert_eq!(w.base_bal(&w.buyers[1]), 200 * SCALE);
    assert_eq!(w.ef.try_claim(&key, &0), Err(Ok(Error::NoRefund)));
    assert_eq!(w.ef.claim(&key, &1), 1_960_000_000);
    assert_eq!(w.ef.claim(&key, &2), 5_760_000_000);
    assert_eq!(w.ef.reserves().owed_atoms, 0);
}

#[test]
fn a_sale_beyond_what_is_left_is_refused() {
    let w = World::new();
    let key = w.treasury(1);
    w.ef.seal(&key, &800);
    for qty in [0, 801, u32::MAX] {
        assert_eq!(w.ef.try_preview(&key, &qty, &7), Err(Ok(Error::BadQty)));
        assert_eq!(
            w.ef.try_settle(&key, &qty, &7, &7_900_000_000),
            Err(Ok(Error::BadQty))
        );
    }
    w.ef.settle(&key, &300, &7, &2_970_000_000);
    assert_eq!(w.ef.try_preview(&key, &501, &7), Err(Ok(Error::BadQty)));
    assert_eq!(w.ef.preview(&key, &500, &7).out_atoms, 4_930_000_000);
}

#[test]
fn the_floor_is_an_average_over_all_sales_of_the_order() {
    let w = World::new();
    let key = w.treasury(1);
    w.ef.seal(&key, &800);
    // 700 units bring 692 tUSD, 13 more than the floor asks for.
    w.ef.settle(&key, &700, &7, &6_920_000_000);
    // Without B only C is left. Its 96 tUSD for 100 units are below 0.97, but all 800 units
    // together bring 788 tUSD and the floor asks for 776.
    w.set_base_auth(1, false);
    let plan = w.ef.preview(&key, &100, &7);
    assert_eq!(plan.mask, 5);
    assert_eq!(plan.out_atoms, 960_000_000);
    // The seller may sign any minimum from what the floor still needs up to the live price.
    for bad in [839_999_999, 960_000_001] {
        assert_eq!(
            w.ef.try_settle(&key, &100, &5, &bad),
            Err(Ok(Error::BadMinimum))
        );
    }
    w.ef.settle(&key, &100, &5, &840_000_000);
    assert_eq!(w.quote_bal(&w.seller), 7_880_000_000);
}

#[test]
fn a_part_sold_order_returns_the_rest_after_cancel_or_expiry() {
    for expire in [false, true] {
        let w = World::new();
        let key = w.treasury(1);
        w.ef.seal(&key, &800);
        w.ef.settle(&key, &300, &7, &2_970_000_000);
        if expire {
            w.set_time(DEADLINE);
            w.ef.expire(&key);
        } else {
            w.ef.cancel(&key);
        }
        assert_eq!(w.ef.try_preview(&key, &1, &7), Err(Ok(Error::WrongPhase)));
        let back: std::vec::Vec<i128> = (0..3).map(|slot| w.ef.claim(&key, &slot)).collect();
        assert_eq!(back, [2_970_000_000, 3_920_000_000, 5_760_000_000]);
        assert_eq!(w.ef.reserves().owed_atoms, 0);
        assert_eq!(w.ef.reserves().balance_atoms, 0);
    }
}

#[test]
fn an_order_survives_a_long_weekend() {
    let w = World::new();
    let key = w.key(1);
    let mut terms = w.terms(1_000, FLOOR);
    terms.expires_at = T0 + 5 * 86_400;
    w.ef.open(&key, &terms);
    for (slot, (cap, px)) in BOOK.iter().enumerate() {
        w.quote
            .admin
            .mint(&w.buyers[slot], &(i128::from(*cap) * px));
        w.ef.fund(&key, &(slot as u32), cap, px, &terms.expires_at);
    }
    w.ef.seal(&key, &800);
    // Four days later, one second before the deadline, with one buyer gone.
    w.set_time(terms.expires_at - 1);
    w.set_base_auth(0, false);
    assert_eq!(
        w.ef.settle(&key, &800, &6, &7_760_000_000).plan.out_atoms,
        7_760_000_000
    );
}

/// The treasury example for an asset whose buyers misbehave, locked at 800.
fn with_held_asset() -> (World<'static>, HeldAssetClient<'static>, OrderKey) {
    let mut w = World::new();
    let base = w.env.register(HeldAsset, ());
    let asset = HeldAssetClient::new(&w.env, &base);
    w.id = w.env.register(ExitFloor, (base, w.quote.id.clone()));
    w.ef = ExitFloorClient::new(&w.env, &w.id);
    let key = w.treasury(1);
    w.ef.seal(&key, &800);
    (w, asset, key)
}

#[test]
fn a_buyer_who_deletes_its_trustline_counts_as_lost() {
    let (w, asset, key) = with_held_asset();
    asset.delete_line(&w.buyers[0]);
    assert_eq!(w.ef.preview(&key, &800, &7).mask, 6);
    w.ef.settle(&key, &800, &6, &7_760_000_000);
    assert_eq!(w.quote_bal(&w.seller), 7_760_000_000);
    // Its cash is still its own.
    assert_eq!(w.ef.claim(&key, &0), 5_940_000_000);
}

#[test]
fn the_seller_may_leave_out_an_approved_buyer_who_cannot_receive() {
    let (w, asset, key) = with_held_asset();
    asset.fill_line(&w.buyers[1]);
    // B is approved, so the live route includes it, and the delivery to it undoes the sale.
    assert_eq!(w.ef.preview(&key, &800, &7).mask, 7);
    assert!(w.ef.try_settle(&key, &800, &7, &7_900_000_000).is_err());
    assert_eq!(w.ef.order(&key).unwrap().phase, Phase::Sealed);

    let plan = w.ef.preview(&key, &800, &5);
    assert_eq!((plan.mask, plan.out_atoms), (5, 7_860_000_000));
    w.ef.settle(&key, &800, &5, &7_860_000_000);
    assert_eq!(w.quote_bal(&w.seller), 7_860_000_000);
}

/// The locked size survives the loss of one buyer. If two are lost, the last one still may buy
/// what it has the cash for, at the floor or better.
#[test]
fn the_last_buyer_may_still_buy_at_the_floor() {
    let w = World::new();
    let key = w.treasury(1);
    w.ef.seal(&key, &800);
    w.set_base_auth(1, false);
    w.set_base_auth(2, false);
    let refused = Err(Ok(Error::NoCoverage));
    assert_eq!(w.ef.try_preview(&key, &601, &7), refused);
    assert_eq!(w.ef.preview(&key, &600, &7).mask, 1);
    w.ef.settle(&key, &600, &1, &5_940_000_000);
    // C alone pays 0.96 where the floor is 0.97. It can use up what A paid above the floor.
    w.set_base_auth(0, false);
    w.set_base_auth(2, true);
    assert_eq!(w.ef.preview(&key, &200, &7).out_atoms, 1_920_000_000);
}

#[test]
fn a_lone_buyer_below_the_floor_and_an_empty_route_are_refused() {
    let w = World::new();
    let key = w.treasury(1);
    w.ef.seal(&key, &800);
    // Only C, which pays 0.96, then nobody at all.
    for mask in [4, 0, 8] {
        assert_eq!(
            w.ef.try_preview(&key, &1, &mask),
            Err(Ok(Error::NoCoverage))
        );
    }
}
