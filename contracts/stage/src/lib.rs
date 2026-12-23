#![no_std]
//! Stage for tests: the price feed and the backstop figures that a private Blend V2 pool
//! asks for. The admin sets every price. Never point a pool with real funds at it.

use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Address, Env, Symbol};

/// 1.00 with seven decimals.
const PAR: i128 = 10_000_000;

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
    Price(Address),
}

#[contract]
pub struct Stage;

#[contractimpl]
impl Stage {
    /// Both assets start at 1.00.
    pub fn __constructor(env: Env, admin: Address, base: Address, quote: Address) {
        let store = env.storage().instance();
        store.set(&Key::Admin, &admin);
        store.set(&Key::Price(base), &PAR);
        store.set(&Key::Price(quote), &PAR);
    }

    /// Set a price with seven decimals.
    pub fn set_price(env: Env, asset: Address, price: i128) {
        let store = env.storage().instance();
        let admin: Address = store.get(&Key::Admin).expect("set by the constructor");
        admin.require_auth();
        store.set(&Key::Price(asset), &price);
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
        let price = env.storage().instance().get(&Key::Price(address))?;
        Some(PriceData {
            price,
            timestamp: env.ledger().timestamp(),
        })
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
