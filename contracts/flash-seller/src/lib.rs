#![no_std]
//! The seller side of a liquidation: receives a flash loan of the gated asset from Blend and
//! sells it inside the same transaction.
//!
//! Every way out may fail. A redemption desk, if the pool has one, is asked first, because it
//! usually pays more. If it is frozen, closed, out of cash or too cheap, the order's buyers
//! take over, and they still can when any one of them is lost.
//!
//! Soroban does not let a contract be entered twice in one call. The keeper is already on
//! the stack when Blend hands out the loan, so the receiver has to be a second contract.
//! It holds no tokens between transactions and takes orders only from its keeper.

use exitfloor_links::{
    Buyers, DeskClient, ExitFloorClient, Fills, Job, OrderKey, Plan, Sale, Terms,
};
use soroban_sdk::{
    auth::{ContractContext, InvokerContractAuthEntry, SubContractInvocation},
    contract, contracterror, contractimpl, contracttype, symbol_short,
    token::TokenClient,
    vec, Address, Env, IntoVal, Vec,
};

/// Payment and asset atoms per whole unit. ExitFloor accepts seven-decimal assets only.
const SCALE: i128 = 10_000_000;
/// Ledgers that an entry lives on after each use: seven days, longer than any order.
const BUMP: u32 = 120_960;
/// All three buyers of an order.
const EVERYONE: u32 = 0b111;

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
    /// The desk took the asset and paid too little. Try again without the desk.
    DeskShort = 5,
    /// The approved buyers cannot take the asset at the floor, or the order is over.
    NoBuyers = 6,
}

#[contracttype]
#[derive(Clone)]
pub struct Links {
    pub keeper: Address,
    pub pool: Address,
    pub exit_floor: Address,
    pub base: Address,
    pub quote: Address,
    pub desk: Option<Address>,
}

#[contracttype]
enum Key {
    Links,
    Nonce,
    Job,
    Sale,
    Terms(u64),
}

fn links(env: &Env) -> Links {
    let store = env.storage().instance();
    store.extend_ttl(BUMP, BUMP);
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
        desk: Option<Address>,
    ) {
        let links = Links {
            keeper,
            pool,
            exit_floor,
            base,
            quote,
            desk,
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
        kept.set(&Key::Terms(nonce), &terms);
        kept.extend_ttl(&Key::Terms(nonce), BUMP, BUMP);
        ExitFloorClient::new(&env, &links.exit_floor).open(&key(&env, nonce), &terms);
        Ok(nonce)
    }

    /// Lock a size while all three buyers are approved.
    pub fn seal(env: Env, nonce: u64, qty: u32) {
        let links = links(&env);
        links.keeper.require_auth();
        ExitFloorClient::new(&env, &links.exit_floor).seal(&key(&env, nonce), &qty);
    }

    pub fn cancel(env: Env, nonce: u64) {
        let links = links(&env);
        links.keeper.require_auth();
        ExitFloorClient::new(&env, &links.exit_floor).cancel(&key(&env, nonce));
    }

    /// Say what to sell out of the loan that the keeper is about to take.
    pub fn assign(env: Env, job: Job) {
        links(&env).keeper.require_auth();
        env.storage().instance().set(&Key::Job, &job);
    }

    /// The latest sale.
    pub fn sale(env: Env) -> Result<Sale, Error> {
        env.storage().instance().get(&Key::Sale).ok_or(Error::NoJob)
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
        if atoms(job.qty)? != amount {
            return Err(Error::WrongSize);
        }
        let terms: Terms = env
            .storage()
            .persistent()
            .get(&Key::Terms(job.nonce))
            .ok_or(Error::NoJob)?;

        let sale = match sell_to_desk(&env, &links, &terms, &job)? {
            Some(sale) => sale,
            None => sell_to_buyers(&env, &links, &terms.buyers, &job)?,
        };
        store.set(&Key::Sale, &sale);
        TokenClient::new(&env, &links.quote).transfer(
            &env.current_contract_address(),
            &links.keeper,
            &sale.received,
        );
        Ok(())
    }
}

