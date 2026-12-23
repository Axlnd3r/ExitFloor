#![no_std]
//! Interfaces of the contracts around ExitFloor. Only the parts that are called.
//!
//! The ExitFloor types repeat `contracts/exitfloor/src/types.rs`. Depending on that crate
//! would export its entry points from every contract that uses it.

use soroban_sdk::{contractclient, contracttype, Address, Env, Map, Vec};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OrderKey {
    pub seller: Address,
    pub nonce: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Buyers {
    pub a: Address,
    pub b: Address,
    pub c: Address,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Terms {
    pub buyers: Buyers,
    pub requested: u32,
    pub floor_atoms: i128,
    pub expires_at: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Fills {
    pub a: u32,
    pub b: u32,
    pub c: u32,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Plan {
    pub mask: u32,
    pub fills: Fills,
    pub out_atoms: i128,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Seal {
    pub qty: u32,
    pub q_max: u32,
    pub floor_total: i128,
    pub worst_atoms: i128,
    pub sealed_at: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Receipt {
    pub plan: Plan,
    pub settled_at: u64,
}

#[contractclient(name = "ExitFloorClient")]
pub trait ExitFloor {
    fn open(env: Env, key: OrderKey, terms: Terms);
    fn seal(env: Env, key: OrderKey, qty: u32) -> Seal;
    fn preview(env: Env, key: OrderKey) -> Plan;
    fn settle(env: Env, key: OrderKey, expected_mask: u32, min_out_atoms: i128) -> Receipt;
    fn cancel(env: Env, key: OrderKey);
}

/// One step of a Blend V2 submission. `address` is an asset, or the borrower for a fill.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Request {
    pub address: Address,
    pub amount: i128,
    pub request_type: u32,
}

/// Request types of Blend V2, from `pool/src/pool/actions.rs`.
pub mod blend {
    pub const SUPPLY_COLLATERAL: u32 = 2;
    pub const WITHDRAW_COLLATERAL: u32 = 3;
    pub const BORROW: u32 = 4;
    pub const REPAY: u32 = 5;
    pub const FILL_USER_LIQUIDATION: u32 = 6;
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FlashLoan {
    pub amount: i128,
    pub asset: Address,
    pub contract: Address,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Positions {
    pub collateral: Map<u32, i128>,
    pub liabilities: Map<u32, i128>,
    pub supply: Map<u32, i128>,
}

#[contractclient(name = "BlendPoolClient")]
pub trait BlendPool {
    fn flash_loan(
        env: Env,
        from: Address,
        flash_loan: FlashLoan,
        requests: Vec<Request>,
    ) -> Positions;
}

/// What the flash seller does with the next loan it receives.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Job {
    /// Lock this size in the order, then hand the asset back.
    Seal(u64, u32),
    /// Sell the locked size to the buyers who are approved right now.
    Settle(u64),
}

#[contractclient(name = "FlashSellerClient")]
pub trait FlashSeller {
    fn open(env: Env, terms: Terms) -> u64;
    fn cancel(env: Env, nonce: u64);
    fn assign(env: Env, job: Job);
    fn proceeds(env: Env) -> i128;
}
