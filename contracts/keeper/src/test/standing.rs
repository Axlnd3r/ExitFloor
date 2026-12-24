//! Orders that are locked before anything goes wrong and wait for whoever comes along.

use super::*;

#[test]
fn a_stranger_uses_an_order_that_was_locked_days_before() {
    let m = Market::new();
    let nonce = m.armed();
    // Four quiet days. Nobody touches the contracts, and buyer A is lost on the way.
    m.wait(2 * 17_280);
    m.revoke(0);
    m.wait(2 * 17_280);
    m.go_bad();
    let done = m.liquidate(nonce);
    assert_eq!(done.received, 776 * SCALE);
    assert_eq!(m.quote.units(&m.stranger), done.gain);
    assert_eq!(m.claims(nonce), [Some(594), None, Some(192)]);
    m.assert_nothing_left_behind();
}

#[test]
fn once_the_order_is_over_only_the_deposits_are_left() {
    let m = Market::new();
    let nonce = m.armed();
    m.wait(5 * 17_280);
    m.go_bad();
    assert!(m.try_liquidate(nonce, 800).is_err());
    m.floor.expire(&m.key(nonce));
    assert_eq!(m.claims(nonce), [Some(594), Some(392), Some(576)]);
}

/// First prove what can be sold, then accept that much collateral, and let Blend enforce it.
#[test]
fn a_pool_can_cap_its_collateral_at_the_proven_size() {
    let m = Market::empty(Exit::Buyers, 800);
    let nonce = m.open();
    m.fund(nonce);
    assert_eq!(m.floor.quote(&m.key(nonce)).q_max, 800);
    m.keeper.arm(&nonce, &800);

    m.base.admin.mint(&m.borrower, &(801 * SCALE));
    let supply = |units: i128| {
        let who = &m.borrower;
        let requests = m.requests(&[(blend::SUPPLY_COLLATERAL, &m.base.id, units)]);
        m.pool.try_submit(who, who, who, &requests)
    };
    const EXCEEDED_SUPPLY_CAP: u32 = 1220;
    let refused = soroban_sdk::Error::from_contract_error(EXCEEDED_SUPPLY_CAP);
    assert_eq!(supply(801).err(), Some(Ok(refused)));
    assert!(supply(800).is_ok());

    // Whatever goes bad in this pool now fits into the order. Here it is the only loan.
    m.deposit(&m.quote, 5_000);
    m.submit(&m.borrower, &[(blend::BORROW, &m.quote.id, 700)]);
    m.crash();
    m.auction(&m.borrower, 74);
    m.wait(FULL);
    m.revoke(0);
    let done = m.try_liquidate(nonce, 560).unwrap();
    // B takes 400 at 0.98 and C 160 at 0.96.
    assert_eq!(done.received, 5_456_000_000);
    assert!(done.repaid >= 518 * SCALE && done.gain > 27 * SCALE);
    assert_eq!(m.keeper.run(&nonce).unwrap().left, 240);
    m.assert_nothing_left_behind();
}

/// Why the order has to follow the cap and not the other way round.
#[test]
fn blend_delays_a_change_of_the_cap_by_a_week() {
    let m = Market::empty(Exit::Buyers, 800);
    m.pool
        .queue_set_reserve(&m.base.id, &reserve(9_000_000, 900));
    m.wait(7 * 17_280 - 1);
    assert!(m.pool.try_set_reserve(&m.base.id).is_err());
    m.wait(1);
    assert!(m.pool.try_set_reserve(&m.base.id).is_ok());
}

#[test]
fn one_order_clears_several_loans_until_its_size_is_used() {
    let m = Market::new();
    m.borrow(&m.neighbour, 400, 355);
    let nonce = m.armed();
    m.crash();
    m.auction(&m.neighbour, 60);
    m.auction(&m.borrower, SHARE);
    m.wait(FULL);
    let sell = |borrower: &Address, percent: u32, qty: u32| {
        let caller = &m.stranger;
        let sold = m
            .keeper
            .try_liquidate(caller, &nonce, borrower, &percent, &qty, &0, &false);
        sold.map(Result::unwrap).map_err(Result::ok)
    };
    let left = || m.keeper.run(&nonce).map(|run| run.left);

    assert_eq!(
        sell(&m.neighbour, 100, 230).unwrap().received,
        2_277_000_000
    );
    assert_eq!(left(), Some(570));
    // 370 more from A at 0.99, then 123 from B at 0.98.
    assert_eq!(sell(&m.borrower, 60, 493).unwrap().received, 4_868_400_000);
    assert_eq!(left(), Some(77));
    assert_eq!(sell(&m.borrower, 40, 78), Err(Some(Error::NotArmed)));
    assert_eq!(sell(&m.borrower, 40, 0), Err(Some(Error::NotArmed)));
    // Percentages count from what is still in the auction.
    assert_eq!(sell(&m.borrower, 24, 77).unwrap().received, 754_600_000);
    // The size is used up, and nothing more can be sold under this order.
    assert_eq!(left(), None);
    assert_eq!(sell(&m.borrower, 1, 1), Err(Some(Error::NoOrder)));
    assert_eq!(m.claims(nonce), [None, Some(196), Some(576)]);
    m.assert_nothing_left_behind();
}

