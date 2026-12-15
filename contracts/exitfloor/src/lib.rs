//! ExitFloor: size a permissioned-asset sale against the loss of any one
//! funded buyer, then settle the exact sealed size atomically or not at all.
//!
//! Normative spec: `BLUEPRINT.md`. Pricing lives in the pure [`math`] module.
#![no_std]

mod error;
mod events;
pub mod math;
mod storage;
mod types;

#[cfg(test)]
mod test;

use soroban_sdk::{
    contract, contractimpl, panic_with_error,
    token::{StellarAssetClient, TokenClient},
    Address, Env,
};

pub use error::Error;
pub use types::{
    Bid, Book, Buyers, Fills, Order, OrderKey, Pair, Phase, Plan, Receipt, ReceiptRecord, Reserves,
    Scenarios, Seal, SealRecord, Slot, Stress, Terms,
};

use events::{
    CancelledEvent, ClaimedEvent, ExpiredEvent, FundedEvent, OpenedEvent, SealedEvent, SettledEvent,
};
use math::{Lot, MASK_ALL, MAX_PX, MAX_QTY};

/// Longest allowed order window at opening, in seconds.
pub const MAX_WINDOW_SECS: u64 = 3_600;
/// Both SACs must report seven decimals.
const DECIMALS: u32 = 7;
const SLOTS: [u32; 3] = [0, 1, 2];

#[contract]
pub struct ExitFloor;

#[contractimpl]
impl ExitFloor {
    /// Pin the base (asset) and quote (payment) SACs. Deployment only.
    pub fn __constructor(env: Env, base: Address, quote: Address) {
        let me = env.current_contract_address();
        if base == quote || base == me || quote == me {
            panic_with_error!(&env, Error::BadPair);
        }
        if TokenClient::new(&env, &base).decimals() != DECIMALS
            || TokenClient::new(&env, &quote).decimals() != DECIMALS
        {
            panic_with_error!(&env, Error::BadPair);
        }
        storage::set_pair(&env, &Pair { base, quote });
        storage::init_owed(&env);
        storage::bump_instance(&env);
    }

    pub fn pair(env: Env) -> Pair {
        storage::pair(&env)
    }

    pub fn order(env: Env, key: OrderKey) -> Option<Order> {
        storage::order(&env, &key)
    }

    pub fn reserves(env: Env) -> Reserves {
        let pair = storage::pair(&env);
        Reserves {
            owed_atoms: storage::owed(&env),
            balance_atoms: quote_balance(&env, &pair),
        }
    }

    /// Seller opens an order with three distinct named buyers. No funds move.
    pub fn open(env: Env, key: OrderKey, terms: Terms) -> Result<(), Error> {
        key.seller.require_auth();
        if key.nonce == 0 {
            return Err(Error::BadKey);
        }
        if storage::has_order(&env, &key) {
            return Err(Error::AlreadyExists);
        }
        if terms.requested == 0 || terms.requested > MAX_QTY {
            return Err(Error::BadQty);
        }
        if !price_in_bounds(terms.floor_atoms) {
            return Err(Error::BadPrice);
        }
        let now = env.ledger().timestamp();
        let latest = now.checked_add(MAX_WINDOW_SECS).ok_or(Error::Arithmetic)?;
        if terms.expires_at <= now || terms.expires_at > latest {
            return Err(Error::BadDeadline);
        }
        check_parties(&env, &key.seller, &terms.buyers)?;

        let order = Order {
            terms: terms.clone(),
            phase: Phase::Funding,
            book: Book::empty(),
            seal: SealRecord::Absent,
            receipt: ReceiptRecord::Absent,
        };
        storage::save(&env, &key, &order);
        storage::bump_order(&env, &key);
        storage::bump_instance(&env);
        OpenedEvent {
            seller: key.seller,
            nonce: key.nonce,
            requested: terms.requested,
            floor_atoms: terms.floor_atoms,
            expires_at: terms.expires_at,
        }
        .publish(&env);
        Ok(())
    }

