#![no_std]
//! Liquidates issuer-gated collateral on Blend V2 with buyers lined up in ExitFloor.
//!
//! A liquidator normally needs cash to repay the loan and the issuer's approval to receive
//! the collateral. With the keeper it needs neither. One transaction borrows the collateral
//! from the pool, sells it, repays the loan with the proceeds and returns what was borrowed.
//! If any part fails, nothing happens.
//!
//! The operator lines up the buyers ahead of time, for example before a weekend. From then on
//! anyone can liquidate any loan of the pool up to the locked size, so nobody has to be awake.
//! Nobody can withdraw a locked order before its deadline, neither a buyer nor the operator.
//!
//! The issuer approves this contract and its flash seller once. Both can move the asset only
//! along the paths below. Neither holds tokens between transactions, except for collateral
//! that a borrower could not receive.

use exitfloor_links::{
    blend, BlendPoolClient, FlashLoan, FlashSellerClient, Job, Positions, Request, Terms,
};
use soroban_sdk::{
    contract, contracterror, contractevent, contractimpl, contracttype, token::TokenClient, vec,
    Address, Env, Vec,
};

const SCALE: i128 = 10_000_000;
/// More than any position. Blend cuts it down to what is there.
const ALL: i128 = 1_000_000_000_000_000_000;
/// Ledgers that an entry lives on after each use: seven days, longer than any order.
const BUMP: u32 = 120_960;

#[contracterror]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    /// The order is unknown, used up or cancelled.
    NoOrder = 1,
    /// That size is not locked. Lock it with `arm`, or less of it is left.
    NotArmed = 2,
    /// The pool still shows a position for this contract.
    PositionLeft = 3,
    /// The gain is below the caller's minimum.
    LowGain = 4,
    Arithmetic = 5,
    /// Nothing is kept for this borrower.
    NothingKept = 6,
    /// The order stands until its deadline or until its size is used up.
    Locked = 7,
}

#[contracttype]
#[derive(Clone)]
pub struct Links {
    pub seller: Address,
    pub pool: Address,
    pub exit_floor: Address,
    pub base: Address,
    pub quote: Address,
}

/// Who opened an order, and how many whole units of its locked size are left to sell.
/// Zero until `arm`.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Run {
    pub operator: Address,
    pub left: u32,
}

#[contracttype]
enum Key {
    Links,
    Run(u64),
    /// Collateral that this borrower could not receive.
    Kept(Address),
}

/// What a liquidation did, in atoms.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Outcome {
    /// Paid for the collateral sold.
    pub received: i128,
    /// Repaid to the pool.
    pub repaid: i128,
    /// Kept by the caller, in the payment asset.
    pub gain: i128,
    /// Collateral left after the sale. It belongs to the borrower.
    pub surplus: i128,
    /// The desk bought the collateral. Otherwise the order's buyers did.
    pub desk: bool,
    /// Paid by the desk to the buyers who stood by.
    pub standby: i128,
}

#[contractevent(topics = ["liquidated"])]
pub struct Liquidated {
    #[topic]
    pub borrower: Address,
    #[topic]
    pub caller: Address,
    pub nonce: u64,
    pub qty: u32,
    pub received: i128,
    pub repaid: i128,
    pub gain: i128,
    pub surplus: i128,
    pub desk: bool,
    pub standby: i128,
}

fn links(env: &Env) -> Links {
    let store = env.storage().instance();
    store.extend_ttl(BUMP, BUMP);
    store.get(&Key::Links).expect("set by the constructor")
}

#[contract]
pub struct Keeper;

#[contractimpl]
impl Keeper {
    pub fn __constructor(
        env: Env,
        seller: Address,
        pool: Address,
        exit_floor: Address,
        base: Address,
        quote: Address,
    ) {
        let links = Links {
            seller,
            pool,
            exit_floor,
            base,
            quote,
        };
        env.storage().instance().set(&Key::Links, &links);
    }

    pub fn links(env: Env) -> Links {
        links(&env)
    }

