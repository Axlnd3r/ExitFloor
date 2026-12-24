use soroban_sdk::{contracttype, Address};

/// The immutable base (asset) and quote (payment) SACs of this deployment.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Pair {
    pub base: Address,
    pub quote: Address,
}

/// Order identity. The seller is part of the key.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OrderKey {
    pub seller: Address,
    pub nonce: u64,
}

/// Three named buyers in fixed slots A, B and C.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Buyers {
    pub a: Address,
    pub b: Address,
    pub c: Address,
}

/// Seller terms fixed at `open`.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Terms {
    pub buyers: Buyers,
    pub requested: u32,
    pub floor_atoms: i128,
    pub expires_at: u64,
}

/// One funded bid. `cap` and `px_atoms` never change after funding.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Bid {
    pub cap: u32,
    pub px_atoms: i128,
    pub remaining_atoms: i128,
}

// SDK 30 note: the blueprint schema writes `Option<Bid>`, `Option<Seal>` and
// `Option<Receipt>`. soroban-sdk 30 cannot derive XDR conversions for an
// `Option<custom struct>` field when testutils are enabled, so these three
// options are explicit two-case enums with the same meaning.

/// A buyer slot: `Option<Bid>` in the blueprint. A funded slot stays
/// `Funded` even after its remainder reaches zero.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Slot {
    Empty,
    Funded(Bid),
}

/// `Option<Seal>` in the blueprint.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SealRecord {
    Absent,
    Present(Seal),
}

/// `Option<Receipt>` in the blueprint: the latest sale.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ReceiptRecord {
    Absent,
    Present(Receipt),
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Book {
    pub a: Slot,
    pub b: Slot,
    pub c: Slot,
}

/// Whole base units per slot.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Fills {
    pub a: u32,
    pub b: u32,
    pub c: u32,
}

/// Proceeds in quote atoms; `None` means no full fill.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Scenarios {
    pub normal: Option<i128>,
    pub no_a: Option<i128>,
    pub no_b: Option<i128>,
    pub no_c: Option<i128>,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Stress {
    pub at_request: Scenarios,
    pub q_max: u32,
    pub worst_at_max: Option<i128>,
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
pub struct Plan {
    pub mask: u32,
    pub fills: Fills,
    pub out_atoms: i128,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Receipt {
    pub plan: Plan,
    pub settled_at: u64,
}

#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Phase {
    Funding,
    Sealed,
    Settled,
    Cancelled,
    Expired,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Order {
    pub terms: Terms,
    pub phase: Phase,
    pub book: Book,
    pub seal: SealRecord,
    pub receipt: ReceiptRecord,
}

/// Actual quote SAC balance of the contract and aggregate owed cash.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Reserves {
    pub owed_atoms: i128,
    pub balance_atoms: i128,
}

/// Storage keys. `Pair` and `Owed` live in instance storage, orders in
/// persistent storage.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    Pair,
    Owed,
    Order(OrderKey),
}

impl Buyers {
    /// Buyer address for a validated slot (0, 1 or 2).
    pub fn get(&self, slot: u32) -> Option<&Address> {
        match slot {
            0 => Some(&self.a),
            1 => Some(&self.b),
            2 => Some(&self.c),
            _ => None,
        }
    }
}

impl Slot {
    pub fn bid(&self) -> Option<&Bid> {
        match self {
            Slot::Empty => None,
            Slot::Funded(bid) => Some(bid),
        }
    }

    pub fn bid_mut(&mut self) -> Option<&mut Bid> {
        match self {
            Slot::Empty => None,
            Slot::Funded(bid) => Some(bid),
        }
    }
}

impl Order {
    pub fn seal(&self) -> Option<&Seal> {
        match &self.seal {
            SealRecord::Absent => None,
            SealRecord::Present(seal) => Some(seal),
        }
    }

    pub fn receipt(&self) -> Option<&Receipt> {
        match &self.receipt {
            ReceiptRecord::Absent => None,
            ReceiptRecord::Present(receipt) => Some(receipt),
        }
    }
}

impl Book {
    pub fn empty() -> Self {
        Book {
            a: Slot::Empty,
            b: Slot::Empty,
            c: Slot::Empty,
        }
    }

    pub fn get(&self, slot: u32) -> Option<&Slot> {
        match slot {
            0 => Some(&self.a),
            1 => Some(&self.b),
            2 => Some(&self.c),
            _ => None,
        }
    }

    pub fn get_mut(&mut self, slot: u32) -> Option<&mut Slot> {
        match slot {
            0 => Some(&mut self.a),
            1 => Some(&mut self.b),
            2 => Some(&mut self.c),
            _ => None,
        }
    }
}

impl Fills {
    pub fn from_array(f: [u32; 3]) -> Self {
        Fills {
            a: f[0],
            b: f[1],
            c: f[2],
        }
    }

    pub fn get(&self, slot: u32) -> u32 {
        match slot {
            0 => self.a,
            1 => self.b,
            2 => self.c,
            _ => 0,
        }
    }
}