    /// The stored buyer for `slot` escrows exactly `cap × px_atoms` quote atoms.
    pub fn fund(
        env: Env,
        key: OrderKey,
        slot: u32,
        cap: u32,
        px_atoms: i128,
        expires_at: u64,
    ) -> Result<i128, Error> {
        let mut order = storage::load(&env, &key)?;
        let buyer = order.terms.buyers.get(slot).ok_or(Error::BadSlot)?.clone();
        buyer.require_auth();
        if order.phase != Phase::Funding {
            return Err(Error::WrongPhase);
        }
        require_live(&env, &order)?;
        if expires_at != order.terms.expires_at {
            return Err(Error::BadDeadline);
        }
        let entry = order.book.get_mut(slot).ok_or(Error::BadSlot)?;
        if *entry != Slot::Empty {
            return Err(Error::SlotFunded);
        }
        if cap == 0 || cap > MAX_QTY {
            return Err(Error::BadQty);
        }
        if !price_in_bounds(px_atoms) {
            return Err(Error::BadPrice);
        }
        let pair = storage::pair(&env);
        if !StellarAssetClient::new(&env, &pair.base).authorized(&buyer) {
            return Err(Error::Ineligible);
        }
        let before = check_reserves(&env, &pair)?;
        let deposit = arith(math::cost(cap, px_atoms))?;
        let next_owed = storage::owed(&env)
            .checked_add(deposit)
            .ok_or(Error::Arithmetic)?;

        *entry = Slot::Funded(Bid {
            cap,
            px_atoms,
            remaining_atoms: deposit,
        });
        storage::set_owed(&env, next_owed)?;
        storage::save(&env, &key, &order);

        let me = env.current_contract_address();
        let quote = TokenClient::new(&env, &pair.quote);
        quote.transfer(&buyer, &me, &deposit);
        let after = quote.balance(&me);
        if after.checked_sub(before) != Some(deposit) {
            return Err(Error::BadDelta);
        }
        if after < next_owed {
            return Err(Error::Insolvent);
        }

        storage::bump_order(&env, &key);
        storage::bump_instance(&env);
        FundedEvent {
            seller: key.seller,
            nonce: key.nonce,
            slot,
            buyer,
            cap,
            px_atoms,
            deposited_atoms: deposit,
        }
        .publish(&env);
        Ok(deposit)
    }

    /// Stress test of the funded book: outcomes at the request and `q_max`.
    pub fn quote(env: Env, key: OrderKey) -> Result<Stress, Error> {
        let order = storage::load(&env, &key)?;
        let pair = storage::pair(&env);
        let lots = sealable_lots(&env, &pair, &key, &order)?;
        let at = arith(math::outcomes(&lots, order.terms.requested))?;
        let q_max = arith(math::q_max(
            &lots,
            order.terms.requested,
            order.terms.floor_atoms,
        ))?;
        let worst_at_max = if q_max == 0 {
            None
        } else {
            arith(math::worst(&lots, q_max))?
        };
        Ok(Stress {
            at_request: Scenarios {
                normal: at.normal,
                no_a: at.no_a,
                no_b: at.no_b,
                no_c: at.no_c,
            },
            q_max,
            worst_at_max,
        })
    }

    /// Seller records an exact size no larger than the one-exclusion bound.
    pub fn seal(env: Env, key: OrderKey, qty: u32) -> Result<Seal, Error> {
        key.seller.require_auth();
        let mut order = storage::load(&env, &key)?;
        let pair = storage::pair(&env);
        let lots = sealable_lots(&env, &pair, &key, &order)?;
        if qty == 0 || qty > order.terms.requested {
            return Err(Error::BadQty);
        }
        let q_max = arith(math::q_max(
            &lots,
            order.terms.requested,
            order.terms.floor_atoms,
        ))?;
        if qty > q_max {
            return Err(Error::UnsafeSize);
        }
        require_inventory(&env, &pair, &key.seller, qty)?;
        let floor_total = arith(math::cost(qty, order.terms.floor_atoms))?;
        let worst_atoms = arith(math::worst(&lots, qty))?.ok_or(Error::UnsafeSize)?;
        if worst_atoms < floor_total {
            return Err(Error::UnsafeSize);
        }

        let seal = Seal {
            qty,
            q_max,
            floor_total,
            worst_atoms,
            sealed_at: env.ledger().timestamp(),
        };
        order.seal = SealRecord::Present(seal.clone());
        order.phase = Phase::Sealed;
        storage::save(&env, &key, &order);
        storage::bump_order(&env, &key);
        storage::bump_instance(&env);
        SealedEvent {
            seller: key.seller,
            nonce: key.nonce,
            qty,
            q_max,
            floor_total,
            worst_atoms,
        }
        .publish(&env);
        Ok(seal)
    }

