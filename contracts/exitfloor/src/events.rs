//! Typed events (BLUEPRINT §9). Topics: event name, seller, nonce and, for
//! funding and claims, the slot. Payloads never dump a whole order.

use soroban_sdk::{contractevent, Address};

use crate::types::Fills;

#[contractevent(topics = ["opened"])]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OpenedEvent {
    #[topic]
    pub seller: Address,
    #[topic]
    pub nonce: u64,
    pub requested: u32,
    pub floor_atoms: i128,
    pub expires_at: u64,
}

#[contractevent(topics = ["funded"])]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FundedEvent {
    #[topic]
    pub seller: Address,
    #[topic]
    pub nonce: u64,
    #[topic]
    pub slot: u32,
    pub buyer: Address,
    pub cap: u32,
    pub px_atoms: i128,
    pub deposited_atoms: i128,
}

#[contractevent(topics = ["sealed"])]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SealedEvent {
    #[topic]
    pub seller: Address,
    #[topic]
    pub nonce: u64,
    pub qty: u32,
    pub q_max: u32,
    pub floor_total: i128,
    pub worst_atoms: i128,
}

#[contractevent(topics = ["settled"])]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SettledEvent {
    #[topic]
    pub seller: Address,
    #[topic]
    pub nonce: u64,
    pub mask: u32,
    pub fills: Fills,
    pub out_atoms: i128,
    /// Units still locked for later sales.
    pub left: u32,
    pub settled_at: u64,
}

#[contractevent(topics = ["cancelled"])]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CancelledEvent {
    #[topic]
    pub seller: Address,
    #[topic]
    pub nonce: u64,
    pub timestamp: u64,
}

#[contractevent(topics = ["expired"])]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExpiredEvent {
    #[topic]
    pub seller: Address,
    #[topic]
    pub nonce: u64,
    pub timestamp: u64,
}

#[contractevent(topics = ["claimed"])]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClaimedEvent {
    #[topic]
    pub seller: Address,
    #[topic]
    pub nonce: u64,
    #[topic]
    pub slot: u32,
    pub buyer: Address,
    pub refund_atoms: i128,
}
