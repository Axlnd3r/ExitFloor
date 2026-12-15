//! Host tests. Fixture: a restricted base SAC (required + revocable auth) and a
//! plain quote SAC, one seller holding 1,000 tBILL and three named buyers.
extern crate std;

mod auth;
mod flow;
mod lifecycle;
mod vectors;

use soroban_sdk::{
    testutils::{Address as _, EnvTestConfig, IssuerFlags, Ledger as _},
    token::{StellarAssetClient, TokenClient},
    Address, Env,
};

use crate::{math::SCALE, Buyers, ExitFloor, ExitFloorClient, OrderKey, Terms};

/// Ledger time at the start of every test, in Unix seconds.
pub const T0: u64 = 1_765_800_000;
/// Order window used by the fixture (inside the 3,600 s limit).
pub const WINDOW: u64 = 1_800;
pub const DEADLINE: u64 = T0 + WINDOW;

/// Treasury example from README: floor 0.97 and three bids.
pub const FLOOR: i128 = 9_700_000;
pub const BOOK: [(u32, i128); 3] = [(600, 9_900_000), (400, 9_800_000), (600, 9_600_000)];

/// Test env without snapshot files: assertions here are the record, and
/// snapshot writes are slow on mounted Windows drives under WSL.
pub fn test_env() -> Env {
    Env::new_with_config(EnvTestConfig {
        capture_snapshot_at_drop: false,
    })
}

pub struct Asset<'a> {
    pub id: Address,
    pub token: TokenClient<'a>,
    pub admin: StellarAssetClient<'a>,
}

impl Asset<'_> {
    fn new(env: &Env, restricted: bool) -> Self {
        let sac = env.register_stellar_asset_contract_v2(Address::generate(env));
        if restricted {
            sac.issuer().set_flag(IssuerFlags::RequiredFlag);
            sac.issuer().set_flag(IssuerFlags::RevocableFlag);
        }
        let id = sac.address();
        Asset {
            token: TokenClient::new(env, &id),
            admin: StellarAssetClient::new(env, &id),
            id,
        }
    }
}

pub struct World<'a> {
    pub env: Env,
    pub id: Address,
    pub ef: ExitFloorClient<'a>,
    pub base: Asset<'a>,
    pub quote: Asset<'a>,
    pub seller: Address,
    pub buyers: [Address; 3],
}

impl World<'_> {
    pub fn new() -> Self {
        Self::build(false)
    }

    /// Quote asset also requires authorization, so a payout can be made to fail.
    pub fn with_restricted_quote() -> Self {
        Self::build(true)
    }

    fn build(restricted_quote: bool) -> Self {
        let env = test_env();
        env.mock_all_auths();
        env.ledger().set_timestamp(T0);
        let base = Asset::new(&env, true);
        let quote = Asset::new(&env, restricted_quote);
        let id = env.register(ExitFloor, (base.id.clone(), quote.id.clone()));
        let ef = ExitFloorClient::new(&env, &id);
        let seller = Address::generate(&env);
        let buyers = [
            Address::generate(&env),
            Address::generate(&env),
            Address::generate(&env),
        ];
        for p in [&seller, &buyers[0], &buyers[1], &buyers[2]] {
            base.admin.set_authorized(p, &true);
            if restricted_quote {
                quote.admin.set_authorized(p, &true);
            }
        }
        if restricted_quote {
            quote.admin.set_authorized(&id, &true);
        }
        base.admin.mint(&seller, &(1_000 * SCALE));
        World {
            env,
            id,
            ef,
            base,
            quote,
            seller,
            buyers,
        }
    }

    pub fn key(&self, nonce: u64) -> OrderKey {
        OrderKey {
            seller: self.seller.clone(),
            nonce,
        }
    }

    pub fn buyer_set(&self) -> Buyers {
        Buyers {
            a: self.buyers[0].clone(),
            b: self.buyers[1].clone(),
            c: self.buyers[2].clone(),
        }
    }

    pub fn terms(&self, requested: u32, floor: i128) -> Terms {
        Terms {
            buyers: self.buyer_set(),
            requested,
            floor_atoms: floor,
            expires_at: DEADLINE,
        }
    }

    pub fn open(&self, nonce: u64, requested: u32, floor: i128) -> OrderKey {
        let key = self.key(nonce);
        self.ef.open(&key, &self.terms(requested, floor));
        key
    }

    /// Mint the exact deposit to the slot's buyer, then fund.
    pub fn fund(&self, key: &OrderKey, slot: u32, cap: u32, px: i128) -> i128 {
        let buyer = &self.buyers[slot as usize];
        self.quote.admin.mint(buyer, &(i128::from(cap) * px));
        self.ef.fund(key, &slot, &cap, &px, &DEADLINE)
    }

    /// Open and fully fund the README treasury example.
    pub fn treasury(&self, nonce: u64) -> OrderKey {
        let key = self.open(nonce, 1_000, FLOOR);
        for (slot, (cap, px)) in BOOK.iter().enumerate() {
            self.fund(&key, slot as u32, *cap, *px);
        }
        key
    }

    /// Issuer revokes or restores a buyer's permission to hold the base asset.
    pub fn set_base_auth(&self, slot: usize, authorized: bool) {
        self.base
            .admin
            .set_authorized(&self.buyers[slot], &authorized);
    }

    pub fn set_time(&self, t: u64) {
        self.env.ledger().set_timestamp(t);
    }

    pub fn base_bal(&self, who: &Address) -> i128 {
        self.base.token.balance(who)
    }

    pub fn quote_bal(&self, who: &Address) -> i128 {
        self.quote.token.balance(who)
    }
}