    /// The concrete plan the live route would execute now. Reserves nothing.
    pub fn preview(env: Env, key: OrderKey) -> Result<Plan, Error> {
        let order = storage::load(&env, &key)?;
        let pair = storage::pair(&env);
        resolve(&env, &pair, &key, &order)
    }

    /// Execute the sealed size along the live route the seller signed.
    pub fn settle(
        env: Env,
        key: OrderKey,
        expected_mask: u32,
        min_out_atoms: i128,
    ) -> Result<Receipt, Error> {
        key.seller.require_auth();
        let mut order = storage::load(&env, &key)?;
        let pair = storage::pair(&env);
        let plan = resolve(&env, &pair, &key, &order)?;
        if expected_mask != plan.mask {
            return Err(Error::RouteChanged);
        }
        let floor_total = order.seal().ok_or(Error::WrongPhase)?.floor_total;
        if min_out_atoms < floor_total || min_out_atoms > plan.out_atoms {
            return Err(Error::BadMinimum);
        }

        // Effects: receipt, remainders, aggregate owed, phase.
        let mut spent: i128 = 0;
        for slot in SLOTS {
            let fill = plan.fills.get(slot);
            if fill == 0 {
                continue;
            }
            let bid = order
                .book
                .get_mut(slot)
                .and_then(Slot::bid_mut)
                .ok_or(Error::Incomplete)?;
            let cost = arith(math::cost(fill, bid.px_atoms))?;
            bid.remaining_atoms = bid
                .remaining_atoms
                .checked_sub(cost)
                .filter(|r| *r >= 0)
                .ok_or(Error::Arithmetic)?;
            spent = spent.checked_add(cost).ok_or(Error::Arithmetic)?;
        }
        if spent != plan.out_atoms {
            return Err(Error::Arithmetic);
        }
        let next_owed = storage::owed(&env)
            .checked_sub(plan.out_atoms)
            .ok_or(Error::Arithmetic)?;
        storage::set_owed(&env, next_owed)?;
        let receipt = Receipt {
            plan: plan.clone(),
            settled_at: env.ledger().timestamp(),
        };
        order.receipt = ReceiptRecord::Present(receipt.clone());
        order.phase = Phase::Settled;
        storage::save(&env, &key, &order);

        // Interactions: base from seller to each positive fill in A/B/C order,
        // then one aggregated quote payout to the seller, last.
        let base = TokenClient::new(&env, &pair.base);
        for slot in SLOTS {
            let fill = plan.fills.get(slot);
            if fill == 0 {
                continue;
            }
            let to = order.terms.buyers.get(slot).ok_or(Error::BadSlot)?;
            base.transfer(&key.seller, to, &arith(math::base_atoms(fill))?);
        }
        let me = env.current_contract_address();
        let quote = TokenClient::new(&env, &pair.quote);
        let before = quote.balance(&me);
        quote.transfer(&me, &key.seller, &plan.out_atoms);
        let after = quote.balance(&me);
        if before.checked_sub(after) != Some(plan.out_atoms) {
            return Err(Error::BadDelta);
        }
        if after < next_owed {
            return Err(Error::Insolvent);
        }

        storage::bump_order(&env, &key);
        storage::bump_instance(&env);
        SettledEvent {
            seller: key.seller,
            nonce: key.nonce,
            mask: plan.mask,
            fills: plan.fills,
            out_atoms: plan.out_atoms,
            settled_at: receipt.settled_at,
        }
        .publish(&env);
        Ok(receipt)
    }