    /// An order that can still be used.
    pub fn run(env: Env, nonce: u64) -> Option<Run> {
        run(&env, nonce).ok()
    }

    /// Open an order for collateral that may have to be liquidated. Three buyers fund it in
    /// ExitFloor under the seller `links().seller` and the returned number.
    pub fn open(env: Env, operator: Address, terms: Terms) -> u64 {
        operator.require_auth();
        let nonce = FlashSellerClient::new(&env, &links(&env).seller).open(&terms);
        save(&env, nonce, &Run { operator, left: 0 });
        nonce
    }

    /// Lock the size while all three buyers are still approved. Nothing has to be up for
    /// liquidation yet, and the pool need not hold any collateral yet. Until the order's
    /// deadline the size can then be sold even if any one buyer is lost, and nobody can
    /// withdraw it.
    pub fn arm(env: Env, nonce: u64, qty: u32) -> Result<(), Error> {
        let mut run = run(&env, nonce)?;
        run.operator.require_auth();
        FlashSellerClient::new(&env, &links(&env).seller).seal(&nonce, &qty);
        run.left = qty;
        save(&env, nonce, &run);
        Ok(())
    }

    /// Fill `percent` of what is left in the borrower's liquidation auction, sell `qty` whole
    /// units of the collateral that comes with it and repay the debt with the proceeds. Anyone
    /// may call.
    ///
    /// The proceeds must repay all the debt that comes with that share of the auction. The
    /// rest goes to the caller. Collateral beyond `qty` belongs to the borrower. With `desk`
    /// the pool's redemption desk is asked first, and the order's buyers only if it cannot
    /// buy. A sale to the buyers uses up the locked size, a sale to the desk does not.
    #[allow(clippy::too_many_arguments)]
    pub fn liquidate(
        env: Env,
        caller: Address,
        nonce: u64,
        borrower: Address,
        percent: u32,
        qty: u32,
        min_gain: i128,
        desk: bool,
    ) -> Result<Outcome, Error> {
        caller.require_auth();
        let mut run = run(&env, nonce)?;
        let left = match run.left.checked_sub(qty) {
            Some(left) if qty > 0 => left,
            _ => return Err(Error::NotArmed),
        };
        let amount = i128::from(qty)
            .checked_mul(SCALE)
            .ok_or(Error::Arithmetic)?;
        let links = links(&env);
        let me = env.current_contract_address();
        let base = TokenClient::new(&env, &links.base);
        let quote = TokenClient::new(&env, &links.quote);
        let (base_before, quote_before) = (base.balance(&me), quote.balance(&me));

        let seller = FlashSellerClient::new(&env, &links.seller);
        seller.assign(&Job { nonce, qty, desk });
        // Blend takes only what is owed. This contract has only what the sale just brought.
        approve(&env, &links.quote, &links.pool, ALL);
        // Blend nets each asset at the end, so repaying the borrowed collateral out of the
        // collateral that was won moves no tokens.
        let requests = vec![
            &env,
            Request {
                request_type: blend::FILL_USER_LIQUIDATION,
                address: borrower.clone(),
                amount: i128::from(percent),
            },
            repay(&links.quote),
            repay(&links.base),
            Request {
                request_type: blend::WITHDRAW_COLLATERAL,
                address: links.base.clone(),
                amount: ALL,
            },
        ];
        borrow(&env, &links, amount, requests)?;
        approve(&env, &links.quote, &links.pool, 0);

        let gain = quote
            .balance(&me)
            .checked_sub(quote_before)
            .ok_or(Error::Arithmetic)?;
        if gain < min_gain.max(0) {
            return Err(Error::LowGain);
        }
        let surplus = base
            .balance(&me)
            .checked_sub(base_before)
            .ok_or(Error::Arithmetic)?;
        if surplus > 0 && base.try_transfer(&me, &borrower, &surplus) != Ok(Ok(())) {
            keep(&env, &borrower, surplus)?;
        }
        if gain > 0 {
            quote.transfer(&me, &caller, &gain);
        }

        let sale = seller.sale();
        if !sale.desk {
            run.left = left;
            if left > 0 {
                save(&env, nonce, &run);
            } else {
                env.storage().persistent().remove(&Key::Run(nonce));
            }
        }
        let outcome = Outcome {
            received: sale.received,
            repaid: sale.received.checked_sub(gain).ok_or(Error::Arithmetic)?,
            gain,
            surplus,
            desk: sale.desk,
            standby: sale.standby,
        };
        Liquidated {
            borrower,
            caller,
            nonce,
            qty,
            received: outcome.received,
            repaid: outcome.repaid,
            gain,
            surplus,
            desk: outcome.desk,
            standby: outcome.standby,
        }
        .publish(&env);
        Ok(outcome)
    }

