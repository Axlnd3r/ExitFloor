#![no_std]
//! Stage for tests: the price feed and the backstop figures that a private Blend V2 pool
//! asks for, a stand-in for a fund's redemption desk, and test cash for whoever wants to try.
//! The admin sets every price. Never point a pool with real funds at it.

use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short, token::TokenClient, Address, Env, Symbol,
};

/// 1.00 with seven decimals.
const PAR: i128 = 10_000_000;
/// What the desk pays for a share, with seven decimals: par less 0.1%.
const DESK_PRICE: i128 = 9_990_000;
/// Seven days at five seconds per ledger.
const BUMP: u32 = 120_960;

/// SEP-40 asset name.
#[contracttype]
#[derive(Clone)]
pub enum Asset {
    Stellar(Address),
    Other(Symbol),
}

#[contracttype]
#[derive(Clone)]
pub struct PriceData {
    pub price: i128,
    pub timestamp: u64,
}

/// What a Blend V2 pool reads from its backstop to decide whether it may lend.
#[contracttype]
#[derive(Clone)]
pub struct PoolBackstopData {
    pub blnd: i128,
    pub q4w_pct: i128,
    pub shares: i128,
    pub token_spot_price: i128,
    pub tokens: i128,
    pub usdc: i128,
}

#[contracttype]
enum Key {
    Admin,
    Base,
    Quote,
    Price(Address),
    /// A price announced for later, and the second from which it holds.
    Next(Address),
}

#[contract]
pub struct Stage;

#[contractimpl]
impl Stage {
    /// Both assets start at 1.00.
    pub fn __constructor(env: Env, admin: Address, base: Address, quote: Address) {
        let store = env.storage().instance();
        store.set(&Key::Admin, &admin);
        store.set(&Key::Base, &base);
        store.set(&Key::Quote, &quote);
        store.set(&Key::Price(base), &PAR);
        store.set(&Key::Price(quote), &PAR);
        store.extend_ttl(BUMP, BUMP);
    }

    /// Announce a price with seven decimals that holds from the second `from`. Until then the
    /// price is 1.00. A test can fix its whole script in advance this way, so that nobody has
    /// to sign when the price falls.
    pub fn set_price(env: Env, asset: Address, price: i128, from: u64) {
        let store = env.storage().instance();
        let admin: Address = store.get(&Key::Admin).expect("set by the constructor");
        admin.require_auth();
        store.set(&Key::Next(asset), &(price, from));
        store.extend_ttl(BUMP, BUMP);
    }

    pub fn decimals(_env: Env) -> u32 {
        7
    }

    pub fn base(_env: Env) -> Asset {
        Asset::Other(symbol_short!("USD"))
    }

    pub fn resolution(_env: Env) -> u32 {
        300
    }

    pub fn lastprice(env: Env, asset: Asset) -> Option<PriceData> {
        let Asset::Stellar(address) = asset else {
            return None;
        };
        let store = env.storage().instance();
        let now = env.ledger().timestamp();
        let price = match store.get::<_, (i128, u64)>(&Key::Next(address.clone())) {
            Some((next, from)) if from <= now => next,
            _ => store.get(&Key::Price(address))?,
        };
        Some(PriceData {
            price,
            timestamp: now,
        })
    }

    /// Stand-in for a redemption desk: buys the gated asset at 0.999 with its own cash. It
    /// fails like a real one when the issuer has frozen it or its cash is gone.
    pub fn redeem(env: Env, from: Address, shares: i128, min_out: i128) -> i128 {
        from.require_auth();
        let store = env.storage().instance();
        let token = |key: Key| -> TokenClient {
            let id: Address = store.get(&key).expect("set by the constructor");
            TokenClient::new(&env, &id)
        };
        let me = env.current_contract_address();
        let paid = shares / PAR * DESK_PRICE;
        assert!(paid >= min_out, "the desk does not pay that much");
        token(Key::Base).transfer(&from, &me, &shares);
        token(Key::Quote).transfer(&me, &from, &paid);
        paid
    }

    /// Hand out up to 1,000 of the test cash that this contract holds, so that anyone can try
    /// to liquidate the ordinary way.
    pub fn faucet(env: Env, to: Address, amount: i128) {
        assert!(amount <= 1_000 * PAR, "at most 1,000 at a time");
        let quote: Address = env.storage().instance().get(&Key::Quote).expect("set");
        let me = env.current_contract_address();
        TokenClient::new(&env, &quote).transfer(&me, &to, &amount);
    }

    /// Figures of a well-funded backstop, so that the pool can be active.
    pub fn pool_data(_env: Env, _pool: Address) -> PoolBackstopData {
        PoolBackstopData {
            blnd: 5_000_000_000_000,
            q4w_pct: 0,
            shares: 1_000_000_000_000,
            token_spot_price: 10_000_000,
            tokens: 1_000_000_000_000,
            usdc: 1_250_000_000_000,
        }
    }
}