/// Lenders do not have to trust the operator, who could otherwise let the buyers go as soon as
/// the price falls.
#[test]
fn nobody_can_withdraw_a_locked_order_not_even_its_operator() {
    let m = Market::new();
    let nonce = m.armed();
    assert_eq!(m.keeper.try_cancel(&nonce), Err(Ok(Error::Locked)));
    m.crash();
    m.auction(&m.borrower, SHARE);
    m.wait(FULL);
    let (caller, borrower) = (&m.stranger, &m.borrower);
    m.keeper
        .liquidate(caller, &nonce, borrower, &50, &411, &0, &true);
    assert_eq!(m.keeper.run(&nonce).unwrap().left, 389);
    assert_eq!(m.keeper.try_cancel(&nonce), Err(Ok(Error::Locked)));
    m.wait(5 * 17_280);
    m.floor.expire(&m.key(nonce));
    // A bought 411 units at 0.99 for 406.89 tUSD and gets the other 187.11 back.
    assert_eq!(m.claims(nonce), [Some(187), Some(392), Some(576)]);
}

#[test]
fn an_order_that_is_not_locked_yet_can_be_cancelled() {
    let m = Market::new();
    let nonce = m.open();
    m.fund(nonce);
    m.keeper.cancel(&nonce);
    assert_eq!(m.claims(nonce), [Some(594), Some(392), Some(576)]);
    let gone = Err(Ok(Error::NoOrder));
    assert_eq!(m.keeper.try_cancel(&nonce), gone);
    assert_eq!(m.keeper.try_arm(&nonce, &800), gone);
    assert_eq!(m.try_liquidate(nonce, 800), Err(Some(Error::NoOrder)));
}

/// A buyer is not only lost when the issuer withdraws its approval. It can also leave no room
/// on its own trustline.
#[test]
fn a_buyer_without_room_for_the_asset_is_left_out() {
    for (slot, received) in [(0, 776), (1, 786), (2, 790)] {
        let m = Market::new();
        let nonce = m.armed();
        m.base.fill(&m.buyers[slot]);
        assert!(m.base.admin.authorized(&m.buyers[slot]));
        m.go_bad();
        assert_eq!(m.liquidate(nonce).received, received * SCALE);
        assert_eq!(m.base.units(&m.buyers[slot]), 0);
        m.assert_nothing_left_behind();
    }
}

#[test]
fn one_buyer_without_room_and_one_without_approval_are_two_lost_buyers() {
    let m = Market::new();
    let nonce = m.armed();
    m.base.fill(&m.buyers[0]);
    m.revoke(2);
    m.go_bad();
    assert!(m.try_liquidate(nonce, 800).is_err());
    m.assert_nothing_left_behind();
}

/// The surplus belongs to the borrower. A borrower who cannot take it must not be able to stop
/// the liquidation that way.
#[test]
fn a_borrower_who_cannot_receive_its_surplus_blocks_nothing() {
    let m = Market::new();
    let nonce = m.armed();
    m.go_bad();
    m.base.freeze(&m.borrower);
    let (caller, borrower) = (&m.stranger, &m.borrower);
    let half = |qty: u32| {
        let liquidate = m
            .keeper
            .liquidate(caller, &nonce, borrower, &50, &qty, &0, &true);
        liquidate.surplus
    };
    let kept = half(400) + half(200);
    assert!(kept > 0);
    assert_eq!(m.base.units(&m.keeper.address), kept);
    assert!(m.keeper.try_collect(borrower).is_err());

    m.base.approve(borrower);
    assert_eq!(m.keeper.collect(borrower), kept);
    assert_eq!(m.base.units(borrower), kept);
    assert_eq!(m.keeper.try_collect(borrower), Err(Ok(Error::NothingKept)));
    m.assert_nothing_left_behind();
}

#[test]
fn without_a_surplus_nothing_is_kept_for_the_borrower() {
    let m = Market::empty(Exit::Buyers, 810);
    let nonce = m.armed();
    m.deposit(&m.quote, 5_000);
    // Ten more units in the pool, so that all of the bad loan can be sold.
    m.deposit(&m.base, 10);
    m.borrow(&m.borrower, 800, 700);
    m.stage.set_price(&m.base.id, &8_500_000, &0);
    m.auction(&m.borrower, 100);
    m.wait(FULL);
    m.base.freeze(&m.borrower);
    assert_eq!(m.liquidate(nonce).surplus, 0);
    let nothing = Err(Ok(Error::NothingKept));
    assert_eq!(m.keeper.try_collect(&m.borrower), nothing);
}

/// Blend never lends out all it holds of an asset. If one bad loan holds all the collateral of
/// a pool, one unit has to stay behind.
#[test]
fn a_flash_loan_takes_all_but_the_last_unit_of_a_pool() {
    let m = Market::empty(Exit::Buyers, 800);
    let nonce = m.armed();
    m.deposit(&m.quote, 5_000);
    m.borrow(&m.borrower, 800, 700);
    m.stage.set_price(&m.base.id, &8_500_000, &0);
    m.auction(&m.borrower, 100);
    m.wait(FULL);
    let sell = |qty: u32| {
        let (caller, borrower) = (&m.stranger, &m.borrower);
        m.keeper
            .try_liquidate(caller, &nonce, borrower, &100, &qty, &0, &true)
    };
    const INVALID_UTIL_RATE: u32 = 1207;
    let refused = soroban_sdk::Error::from_contract_error(INVALID_UTIL_RATE);
    assert_eq!(sell(800).err(), Some(Err(refused.into())));
    let done = sell(799).unwrap().unwrap();
    assert_eq!((done.received, done.surplus), (7_890_200_000, SCALE));
    m.assert_nothing_left_behind();
}

/// Blend lends nothing while a pool is on ice, flash loans included.
#[test]
fn a_pool_on_ice_has_to_be_reopened_first() {
    let m = Market::new();
    let nonce = m.armed();
    m.go_bad();
    const ACTIVE: u32 = 0;
    const ON_ICE: u32 = 2;
    m.pool.set_status(&ON_ICE);
    assert!(m.try_liquidate(nonce, 800).is_err());
    m.pool.set_status(&ACTIVE);
    assert_eq!(m.liquidate(nonce).received, 790 * SCALE);
}