    /// Seller releases all commitments before the deadline. No tokens move.
    pub fn cancel(env: Env, key: OrderKey) -> Result<(), Error> {
        key.seller.require_auth();
        let mut order = storage::load(&env, &key)?;
        if !matches!(order.phase, Phase::Funding | Phase::Sealed) {
            return Err(Error::WrongPhase);
        }
        require_live(&env, &order)?;
        order.phase = Phase::Cancelled;
        storage::save(&env, &key, &order);
        storage::bump_order(&env, &key);
        storage::bump_instance(&env);
        CancelledEvent {
            seller: key.seller,
            nonce: key.nonce,
            timestamp: env.ledger().timestamp(),
        }
        .publish(&env);
        Ok(())
    }

    /// Anyone may close a live order once the deadline is reached.
    pub fn expire(env: Env, key: OrderKey) -> Result<(), Error> {
        let mut order = storage::load(&env, &key)?;
        if !matches!(order.phase, Phase::Funding | Phase::Sealed) {
            return Err(Error::WrongPhase);
        }
        if env.ledger().timestamp() < order.terms.expires_at {
            return Err(Error::TooEarly);
        }
        order.phase = Phase::Expired;
        storage::save(&env, &key, &order);
        storage::bump_order(&env, &key);
        storage::bump_instance(&env);
        ExpiredEvent {
            seller: key.seller,
            nonce: key.nonce,
            timestamp: env.ledger().timestamp(),
        }
        .publish(&env);
        Ok(())
    }

    /// Return a slot's unspent cash to its original buyer. Anyone may trigger.
    pub fn claim(env: Env, key: OrderKey, slot: u32) -> Result<i128, Error> {
        let mut order = storage::load(&env, &key)?;
        if !matches!(
            order.phase,
            Phase::Settled | Phase::Cancelled | Phase::Expired
        ) {
            return Err(Error::WrongPhase);
        }
        let buyer = order.terms.buyers.get(slot).ok_or(Error::BadSlot)?.clone();
        let bid = order
            .book
            .get_mut(slot)
            .ok_or(Error::BadSlot)?
            .bid_mut()
            .ok_or(Error::NoRefund)?;
        let refund = bid.remaining_atoms;
        if refund <= 0 {
            return Err(Error::NoRefund);
        }
        bid.remaining_atoms = 0;

        let pair = storage::pair(&env);
        let before = check_reserves(&env, &pair)?;
        let next_owed = storage::owed(&env)
            .checked_sub(refund)
            .ok_or(Error::Arithmetic)?;
        storage::set_owed(&env, next_owed)?;
        storage::save(&env, &key, &order);

        let me = env.current_contract_address();
        let quote = TokenClient::new(&env, &pair.quote);
        quote.transfer(&me, &buyer, &refund);
        let after = quote.balance(&me);
        if before.checked_sub(after) != Some(refund) {
            return Err(Error::BadDelta);
        }
        if after < next_owed {
            return Err(Error::Insolvent);
        }

        storage::bump_order(&env, &key);
        storage::bump_instance(&env);
        ClaimedEvent {
            seller: key.seller,
            nonce: key.nonce,
            slot,
            buyer,
            refund_atoms: refund,
        }
        .publish(&env);
        Ok(refund)
    }
}

fn arith<T>(r: Result<T, math::Overflow>) -> Result<T, Error> {
    r.map_err(|_| Error::Arithmetic)
}

fn price_in_bounds(px: i128) -> bool {
    (1..=MAX_PX).contains(&px)
}

fn quote_balance(env: &Env, pair: &Pair) -> i128 {
    TokenClient::new(env, &pair.quote).balance(&env.current_contract_address())
}

/// Current quote balance, provided it covers aggregate owed cash.
fn check_reserves(env: &Env, pair: &Pair) -> Result<i128, Error> {
    let balance = quote_balance(env, pair);
    if balance < storage::owed(env) {
        return Err(Error::Insolvent);
    }
    Ok(balance)
}

fn require_live(env: &Env, order: &Order) -> Result<(), Error> {
    if env.ledger().timestamp() >= order.terms.expires_at {
        return Err(Error::DeadlinePassed);
    }
    Ok(())
}

