//! Liquidations against the published Blend V2 pool Wasm
//! (`a41fc53d6753b6c04eb15b021c55052366a4c8e0e21bc72700f461264ec1350e`, from
//! blend-contract-sdk 2.25.0). Only the pool's price feed and backstop figures are staged.
extern crate std;

use exitfloor::{ExitFloor, ExitFloorClient, OrderKey, Phase};
use exitfloor_flash_seller::{FlashSeller, FlashSellerClient};
use exitfloor_links::{blend, Buyers, Job, Positions, Request, Terms};
use exitfloor_stage::{Stage, StageClient};
use soroban_sdk::{
    contractclient, contracttype,
    testutils::{Address as _, EnvTestConfig, IssuerFlags, Ledger as _},
    token::{StellarAssetClient, TokenClient},
    vec, Address, Env, Map, String, Vec,
};

use crate::{Error, Keeper, KeeperClient, Outcome, SCALE};

const BLEND_POOL: &[u8] = include_bytes!("../testdata/blend_pool_v2.wasm");
const T0: u64 = 1_765_800_000;
const DEADLINE: u64 = T0 + 3_600;
const FLOOR: i128 = 9_700_000;
const COLLATERAL: i128 = 1_070;
const DEBT: i128 = 950;
/// Blend refuses to liquidate more of a loan than brings it back to health. Here that is
/// 80%: 760 tUSD of debt for 822.68 tBILL of collateral.
const SHARE: u32 = 80;
/// The auction opens one ledger after it is created. 200 ledgers later all of it is on offer.
const FULL: u32 = 201;

#[contracttype]
#[derive(Clone)]
pub struct ReserveConfig {
    pub c_factor: u32,
    pub decimals: u32,
    pub enabled: bool,
    pub index: u32,
    pub l_factor: u32,
    pub max_util: u32,
    pub r_base: u32,
    pub r_one: u32,
    pub r_three: u32,
    pub r_two: u32,
    pub reactivity: u32,
    pub supply_cap: i128,
    pub util: u32,
}

#[contracttype]
#[derive(Clone)]
pub struct AuctionData {
    pub bid: Map<Address, i128>,
    pub block: u32,
    pub lot: Map<Address, i128>,
}

#[contractclient(name = "PoolClient")]
#[allow(dead_code)]
pub trait Pool {
    fn queue_set_reserve(env: Env, asset: Address, metadata: ReserveConfig);
    fn set_reserve(env: Env, asset: Address) -> u32;
    fn set_status(env: Env, pool_status: u32);
    fn submit(
        env: Env,
        from: Address,
        spender: Address,
        to: Address,
        requests: Vec<Request>,
    ) -> Positions;
    fn new_auction(
        env: Env,
        auction_type: u32,
        user: Address,
        bid: Vec<Address>,
        lot: Vec<Address>,
        percent: u32,
    ) -> AuctionData;
    fn get_positions(env: Env, address: Address) -> Positions;
}

struct Asset<'a> {
    id: Address,
    token: TokenClient<'a>,
    admin: StellarAssetClient<'a>,
}

impl Asset<'_> {
    fn new(env: &Env, gated: bool) -> Self {
        let sac = env.register_stellar_asset_contract_v2(Address::generate(env));
        if gated {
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

    fn units(&self, who: &Address) -> i128 {
        self.token.balance(who)
    }
}

/// A Blend pool with one loan: 1,070 tBILL of collateral against 950 tUSD of debt.
struct Market<'a> {
    env: Env,
    base: Asset<'a>,
    quote: Asset<'a>,
    stage: StageClient<'a>,
    pool: PoolClient<'a>,
    floor: ExitFloorClient<'a>,
    keeper: KeeperClient<'a>,
    seller: Address,
    borrower: Address,
    operator: Address,
    buyers: [Address; 3],
}

