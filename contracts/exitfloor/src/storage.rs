//! Storage access and TTL policy (BLUEPRINT §4).

use soroban_sdk::Env;

use crate::error::Error;
use crate::types::{DataKey, Order, OrderKey, Pair};

/// Demo TTL target in ledgers (about seven days at five seconds per ledger).
const TTL_TARGET: u32 = 120_960;
/// Extend when the remaining TTL drops below this. Six days outlast the longest order.
const TTL_THRESHOLD: u32 = 103_680;

/// `(threshold, target)` bounded by the runtime maximum.
fn ttl_policy(env: &Env) -> (u32, u32) {
    let target = TTL_TARGET.min(env.storage().max_ttl());
    (TTL_THRESHOLD.min(target), target)
}

pub fn bump_instance(env: &Env) {
    let (threshold, target) = ttl_policy(env);
    env.storage().instance().extend_ttl(threshold, target);
}

pub fn bump_order(env: &Env, key: &OrderKey) {
    let (threshold, target) = ttl_policy(env);
    env.storage()
        .persistent()
        .extend_ttl(&DataKey::Order(key.clone()), threshold, target);
}

pub fn set_pair(env: &Env, pair: &Pair) {
    env.storage().instance().set(&DataKey::Pair, pair);
}

pub fn pair(env: &Env) -> Pair {
    // Set once by the constructor; absence would be a deployment defect.
    env.storage()
        .instance()
        .get(&DataKey::Pair)
        .expect("pair is set at construction")
}

pub fn init_owed(env: &Env) {
    env.storage().instance().set(&DataKey::Owed, &0i128);
}

pub fn owed(env: &Env) -> i128 {
    env.storage().instance().get(&DataKey::Owed).unwrap_or(0)
}

pub fn set_owed(env: &Env, value: i128) -> Result<(), Error> {
    if value < 0 {
        return Err(Error::Arithmetic);
    }
    env.storage().instance().set(&DataKey::Owed, &value);
    Ok(())
}

pub fn has_order(env: &Env, key: &OrderKey) -> bool {
    env.storage().persistent().has(&DataKey::Order(key.clone()))
}

pub fn order(env: &Env, key: &OrderKey) -> Option<Order> {
    env.storage().persistent().get(&DataKey::Order(key.clone()))
}

pub fn load(env: &Env, key: &OrderKey) -> Result<Order, Error> {
    order(env, key).ok_or(Error::NotFound)
}

pub fn save(env: &Env, key: &OrderKey, order: &Order) {
    env.storage()
        .persistent()
        .set(&DataKey::Order(key.clone()), order);
}