fn check_parties(env: &Env, seller: &Address, buyers: &Buyers) -> Result<(), Error> {
    let pair = storage::pair(env);
    let me = env.current_contract_address();
    let forbidden = [&me, &pair.base, &pair.quote];
    if forbidden.contains(&seller) {
        return Err(Error::BadParty);
    }
    let all = [&buyers.a, &buyers.b, &buyers.c];
    for buyer in all {
        if buyer == seller || forbidden.contains(&buyer) {
            return Err(Error::BadParty);
        }
    }
    if buyers.a == buyers.b || buyers.a == buyers.c || buyers.b == buyers.c {
        return Err(Error::BadParty);
    }
    Ok(())
}

/// The three bids as pricing lots, requiring every slot funded in full.
fn full_lots(order: &Order) -> Result<[Lot; 3], Error> {
    let mut lots = [Lot { cap: 0, px: 0 }; 3];
    for slot in SLOTS {
        let bid = order
            .book
            .get(slot)
            .and_then(Slot::bid)
            .ok_or(Error::Incomplete)?;
        if bid.remaining_atoms != arith(math::cost(bid.cap, bid.px_atoms))? {
            return Err(Error::Incomplete);
        }
        lots[slot as usize] = Lot {
            cap: bid.cap,
            px: bid.px_atoms,
        };
    }
    Ok(lots)
}

/// Live base eligibility of the three registered buyers as a slot mask.
fn live_mask(env: &Env, pair: &Pair, buyers: &Buyers) -> u32 {
    let sac = StellarAssetClient::new(env, &pair.base);
    let mut mask = 0;
    for slot in SLOTS {
        if let Some(buyer) = buyers.get(slot) {
            if sac.authorized(buyer) {
                mask |= 1 << slot;
            }
        }
    }
    mask
}

fn require_inventory(env: &Env, pair: &Pair, seller: &Address, qty: u32) -> Result<(), Error> {
    let need = arith(math::base_atoms(qty))?;
    if TokenClient::new(env, &pair.base).balance(seller) < need {
        return Err(Error::ShortInventory);
    }
    Ok(())
}

/// Preconditions shared by `quote` and `seal` (BLUEPRINT §6.3).
fn sealable_lots(env: &Env, pair: &Pair, key: &OrderKey, order: &Order) -> Result<[Lot; 3], Error> {
    if order.phase != Phase::Funding {
        return Err(Error::WrongPhase);
    }
    require_live(env, order)?;
    let lots = full_lots(order)?;
    check_reserves(env, pair)?;
    if !StellarAssetClient::new(env, &pair.base).authorized(&key.seller) {
        return Err(Error::Ineligible);
    }
    if live_mask(env, pair, &order.terms.buyers) != MASK_ALL {
        return Err(Error::Ineligible);
    }
    Ok(lots)
}

/// Shared resolver of `preview` and `settle` (BLUEPRINT §6.4).
fn resolve(env: &Env, pair: &Pair, key: &OrderKey, order: &Order) -> Result<Plan, Error> {
    if order.phase != Phase::Sealed {
        return Err(Error::WrongPhase);
    }
    require_live(env, order)?;
    let seal = order.seal().ok_or(Error::WrongPhase)?;
    check_reserves(env, pair)?;
    let lots = full_lots(order)?;
    if !StellarAssetClient::new(env, &pair.base).authorized(&key.seller) {
        return Err(Error::Ineligible);
    }
    require_inventory(env, pair, &key.seller, seal.qty)?;
    let mask = live_mask(env, pair, &order.terms.buyers);
    if !math::is_live_mask(mask) {
        return Err(Error::NoCoverage);
    }
    let alloc = arith(math::best_fill(&lots, mask, seal.qty))?.ok_or(Error::NoCoverage)?;
    if alloc.total < seal.floor_total {
        return Err(Error::NoCoverage);
    }
    Ok(Plan {
        mask,
        fills: Fills::from_array(alloc.fills),
        out_atoms: alloc.total,
    })
}