impl Market<'_> {
    fn new() -> Self {
        let env = Env::new_with_config(EnvTestConfig {
            capture_snapshot_at_drop: false,
        });
        env.mock_all_auths();
        env.cost_estimate().budget().reset_unlimited();
        env.ledger().with_mut(|l| {
            l.timestamp = T0;
            l.sequence_number = 1_000;
            l.min_persistent_entry_ttl = 100_000;
            l.max_entry_ttl = 3_000_000;
        });
        let (base, quote) = (Asset::new(&env, true), Asset::new(&env, false));
        let admin = Address::generate(&env);
        let prices = (admin.clone(), base.id.clone(), quote.id.clone());
        let stage = StageClient::new(&env, &env.register(Stage, prices));

        let name = String::from_str(&env, "Gated bills");
        // The pool's constructor asks for its admin's signature below the top-level call.
        env.mock_all_auths_allowing_non_root_auth();
        let pool_id = env.register(
            BLEND_POOL,
            (
                admin.clone(),
                name,
                stage.address.clone(),
                1_000_000u32,
                4u32,
                0i128,
                stage.address.clone(),
                Address::generate(&env),
            ),
        );
        // Everything else must be authorized exactly as on the network.
        env.mock_all_auths();
        let pool = PoolClient::new(&env, &pool_id);
        for (asset, c_factor) in [(&base.id, 9_000_000), (&quote.id, 0)] {
            pool.queue_set_reserve(asset, &reserve(c_factor));
            pool.set_reserve(asset);
        }
        pool.set_status(&0);

        let floor_id = env.register(ExitFloor, (base.id.clone(), quote.id.clone()));
        // The two contracts name each other, so the seller's address is fixed first.
        let seller = Address::generate(&env);
        let links = |first: &Address| {
            (
                first.clone(),
                pool_id.clone(),
                floor_id.clone(),
                base.id.clone(),
                quote.id.clone(),
            )
        };
        let keeper_id = env.register(Keeper, links(&seller));
        env.register_at(&seller, FlashSeller, links(&keeper_id));

        let buyers = [(); 3].map(|()| Address::generate(&env));
        let borrower = Address::generate(&env);
        for who in [&pool_id, &keeper_id, &seller, &borrower]
            .into_iter()
            .chain(&buyers)
        {
            base.admin.set_authorized(who, &true);
        }
        let market = Market {
            stage,
            pool,
            floor: ExitFloorClient::new(&env, &floor_id),
            keeper: KeeperClient::new(&env, &keeper_id),
            seller,
            borrower,
            operator: Address::generate(&env),
            buyers,
            base,
            quote,
            env,
        };
        market.lend();
        market
    }

    fn lend(&self) {
        let lender = Address::generate(&self.env);
        self.quote.admin.mint(&lender, &(5_000 * SCALE));
        self.submit(&lender, &[(0, &self.quote.id, 5_000)]);
        self.base.admin.mint(&self.borrower, &(COLLATERAL * SCALE));
        self.submit(
            &self.borrower,
            &[
                (blend::SUPPLY_COLLATERAL, &self.base.id, COLLATERAL),
                (blend::BORROW, &self.quote.id, DEBT),
            ],
        );
    }

    fn submit(&self, who: &Address, steps: &[(u32, &Address, i128)]) -> Positions {
        let mut requests = vec![&self.env];
        for (request_type, address, amount) in steps {
            requests.push_back(Request {
                request_type: *request_type,
                address: (*address).clone(),
                amount: *amount * SCALE,
            });
        }
        self.pool.submit(who, who, who, &requests)
    }

    /// tBILL falls to 0.97, the loan is under water, anyone starts Blend's auction.
    fn start_auction(&self) {
        self.stage.set_price(&self.base.id, &FLOOR);
        self.pool.new_auction(
            &0,
            &self.borrower,
            &vec![&self.env, self.quote.id.clone()],
            &vec![&self.env, self.base.id.clone()],
            &SHARE,
        );
    }

    fn open(&self) -> u64 {
        let [a, b, c] = self.buyers.clone();
        let terms = Terms {
            buyers: Buyers { a, b, c },
            requested: 822,
            floor_atoms: FLOOR,
            expires_at: DEADLINE,
        };
        self.keeper.open(&self.operator, &terms)
    }

    fn key(&self, nonce: u64) -> OrderKey {
        OrderKey {
            seller: self.seller.clone(),
            nonce,
        }
    }

    /// The README book: 600 at 0.99, 400 at 0.98, 600 at 0.96.
    fn fund(&self, nonce: u64) {
        let book = [(600, 9_900_000), (400, 9_800_000), (600, 9_600_000)];
        for (slot, (cap, px)) in book.into_iter().enumerate() {
            self.quote
                .admin
                .mint(&self.buyers[slot], &(i128::from(cap) * px));
            self.floor
                .fund(&self.key(nonce), &(slot as u32), &cap, &px, &DEADLINE);
        }
    }

    fn armed(&self) -> u64 {
        self.start_auction();
        let nonce = self.open();
        self.fund(nonce);
        self.keeper.arm(&nonce, &800);
        nonce
    }

    /// Ledgers close every five seconds. Blend's lot grows by 0.5% per ledger.
    fn wait(&self, ledgers: u32) {
        self.env.ledger().with_mut(|l| {
            l.sequence_number += ledgers;
            l.timestamp += u64::from(ledgers) * 5;
        });
    }

    fn revoke(&self, slot: usize) {
        self.base.admin.set_authorized(&self.buyers[slot], &false);
    }

    fn liquidate(&self, nonce: u64) -> Outcome {
        self.keeper
            .liquidate(&nonce, &self.borrower, &100, &0, &self.borrower)
    }

    fn assert_nothing_left_behind(&self) {
        for who in [&self.keeper.address, &self.seller, &self.floor.address] {
            assert_eq!(self.base.units(who), 0);
        }
        for who in [&self.keeper.address, &self.seller] {
            assert_eq!(self.quote.units(who), 0);
        }
        let left = self.pool.get_positions(&self.keeper.address);
        assert!(left.liabilities.is_empty() && left.collateral.is_empty());
    }
}