/// Offer the asset to the desk for no less than the buyers would pay. `None` if it cannot buy
/// at that price now. The host undoes whatever a failed call did.
fn sell_to_desk(env: &Env, links: &Links, terms: &Terms, job: &Job) -> Result<Option<Sale>, Error> {
    let Some(desk) = links.desk.as_ref().filter(|_| job.desk) else {
        return Ok(None);
    };
    let floor = ExitFloorClient::new(env, &links.exit_floor);
    let plan = match floor.try_preview(&key(env, job.nonce), &job.qty, &EVERYONE) {
        Ok(Ok(plan)) => Some(plan),
        // No route is left through the buyers. The order's floor price still holds.
        _ => None,
    };
    let least = match &plan {
        Some(plan) => plan.out_atoms,
        None => product(job.qty, terms.floor_atoms)?,
    };
    let me = env.current_contract_address();
    let quote = TokenClient::new(env, &links.quote);
    let before = quote.balance(&me);
    let shares = atoms(job.qty)?;
    env.authorize_as_current_contract(vec![env, delivery(env, &links.base, desk, shares)]);
    if !matches!(
        DeskClient::new(env, desk).try_redeem(&me, &shares, &least),
        Ok(Ok(_))
    ) {
        return Ok(None);
    }
    let paid = quote
        .balance(&me)
        .checked_sub(before)
        .ok_or(Error::Arithmetic)?;
    let extra = paid.checked_sub(least).ok_or(Error::Arithmetic)?;
    if extra < 0 {
        return Err(Error::DeskShort);
    }
    let standby = match &plan {
        Some(plan) => pay_standby(env, &quote, &terms.buyers, plan, extra, job.qty)?,
        None => 0,
    };
    Ok(Some(Sale {
        received: paid.checked_sub(standby).ok_or(Error::Arithmetic)?,
        desk: true,
        standby,
    }))
}

/// The buyers have kept cash ready and lose the deal to the desk. What the desk pays above
/// their price is theirs, in proportion to the size each would have bought. A buyer who
/// cannot receive it is skipped, never waited for. Returns the sum that was paid out.
fn pay_standby(
    env: &Env,
    quote: &TokenClient,
    buyers: &Buyers,
    plan: &Plan,
    extra: i128,
    qty: u32,
) -> Result<i128, Error> {
    let me = env.current_contract_address();
    let mut sent = 0i128;
    for (buyer, units) in parts(buyers, &plan.fills) {
        let share = product(units, extra)?
            .checked_div(i128::from(qty))
            .ok_or(Error::Arithmetic)?;
        if share > 0 && quote.try_transfer(&me, buyer, &share) == Ok(Ok(())) {
            sent = sent.checked_add(share).ok_or(Error::Arithmetic)?;
        }
    }
    Ok(sent)
}

/// Sell to the buyers who are approved right now, in the ledger that delivers. ExitFloor
/// refuses any route below the order's floor, and the keeper checks the caller's gain.
///
/// An approved buyer can still be unable to take the asset, for example because its trustline
/// has no room. Then the sale goes through without that buyer.
fn sell_to_buyers(env: &Env, links: &Links, buyers: &Buyers, job: &Job) -> Result<Sale, Error> {
    let floor = ExitFloorClient::new(env, &links.exit_floor);
    let key = key(env, job.nonce);
    for left_out in [0, 0b001, 0b010, 0b100] {
        let Ok(Ok(plan)) = floor.try_preview(&key, &job.qty, &(EVERYONE & !left_out)) else {
            continue;
        };
        env.authorize_as_current_contract(deliveries(env, &links.base, buyers, &plan.fills)?);
        if let Ok(Ok(_)) = floor.try_settle(&key, &job.qty, &plan.mask, &plan.out_atoms) {
            return Ok(Sale {
                received: plan.out_atoms,
                desk: false,
                standby: 0,
            });
        }
    }
    Err(Error::NoBuyers)
}

fn key(env: &Env, nonce: u64) -> OrderKey {
    OrderKey {
        seller: env.current_contract_address(),
        nonce,
    }
}

fn product(qty: u32, each: i128) -> Result<i128, Error> {
    i128::from(qty).checked_mul(each).ok_or(Error::Arithmetic)
}

fn atoms(qty: u32) -> Result<i128, Error> {
    product(qty, SCALE)
}

fn parts<'a>(buyers: &'a Buyers, fills: &Fills) -> [(&'a Address, u32); 3] {
    [
        (&buyers.a, fills.a),
        (&buyers.b, fills.b),
        (&buyers.c, fills.c),
    ]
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
    for (buyer, qty) in parts(buyers, fills) {
        if qty > 0 {
            entries.push_back(delivery(env, base, buyer, atoms(qty)?));
        }
    }
    Ok(entries)
}

fn delivery(env: &Env, base: &Address, to: &Address, amount: i128) -> InvokerContractAuthEntry {
    let args = (env.current_contract_address(), to.clone(), amount);
    InvokerContractAuthEntry::Contract(SubContractInvocation {
        context: ContractContext {
            contract: base.clone(),
            fn_name: symbol_short!("transfer"),
            args: args.into_val(env),
        },
        sub_invocations: vec![env],
    })
}
