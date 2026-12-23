#![no_std]
//! The seller side of a liquidation: receives a flash loan of the gated asset from Blend
//! and sells it through ExitFloor inside the same transaction.
//!
//! Soroban does not let a contract be entered twice in one call. The keeper is already on
//! the stack when Blend hands out the loan, so the receiver has to be a second contract.
//! It holds no tokens between transactions and takes orders only from its keeper.

use exitfloor_links::{Buyers, ExitFloorClient, Fills, Job, OrderKey, Terms};
use soroban_sdk::{
    auth::{ContractContext, InvokerContractAuthEntry, SubContractInvocation},
    contract, contracterror, contractimpl, contracttype, symbol_short,
    token::TokenClient,
    vec, Address, Env, IntoVal, Vec,
};

/// Payment and asset atoms per whole unit. ExitFloor accepts seven-decimal assets only.
const SCALE: i128 = 10_000_000;
const BUMP: u32 = 120_960;

#[contracterror]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    /// The loan did not come from the keeper's own flash loan of the gated asset.
    WrongLoan = 1,
    /// No job was assigned for this loan.
    NoJob = 2,
    /// The loan and the size to sell differ.
    WrongSize = 3,
    Arithmetic = 4,
}

#[contracttype]
#[derive(Clone)]
pub struct Links {
    pub keeper: Address,
    pub pool: Address,
    pub exit_floor: Address,
    pub base: Address,
    pub quote: Address,
}

#[contracttype]
enum Key {
    Links,
    Nonce,
    Job,
    Proceeds,
    Buyers(u64),
}

fn links(env: &Env) -> Links {
    let store = env.storage().instance();
    store.extend_ttl(BUMP / 2, BUMP);
    store.get(&Key::Links).expect("set by the constructor")
}

#[contract]
pub struct FlashSeller;

#[contractimpl]
impl FlashSeller {
    pub fn __constructor(
        env: Env,
        keeper: Address,
        pool: Address,
        exit_floor: Address,
        base: Address,
        quote: Address,
    ) {
        let links = Links {
            keeper,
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

    /// Open an ExitFloor order with this contract as the seller. Returns its number.
    pub fn open(env: Env, terms: Terms) -> Result<u64, Error> {
        let links = links(&env);
        links.keeper.require_auth();
        let store = env.storage().instance();
        let last: u64 = store.get(&Key::Nonce).unwrap_or(0);
        let nonce = last.checked_add(1).ok_or(Error::Arithmetic)?;
        store.set(&Key::Nonce, &nonce);
        let kept = env.storage().persistent();
        kept.set(&Key::Buyers(nonce), &terms.buyers);
        kept.extend_ttl(&Key::Buyers(nonce), BUMP / 2, BUMP);
        ExitFloorClient::new(&env, &links.exit_floor).open(&key(&env, nonce), &terms);
        Ok(nonce)
    }

    pub fn cancel(env: Env, nonce: u64) {
        let links = links(&env);
        links.keeper.require_auth();
        ExitFloorClient::new(&env, &links.exit_floor).cancel(&key(&env, nonce));
    }

    /// Say what to do with the loan that the keeper is about to take.
    pub fn assign(env: Env, job: Job) {
        links(&env).keeper.require_auth();
        env.storage().instance().set(&Key::Job, &job);
    }

    /// Payment atoms received by the latest sale.
    pub fn proceeds(env: Env) -> i128 {
        env.storage().instance().get(&Key::Proceeds).unwrap_or(0)
    }

    /// Flash loan callback of Blend V2. `caller` is the account that took the loan.
    pub fn exec_op(
        env: Env,
        caller: Address,
        token: Address,
        amount: i128,
        fee: i128,
    ) -> Result<(), Error> {
        let links = links(&env);
        links.pool.require_auth();
        if caller != links.keeper || token != links.base || fee != 0 {
            return Err(Error::WrongLoan);
        }
        let store = env.storage().instance();
        let job: Job = store.get(&Key::Job).ok_or(Error::NoJob)?;
        store.remove(&Key::Job);

        let me = env.current_contract_address();
        let floor = ExitFloorClient::new(&env, &links.exit_floor);
        match job {
            Job::Seal(nonce, qty) => {
                if units(qty)? != amount {
                    return Err(Error::WrongSize);
                }
                floor.seal(&key(&env, nonce), &qty);
                TokenClient::new(&env, &links.base).transfer(&me, &links.keeper, &amount);
            }
            Job::Settle(nonce) => {
                let key = key(&env, nonce);
                // Read the approvals now, in the ledger that delivers. ExitFloor refuses any
                // route below the order's floor, and the keeper checks the operator's gain.
                let plan = floor.preview(&key);
                if total(&plan.fills)? != amount {
                    return Err(Error::WrongSize);
                }
                let buyers: Buyers = env
                    .storage()
                    .persistent()
                    .get(&Key::Buyers(nonce))
                    .ok_or(Error::NoJob)?;
                let approved = deliveries(&env, &links.base, &buyers, &plan.fills)?;
                env.authorize_as_current_contract(approved);
                floor.settle(&key, &plan.mask, &plan.out_atoms);
                store.set(&Key::Proceeds, &plan.out_atoms);
                TokenClient::new(&env, &links.quote).transfer(&me, &links.keeper, &plan.out_atoms);
            }
        }
        Ok(())
    }
}

fn key(env: &Env, nonce: u64) -> OrderKey {
    OrderKey {
        seller: env.current_contract_address(),
        nonce,
    }
}

fn units(qty: u32) -> Result<i128, Error> {
    i128::from(qty).checked_mul(SCALE).ok_or(Error::Arithmetic)
}

fn total(fills: &Fills) -> Result<i128, Error> {
    let sum = fills
        .a
        .checked_add(fills.b)
        .and_then(|n| n.checked_add(fills.c));
    units(sum.ok_or(Error::Arithmetic)?)
}

/// ExitFloor moves the asset straight from this contract to the buyers. Approve exactly
/// those transfers and nothing else.
fn deliveries(
    env: &Env,
    base: &Address,
    buyers: &Buyers,
    fills: &Fills,
) -> Result<Vec<InvokerContractAuthEntry>, Error> {
    let mut entries = vec![env];
    for (buyer, qty) in [
        (&buyers.a, fills.a),
        (&buyers.b, fills.b),
        (&buyers.c, fills.c),
    ] {
        if qty == 0 {
            continue;
        }
        let args = (env.current_contract_address(), buyer.clone(), units(qty)?);
        entries.push_back(InvokerContractAuthEntry::Contract(SubContractInvocation {
            context: ContractContext {
                contract: base.clone(),
                fn_name: symbol_short!("transfer"),
                args: args.into_val(env),
            },
            sub_invocations: vec![env],
        }));
    }
    Ok(entries)
}
