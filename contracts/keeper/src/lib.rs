#![no_std]
//! Liquidates issuer-gated collateral on Blend V2 with buyers lined up in ExitFloor.
//!
//! A liquidator normally needs cash to repay the loan and the issuer's approval to receive
//! the collateral. With the keeper it needs neither. One transaction borrows the collateral
//! from the pool, sells it to approved buyers through ExitFloor, repays the loan with their
//! cash and returns what was borrowed. If any part fails, nothing happens.
//!
//! The issuer approves this contract and its flash seller once. Both can move the asset only
//! along the paths below, and neither holds tokens between transactions.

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
const BUMP: u32 = 120_960;

#[contracterror]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    /// The order is unknown, finished or cancelled.
    NoOrder = 1,
    /// The size has not been locked with `arm`.
    NotArmed = 2,
    /// The pool still shows a position for this contract.
    PositionLeft = 3,
    /// The gain is below the operator's minimum.
    LowGain = 4,
    Arithmetic = 5,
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

/// Who runs an order, and the atoms of collateral it has locked. Zero until `arm`.
#[contracttype]
#[derive(Clone)]
struct Run {
    operator: Address,
    amount: i128,
}

#[contracttype]
enum Key {
    Links,
    Run(u64),
}

/// What a liquidation did, in atoms.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Outcome {
    /// Paid by the buyers.
    pub received: i128,
    /// Repaid to the pool.
    pub repaid: i128,
    /// Kept by the operator, in the payment asset.
    pub gain: i128,
    /// Collateral left after the sale, sent to the address the operator named.
    pub surplus: i128,
}

#[contractevent(topics = ["liquidated"])]
pub struct Liquidated {
    #[topic]
    pub borrower: Address,
    #[topic]
    pub operator: Address,
    pub nonce: u64,
    pub received: i128,
    pub repaid: i128,
    pub gain: i128,
    pub surplus: i128,
}

fn links(env: &Env) -> Links {
    let store = env.storage().instance();
    store.extend_ttl(BUMP / 2, BUMP);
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

    /// Open a sale of collateral that is about to be liquidated. Buyers fund it in ExitFloor
    /// under the seller `links().seller` and the returned number.
    pub fn open(env: Env, operator: Address, terms: Terms) -> u64 {
        operator.require_auth();
        let nonce = FlashSellerClient::new(&env, &links(&env).seller).open(&terms);
        let amount = 0;
        save(&env, nonce, &Run { operator, amount });
        nonce
    }

    /// Lock the size while all three buyers are still approved.
    ///
    /// ExitFloor locks a size only for a seller that holds the asset, so the collateral is
    /// borrowed from the pool for the length of this call. From here on the sale survives
    /// the loss of any one buyer until the order's deadline.
    pub fn arm(env: Env, nonce: u64, qty: u32) -> Result<(), Error> {
        let mut run = run(&env, nonce)?;
        run.operator.require_auth();
        let links = links(&env);
        let amount = i128::from(qty)
            .checked_mul(SCALE)
            .ok_or(Error::Arithmetic)?;
        FlashSellerClient::new(&env, &links.seller).assign(&Job::Seal(nonce, qty));
        approve(&env, &links.base, &links.pool, amount);
        let requests = vec![&env, repay(&links.base)];
        borrow(&env, &links, amount, requests)?;
        run.amount = amount;
        save(&env, nonce, &run);
        Ok(())
    }

    /// Fill `percent` of the borrower's liquidation auction and settle the order with it.
    ///
    /// The buyers' cash must repay all the debt that comes with that share of the auction.
    /// The rest of the cash goes to the operator. Collateral beyond the size sold goes to
    /// `surplus_to`, which the issuer must have approved.
    pub fn liquidate(
        env: Env,
        nonce: u64,
        borrower: Address,
        percent: u32,
        min_gain: i128,
        surplus_to: Address,
    ) -> Result<Outcome, Error> {
        let Run { operator, amount } = run(&env, nonce)?;
        operator.require_auth();
        if amount == 0 {
            return Err(Error::NotArmed);
        }
        let links = links(&env);
        let me = env.current_contract_address();
        let base = TokenClient::new(&env, &links.base);
        let quote = TokenClient::new(&env, &links.quote);
        let (base_before, quote_before) = (base.balance(&me), quote.balance(&me));

        let seller = FlashSellerClient::new(&env, &links.seller);
        seller.assign(&Job::Settle(nonce));
        // Blend takes only what is owed. This contract has only what the buyers just paid.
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
        if surplus > 0 {
            base.transfer(&me, &surplus_to, &surplus);
        }
        if gain > 0 {
            quote.transfer(&me, &operator, &gain);
        }
        env.storage().persistent().remove(&Key::Run(nonce));

        let received = seller.proceeds();
        let outcome = Outcome {
            received,
            repaid: received.checked_sub(gain).ok_or(Error::Arithmetic)?,
            gain,
            surplus,
        };
        Liquidated {
            borrower,
            operator,
            nonce,
            received,
            repaid: outcome.repaid,
            gain,
            surplus,
        }
        .publish(&env);
        Ok(outcome)
    }

    /// Release the buyers, for example when someone else filled the auction first.
    pub fn cancel(env: Env, nonce: u64) -> Result<(), Error> {
        run(&env, nonce)?.operator.require_auth();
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
    store.extend_ttl(&Key::Run(nonce), BUMP / 2, BUMP);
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