fn reserve(c_factor: u32) -> ReserveConfig {
    ReserveConfig {
        c_factor,
        decimals: 7,
        enabled: true,
        index: 0,
        l_factor: 10_000_000,
        max_util: 9_500_000,
        r_base: 100_000,
        r_one: 500_000,
        r_three: 15_000_000,
        r_two: 5_000_000,
        reactivity: 0,
        supply_cap: 100_000_000 * SCALE,
        util: 8_000_000,
    }
}

#[test]
fn an_operator_without_cash_or_approval_clears_the_loan_after_losing_a_buyer() {
    let m = Market::new();
    assert!(!m.base.admin.authorized(&m.operator));
    let nonce = m.armed();
    m.wait(FULL);
    m.revoke(0);

    let done = m.liquidate(nonce);
    assert_eq!(done.received, 776 * SCALE);
    assert_eq!(done.received, done.repaid + done.gain);
    // The debt grew by a few cents of interest since the loan was made.
    assert!(done.repaid > 760 * SCALE && done.repaid < 761 * SCALE);
    assert!(done.surplus > 22 * SCALE && done.surplus < 23 * SCALE);

    assert_eq!(m.quote.units(&m.operator), done.gain);
    assert_eq!(m.base.units(&m.operator), 0);
    assert_eq!(m.base.units(&m.buyers[0]), 0);
    assert_eq!(m.base.units(&m.buyers[1]), 400 * SCALE);
    assert_eq!(m.base.units(&m.buyers[2]), 400 * SCALE);
    assert_eq!(m.base.units(&m.borrower), done.surplus);
    // The rest of the loan stays open and is healthy again: Blend starts no new auction.
    assert!(!m.pool.get_positions(&m.borrower).liabilities.is_empty());
    let (debt, lot) = (
        vec![&m.env, m.quote.id.clone()],
        vec![&m.env, m.base.id.clone()],
    );
    assert!(m
        .pool
        .try_new_auction(&0, &m.borrower, &debt, &lot, &50)
        .is_err());
    assert_eq!(m.floor.claim(&m.key(nonce), &0), 594 * SCALE);
    assert_eq!(m.floor.claim(&m.key(nonce), &2), 192 * SCALE);
    m.assert_nothing_left_behind();
}

#[test]
fn with_every_buyer_present_the_operator_earns_more() {
    let m = Market::new();
    let nonce = m.armed();
    m.wait(FULL);
    let done = m.liquidate(nonce);
    assert_eq!(done.received, 790 * SCALE);
    m.assert_nothing_left_behind();
}

#[test]
fn without_the_keeper_an_unapproved_liquidator_cannot_take_the_collateral_out() {
    let m = Market::new();
    m.start_auction();
    m.wait(FULL);
    // This liquidator even brings the cash.
    m.quote.admin.mint(&m.operator, &(2_000 * SCALE));
    let steps = |last: Option<Request>| {
        let mut requests = vec![
            &m.env,
            Request {
                request_type: blend::FILL_USER_LIQUIDATION,
                address: m.borrower.clone(),
                amount: 100,
            },
            Request {
                request_type: blend::REPAY,
                address: m.quote.id.clone(),
                amount: 1_000 * SCALE,
            },
        ];
        requests.extend(last);
        requests
    };
    let take = Request {
        request_type: blend::WITHDRAW_COLLATERAL,
        address: m.base.id.clone(),
        amount: COLLATERAL * SCALE,
    };
    let who = &m.operator;
    assert!(m
        .pool
        .try_submit(who, who, who, &steps(Some(take)))
        .is_err());
    // It can repay the loan, but then its money is stuck in collateral it may not hold.
    let stuck = m.pool.submit(who, who, who, &steps(None));
    assert!(!stuck.collateral.is_empty());
}