    /// Hand a borrower the collateral that it could not receive during a liquidation. Anyone
    /// may trigger this once the borrower can hold the asset again.
    pub fn collect(env: Env, borrower: Address) -> Result<i128, Error> {
        let store = env.storage().persistent();
        let key = Key::Kept(borrower.clone());
        let amount: i128 = store.get(&key).ok_or(Error::NothingKept)?;
        store.remove(&key);
        let me = env.current_contract_address();
        TokenClient::new(&env, &links(&env).base).transfer(&me, &borrower, &amount);
        Ok(amount)
    }

    /// Let the buyers of an order go before it is locked. Only the operator can. Once the size
    /// is locked nobody can, so a pool does not have to trust its operator.
    pub fn cancel(env: Env, nonce: u64) -> Result<(), Error> {
        let run = run(&env, nonce)?;
        run.operator.require_auth();
        if run.left > 0 {
            return Err(Error::Locked);
        }
        FlashSellerClient::new(&env, &links(&env).seller).cancel(&nonce);
        env.storage().persistent().remove(&Key::Run(nonce));
        Ok(())
    }
}

fn run(env: &Env, nonce: u64) -> Result<Run, Error> {
    let store = env.storage().persistent();
    store.get(&Key::Run(nonce)).ok_or(Error::NoOrder)
}

fn save(env: &Env, nonce: u64, run: &Run) {
    let store = env.storage().persistent();
    store.set(&Key::Run(nonce), run);
    store.extend_ttl(&Key::Run(nonce), BUMP, BUMP);
}

/// A borrower that the issuer has frozen, or whose trustline is gone, must not be able to
/// block its own liquidation. Its collateral waits here.
fn keep(env: &Env, borrower: &Address, surplus: i128) -> Result<(), Error> {
    let store = env.storage().persistent();
    let key = Key::Kept(borrower.clone());
    let kept: i128 = store.get(&key).unwrap_or(0);
    let total = kept.checked_add(surplus).ok_or(Error::Arithmetic)?;
    store.set(&key, &total);
    store.extend_ttl(&key, BUMP, BUMP);
    Ok(())
}

/// Let the pool collect at most `amount` from this contract, within this ledger only.
fn approve(env: &Env, token: &Address, pool: &Address, amount: i128) {
    let me = env.current_contract_address();
    TokenClient::new(env, token).approve(&me, pool, &amount, &env.ledger().sequence());
}

fn repay(asset: &Address) -> Request {
    Request {
        request_type: blend::REPAY,
        address: asset.clone(),
        amount: ALL,
    }
}

/// Take a flash loan of the gated asset, delivered to the flash seller, and end with no
/// position in the pool.
fn borrow(env: &Env, links: &Links, amount: i128, requests: Vec<Request>) -> Result<(), Error> {
    let loan = FlashLoan {
        contract: links.seller.clone(),
        asset: links.base.clone(),
        amount,
    };
    let left: Positions = BlendPoolClient::new(env, &links.pool).flash_loan(
        &env.current_contract_address(),
        &loan,
        &requests,
    );
    if !left.liabilities.is_empty() || !left.collateral.is_empty() {
        return Err(Error::PositionLeft);
    }
    Ok(())
}

#[cfg(test)]
mod test;