#[test]
fn sealing_first_is_what_protects_the_liquidation() {
    let m = Market::new();
    m.start_auction();
    let nonce = m.open();
    m.fund(nonce);
    m.revoke(0);
    // Too late to lock a size: ExitFloor wants all three buyers approved at that moment.
    assert!(m.keeper.try_arm(&nonce, &800).is_err());
    m.wait(FULL);
    let refused = m
        .keeper
        .try_liquidate(&nonce, &m.borrower, &100, &0, &m.borrower);
    assert_eq!(refused, Err(Ok(Error::NotArmed)));
}

#[test]
fn an_early_fill_that_cannot_cover_the_debt_changes_nothing() {
    let m = Market::new();
    let nonce = m.armed();
    // After 100 ledgers the auction hands over half the collateral for all of the debt.
    m.wait(100);
    assert!(m
        .keeper
        .try_liquidate(&nonce, &m.borrower, &100, &0, &m.borrower)
        .is_err());
    assert_eq!(m.floor.order(&m.key(nonce)).unwrap().phase, Phase::Sealed);
    m.wait(FULL - 100);
    m.liquidate(nonce);
}

#[test]
fn buyers_cash_must_repay_the_whole_debt() {
    let m = Market::new();
    m.start_auction();
    let nonce = m.open();
    m.fund(nonce);
    // Without A, 700 units bring 392 + 288 = 680 tUSD. The debt is 760.
    m.keeper.arm(&nonce, &700);
    m.revoke(0);
    m.wait(FULL);
    assert!(m
        .keeper
        .try_liquidate(&nonce, &m.borrower, &100, &0, &m.borrower)
        .is_err());
    m.assert_nothing_left_behind();
}

#[test]
fn a_gain_below_the_operators_minimum_is_refused() {
    let m = Market::new();
    let nonce = m.armed();
    m.wait(FULL);
    let refused = m
        .keeper
        .try_liquidate(&nonce, &m.borrower, &100, &(100 * SCALE), &m.borrower);
    assert_eq!(refused, Err(Ok(Error::LowGain)));
}

#[test]
fn losing_two_buyers_stops_the_sale_and_returns_every_deposit() {
    let m = Market::new();
    let nonce = m.armed();
    m.revoke(0);
    m.revoke(1);
    m.wait(FULL);
    assert!(m
        .keeper
        .try_liquidate(&nonce, &m.borrower, &100, &0, &m.borrower)
        .is_err());
    m.keeper.cancel(&nonce);
    let back: i128 = (0..3).map(|slot| m.floor.claim(&m.key(nonce), &slot)).sum();
    assert_eq!(back, 1_562 * SCALE);
    assert_eq!(m.keeper.try_cancel(&nonce), Err(Ok(Error::NoOrder)));
}

#[test]
fn only_the_operator_and_the_pool_can_drive_the_contracts() {
    let m = Market::new();
    let nonce = m.armed();
    m.wait(FULL);
    let seller = FlashSellerClient::new(&m.env, &m.seller);
    m.env.set_auths(&[]);
    let (borrower, base) = (&m.borrower, &m.base.id);
    assert!(m
        .keeper
        .try_liquidate(&nonce, borrower, &100, &0, borrower)
        .is_err());
    assert!(m.keeper.try_arm(&nonce, &1).is_err());
    assert!(m.keeper.try_cancel(&nonce).is_err());
    assert!(seller.try_assign(&Job::Seal(nonce, 1)).is_err());
    assert!(seller.try_cancel(&nonce).is_err());
    assert!(seller
        .try_exec_op(&m.keeper.address, base, &SCALE, &0)
        .is_err());
}

#[test]
fn a_loan_that_the_keeper_did_not_take_is_refused() {
    let m = Market::new();
    let nonce = m.armed();
    let seller = FlashSellerClient::new(&m.env, &m.seller);
    let base = &m.base.id;
    type E = exitfloor_flash_seller::Error;
    let by = |caller: &Address, asset: &Address| seller.try_exec_op(caller, asset, &SCALE, &0);
    assert_eq!(by(&m.operator, base), Err(Ok(E::WrongLoan)));
    assert_eq!(by(&m.keeper.address, &m.quote.id), Err(Ok(E::WrongLoan)));
    assert_eq!(by(&m.keeper.address, base), Err(Ok(E::NoJob)));
    seller.assign(&Job::Seal(nonce, 2));
    assert_eq!(by(&m.keeper.address, base), Err(Ok(E::WrongSize)));
}
