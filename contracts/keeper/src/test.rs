//! Liquidations against the published Blend V2 pool Wasm
//! (`a41fc53d6753b6c04eb15b021c55052366a4c8e0e21bc72700f461264ec1350e`, from
//! blend-contract-sdk 2.25.0). Only the pool's price feed and backstop figures are staged,
//! and the redemption desk is a stand-in. People are accounts with trustlines.
extern crate std;

mod desk;
mod standing;

use std::rc::Rc;

use exitfloor::{ExitFloor, ExitFloorClient, OrderKey, Phase};
use exitfloor_flash_seller::{FlashSeller, FlashSellerClient};
use exitfloor_links::{blend, Buyers, Job, Positions, Request, Terms};
use exitfloor_stage::{Stage, StageClient};
use soroban_sdk::{
    contractclient, contracttype,
    testutils::{Address as _, EnvTestConfig, IssuerFlags, Ledger as _, StellarAssetContract},
    token::{StellarAssetClient, TokenClient},
    vec, xdr, Address, Env, Map, String, TryFromVal, Vec,
};

use crate::{Error, Keeper, KeeperClient, Outcome, SCALE};

const BLEND_POOL: &[u8] = include_bytes!("../testdata/blend_pool_v2.wasm");
const T0: u64 = 1_765_800_000;
const DAY: u64 = 86_400;
const DEADLINE: u64 = T0 + 5 * DAY;
const FLOOR: i128 = 9_700_000;
const COLLATERAL: i128 = 1_070;
const DEBT: i128 = 950;
/// Blend refuses to liquidate more of a loan than brings it back to health. Here that is
/// 80%: 760 tUSD of debt for 822.68 tBILL of collateral.
const SHARE: u32 = 80;
/// The auction opens one ledger after it is created. 200 ledgers later all of it is on offer.
const FULL: u32 = 201;
/// The README book: 600 at 0.99, 400 at 0.98, 600 at 0.96. Together 1,562 tUSD.
const BOOK: [(u32, i128); 3] = [(600, 9_900_000), (400, 9_800_000), (600, 9_600_000)];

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

fn entry(env: &Env, key: xdr::LedgerKey, data: xdr::LedgerEntryData) {
    let entry = xdr::LedgerEntry {
        data,
        last_modified_ledger_seq: 0,
        ext: xdr::LedgerEntryExt::V0,
    };
    let (key, entry) = (Rc::new(key), Rc::new(entry));
    env.host().add_ledger_entry(&key, &entry, None).unwrap();
}

fn account_id(who: &Address) -> xdr::AccountId {
    match who.into() {
        xdr::ScAddress::Account(id) => id,
        other => panic!("not an account: {other:?}"),
    }
}

struct Asset<'a> {
    id: Address,
    token: TokenClient<'a>,
    admin: StellarAssetClient<'a>,
    contract: StellarAssetContract,
    env: Env,
}

impl Asset<'_> {
    fn new(env: &Env, gated: bool) -> Self {
        let contract = env.register_stellar_asset_contract_v2(Address::generate(env));
        // The issuers of BENJI and of USDC can both freeze a holder.
        contract.issuer().set_flag(IssuerFlags::RevocableFlag);
        if gated {
            contract.issuer().set_flag(IssuerFlags::RequiredFlag);
        }
        let id = contract.address();
        Asset {
            token: TokenClient::new(env, &id),
            admin: StellarAssetClient::new(env, &id),
            contract,
            env: env.clone(),
            id,
        }
    }

    fn units(&self, who: &Address) -> i128 {
        self.token.balance(who)
    }

    /// Give an account a trustline, or change the limit of the one it has.
    fn line(&self, who: &Address, balance: i128, limit: i64) {
        let account_id = account_id(who);
        let asset = match self.contract.asset() {
            xdr::Asset::CreditAlphanum4(a) => xdr::TrustLineAsset::CreditAlphanum4(a),
            xdr::Asset::CreditAlphanum12(a) => xdr::TrustLineAsset::CreditAlphanum12(a),
            xdr::Asset::Native => unreachable!(),
        };
        let key = xdr::LedgerKey::Trustline(xdr::LedgerKeyTrustLine {
            account_id: account_id.clone(),
            asset: asset.clone(),
        });
        let line = xdr::TrustLineEntry {
            account_id,
            asset,
            balance: balance.try_into().unwrap(),
            limit,
            flags: xdr::TrustLineFlags::AuthorizedFlag as u32,
            ext: xdr::TrustLineEntryExt::V0,
        };
        entry(&self.env, key, xdr::LedgerEntryData::Trustline(line));
    }

    /// The holder leaves no room for more of the asset. Its approval does not change.
    fn fill(&self, who: &Address) {
        let balance = self.units(who);
        self.line(who, balance, balance.max(1).try_into().unwrap());
    }

    fn freeze(&self, who: &Address) {
        self.admin.set_authorized(who, &false);
    }

    fn approve(&self, who: &Address) {
        self.admin.set_authorized(who, &true);
    }
}

/// The ways out that a market offers.
#[derive(Clone, Copy)]
enum Exit {
    Buyers,
    BuyersAndDesk,
    /// A desk that pays this much more than the buyers.
    BuyersAndOddDesk(i128),
}

/// A Blend pool with one loan: 1,070 tBILL of collateral against 950 tUSD of debt.
struct Market<'a> {
    env: Env,
    base: Asset<'a>,
    quote: Asset<'a>,
    /// A third asset that the pool accepts as collateral. Its price stays at 1.00.
    other: Asset<'a>,
    stage: StageClient<'a>,
    /// Holds 2,000 tUSD and pays 0.999. Only some markets link it.
    desk: StageClient<'a>,
    pool: PoolClient<'a>,
    floor: ExitFloorClient<'a>,
    keeper: KeeperClient<'a>,
    seller: Address,
    borrower: Address,
    /// A second borrower, without a loan at first.
    neighbour: Address,
    operator: Address,
    buyers: [Address; 3],
    /// Has no cash, no approval and nothing to do with the order.
    stranger: Address,
}

impl Market<'_> {
    fn new() -> Self {
        Self::with(Exit::Buyers)
    }

    fn with(exit: Exit) -> Self {
        let market = Self::empty(exit, 100_000_000);
        market.lend();
        market
    }

    /// A pool without loans, and the most tBILL that Blend lets it take.
    fn empty(exit: Exit, cap: i128) -> Self {
        let env = Env::new_with_config(EnvTestConfig {
            capture_snapshot_at_drop: false,
        });
        env.mock_all_auths();
        env.cost_estimate().budget().reset_unlimited();
        env.ledger().with_mut(|l| {
            l.timestamp = T0;
            l.sequence_number = 1_000;
            // Far shorter than an order. Entries live on only if the contracts extend them.
            l.min_persistent_entry_ttl = 1_000;
            l.max_entry_ttl = 3_000_000;
        });
        let (base, quote) = (Asset::new(&env, true), Asset::new(&env, false));
        let other = Asset::new(&env, false);
        let admin = Address::generate(&env);
        let stage = || {
            let args = (admin.clone(), base.id.clone(), quote.id.clone());
            StageClient::new(&env, &env.register(Stage, args))
        };
        let (stage, stand_in) = (stage(), stage());
        stage.set_price(&other.id, &SCALE, &0);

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
        for (asset, c_factor, cap) in [
            (&base.id, 9_000_000, cap),
            (&quote.id, 0, 100_000_000),
            (&other.id, 9_000_000, 100_000_000),
        ] {
            pool.queue_set_reserve(asset, &reserve(c_factor, cap));
            pool.set_reserve(asset);
        }
        pool.set_status(&0);

        let floor_id = env.register(ExitFloor, (base.id.clone(), quote.id.clone()));
        // The two contracts name each other, so the seller's address is fixed first.
        let seller = Address::generate(&env);
        let (b, q) = (base.id.clone(), quote.id.clone());
        let links = (seller.clone(), pool_id.clone(), floor_id.clone(), b, q);
        let keeper_id = env.register(Keeper, links);
        let desk_id = match exit {
            Exit::Buyers => None,
            Exit::BuyersAndDesk => Some(stand_in.address.clone()),
            Exit::BuyersAndOddDesk(extra) => {
                let args = (base.id.clone(), quote.id.clone(), extra);
                let odd = env.register(desk::OddDesk, args);
                quote.admin.mint(&odd, &(2_000 * SCALE));
                Some(odd)
            }
        };
        let (b, q) = (base.id.clone(), quote.id.clone());
        let links = (keeper_id.clone(), pool_id.clone(), floor_id.clone(), b, q);
        let links = (links.0, links.1, links.2, links.3, links.4, desk_id.clone());
        env.register_at(&seller, FlashSeller, links);

        let mut number = 0;
        let mut person = || {
            number += 1;
            let key = xdr::PublicKey::PublicKeyTypeEd25519(xdr::Uint256([number; 32]));
            let account_id = xdr::AccountId(key);
            let who =
                Address::try_from_val(&env, &xdr::ScAddress::Account(account_id.clone())).unwrap();
            let account = xdr::AccountEntry {
                account_id: account_id.clone(),
                balance: 0,
                flags: 0,
                home_domain: Default::default(),
                inflation_dest: None,
                num_sub_entries: 2,
                seq_num: xdr::SequenceNumber(0),
                thresholds: xdr::Thresholds([1; 4]),
                signers: Default::default(),
                ext: xdr::AccountEntryExt::V0,
            };
            let key = xdr::LedgerKey::Account(xdr::LedgerKeyAccount { account_id });
            entry(&env, key, xdr::LedgerEntryData::Account(account));
            quote.line(&who, 0, i64::MAX);
            who
        };
        let buyers = [person(), person(), person()];
        let (borrower, neighbour) = (person(), person());
        let (operator, stranger) = (person(), person());
        for who in [&borrower, &neighbour].into_iter().chain(&buyers) {
            base.line(who, 0, i64::MAX);
        }
        for who in [&pool_id, &keeper_id, &seller, &stand_in.address]
            .into_iter()
            .chain(&desk_id)
        {
            base.approve(who);
        }
        quote.admin.mint(&stand_in.address, &(2_000 * SCALE));
        Market {
            stage,
            desk: stand_in,
            pool,
            floor: ExitFloorClient::new(&env, &floor_id),
            keeper: KeeperClient::new(&env, &keeper_id),
            seller,
            borrower,
            neighbour,
            operator,
            buyers,
            stranger,
            base,
            quote,
            other,
            env,
        }
    }

    fn lend(&self) {
        self.deposit(&self.quote, 5_000);
        self.borrow(&self.borrower, COLLATERAL, DEBT);
    }

    /// Somebody puts this much into the pool and borrows nothing.
    fn deposit(&self, asset: &Asset, units: i128) {
        let lender = Address::generate(&self.env);
        asset.approve(&lender);
        asset.admin.mint(&lender, &(units * SCALE));
        self.submit(&lender, &[(0, &asset.id, units)]);
    }

    fn borrow(&self, who: &Address, collateral: i128, debt: i128) {
        self.base.admin.mint(who, &(collateral * SCALE));
        self.submit(
            who,
            &[
                (blend::SUPPLY_COLLATERAL, &self.base.id, collateral),
                (blend::BORROW, &self.quote.id, debt),
            ],
        );
    }

    fn submit(&self, who: &Address, steps: &[(u32, &Address, i128)]) -> Positions {
        self.pool.submit(who, who, who, &self.requests(steps))
    }

    fn requests(&self, steps: &[(u32, &Address, i128)]) -> Vec<Request> {
        let mut requests = vec![&self.env];
        for (request_type, address, amount) in steps {
            requests.push_back(Request {
                request_type: *request_type,
                address: (*address).clone(),
                amount: *amount * SCALE,
            });
        }
        requests
    }

    /// tBILL falls to 0.97. The loans are under Blend's safety limit.
    fn crash(&self) {
        self.stage.set_price(&self.base.id, &FLOOR, &0);
    }

    /// Anyone starts Blend's auction of a share of the loan.
    fn auction(&self, borrower: &Address, share: u32) {
        self.pool.new_auction(
            &0,
            borrower,
            &vec![&self.env, self.quote.id.clone()],
            &vec![&self.env, self.base.id.clone()],
            &share,
        );
    }

    fn open(&self) -> u64 {
        self.open_at(FLOOR)
    }

    fn open_at(&self, floor_atoms: i128) -> u64 {
        let [a, b, c] = self.buyers.clone();
        let terms = Terms {
            buyers: Buyers { a, b, c },
            requested: 1_000,
            floor_atoms,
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

    fn fund(&self, nonce: u64) {
        self.fund_with(nonce, BOOK);
    }

    fn fund_with(&self, nonce: u64, book: [(u32, i128); 3]) {
        for (slot, (cap, px)) in book.into_iter().enumerate() {
            let buyer = &self.buyers[slot];
            self.quote.admin.mint(buyer, &(i128::from(cap) * px));
            self.floor
                .fund(&self.key(nonce), &(slot as u32), &cap, &px, &DEADLINE);
        }
    }

    /// The operator locks 800 units while everything is still in order.
    fn armed(&self) -> u64 {
        let nonce = self.open();
        self.fund(nonce);
        self.keeper.arm(&nonce, &800);
        nonce
    }

    /// The loan goes bad, and Blend offers all of the collateral.
    fn go_bad(&self) {
        self.crash();
        self.auction(&self.borrower, SHARE);
        self.wait(FULL);
    }

    /// Ledgers close every five seconds. Blend's lot grows by 0.5% per ledger.
    fn wait(&self, ledgers: u32) {
        self.env.ledger().with_mut(|l| {
            l.sequence_number += ledgers;
            l.timestamp += u64::from(ledgers) * 5;
        });
    }

    fn revoke(&self, slot: usize) {
        self.base.freeze(&self.buyers[slot]);
    }

    fn liquidate(&self, nonce: u64) -> Outcome {
        self.try_liquidate(nonce, 800).unwrap()
    }

    fn try_liquidate(&self, nonce: u64, qty: u32) -> Result<Outcome, Option<Error>> {
        self.attempt(nonce, qty, 0, true)
    }

    fn attempt(
        &self,
        nonce: u64,
        qty: u32,
        min_gain: i128,
        desk: bool,
    ) -> Result<Outcome, Option<Error>> {
        let (caller, borrower) = (&self.stranger, &self.borrower);
        self.keeper
            .try_liquidate(caller, &nonce, borrower, &100, &qty, &min_gain, &desk)
            .map(Result::unwrap)
            .map_err(Result::ok)
    }

    fn claims(&self, nonce: u64) -> [Option<i128>; 3] {
        [0, 1, 2].map(|slot| {
            let claimed = self.floor.try_claim(&self.key(nonce), &slot);
            claimed.ok().map(|refund| refund.unwrap() / SCALE)
        })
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

fn reserve(c_factor: u32, cap: i128) -> ReserveConfig {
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
        supply_cap: cap * SCALE,
        util: 8_000_000,
    }
}

#[test]
fn anyone_without_cash_or_approval_clears_the_loan_after_a_buyer_is_lost() {
    let m = Market::new();
    let nonce = m.armed();
    m.revoke(0);
    m.go_bad();

    let done = m.liquidate(nonce);
    assert_eq!(done.received, 776 * SCALE);
    assert_eq!(done.received, done.repaid + done.gain);
    assert!(!done.desk && done.standby == 0);
    // The debt grew by a few cents of interest since the loan was made.
    assert!(done.repaid > 760 * SCALE && done.repaid < 761 * SCALE);
    assert!(done.surplus > 22 * SCALE && done.surplus < 23 * SCALE);

    assert_eq!(m.quote.units(&m.stranger), done.gain);
    let held = [0, 1, 2].map(|i: usize| m.base.units(&m.buyers[i]) / SCALE);
    assert_eq!(held, [0, 400, 400]);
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
    assert_eq!(m.claims(nonce), [Some(594), None, Some(192)]);
    m.assert_nothing_left_behind();
}

#[test]
fn with_every_buyer_present_the_caller_earns_more() {
    let m = Market::new();
    let nonce = m.armed();
    m.go_bad();
    assert_eq!(m.liquidate(nonce).received, 790 * SCALE);
    m.assert_nothing_left_behind();
}

#[test]
fn without_the_keeper_an_unapproved_liquidator_cannot_take_the_collateral_out() {
    let m = Market::new();
    m.go_bad();
    // This liquidator even brings the cash.
    let who = &m.stranger;
    m.quote.admin.mint(who, &(2_000 * SCALE));
    let mut steps = m.requests(&[(blend::REPAY, &m.quote.id, 1_000)]);
    steps.push_front(Request {
        request_type: blend::FILL_USER_LIQUIDATION,
        address: m.borrower.clone(),
        amount: 100,
    });
    let mut take = steps.clone();
    take.append(&m.requests(&[(blend::WITHDRAW_COLLATERAL, &m.base.id, COLLATERAL)]));
    assert!(m.pool.try_submit(who, who, who, &take).is_err());
    // It can repay the loan, but then its money is stuck in collateral it may not hold.
    let stuck = m.pool.submit(who, who, who, &steps);
    assert!(!stuck.collateral.is_empty());
}

#[test]
fn locking_the_size_first_is_what_protects_the_liquidation() {
    let m = Market::new();
    let nonce = m.open();
    m.fund(nonce);
    m.revoke(0);
    // Too late to lock a size: ExitFloor wants all three buyers approved at that moment.
    assert!(m.keeper.try_arm(&nonce, &800).is_err());
    m.go_bad();
    assert_eq!(m.try_liquidate(nonce, 800), Err(Some(Error::NotArmed)));
}

#[test]
fn an_early_fill_that_cannot_cover_the_debt_changes_nothing() {
    let m = Market::new();
    let nonce = m.armed();
    m.crash();
    m.auction(&m.borrower, SHARE);
    // After 100 ledgers the auction hands over half the collateral for all of the debt.
    m.wait(100);
    assert!(m.try_liquidate(nonce, 800).is_err());
    assert!(m.try_liquidate(nonce, 411).is_err());
    assert_eq!(m.floor.order(&m.key(nonce)).unwrap().phase, Phase::Sealed);
    m.wait(FULL - 100);
    m.liquidate(nonce);
}

#[test]
fn the_proceeds_must_repay_the_whole_debt() {
    let m = Market::new();
    let nonce = m.armed();
    m.revoke(0);
    m.go_bad();
    // Without A, 700 units bring 392 + 288 = 680 tUSD. The debt is 760.
    assert!(m.try_liquidate(nonce, 700).is_err());
    m.assert_nothing_left_behind();
    m.liquidate(nonce);
}

#[test]
fn the_callers_minimum_gain_is_exact() {
    let bad = || {
        let m = Market::new();
        let nonce = m.armed();
        m.go_bad();
        (m, nonce)
    };
    let (m, nonce) = bad();
    let gain = m.liquidate(nonce).gain;
    let (m, nonce) = bad();
    let refused = m.attempt(nonce, 800, gain + 1, true);
    assert_eq!(refused, Err(Some(Error::LowGain)));
    assert_eq!(m.attempt(nonce, 800, gain, true).unwrap().gain, gain);
}

#[test]
fn losing_two_buyers_stops_the_sale_and_returns_every_deposit() {
    let m = Market::new();
    let nonce = m.armed();
    m.revoke(0);
    m.revoke(1);
    m.go_bad();
    assert!(m.try_liquidate(nonce, 800).is_err());
    m.wait(5 * 17_280);
    m.floor.expire(&m.key(nonce));
    assert_eq!(m.claims(nonce), [Some(594), Some(392), Some(576)]);
}

#[test]
fn a_loan_with_other_collateral_is_refused_rather_than_left_half_open() {
    let m = Market::new();
    let nonce = m.armed();
    // The borrower also pledges a second asset, so this auction hands over both.
    let other = &m.other;
    other.line(&m.borrower, 0, i64::MAX);
    other.admin.mint(&m.borrower, &(50 * SCALE));
    let more = [
        (blend::SUPPLY_COLLATERAL, &other.id, 50),
        (blend::BORROW, &m.quote.id, 44),
    ];
    m.submit(&m.borrower, &more);
    m.crash();
    let lot = vec![&m.env, m.base.id.clone(), other.id.clone()];
    let bid = vec![&m.env, m.quote.id.clone()];
    m.pool.new_auction(&0, &m.borrower, &bid, &lot, &60);
    m.wait(FULL);
    // The cash covers the debt, but the keeper would be left with the second asset.
    assert_eq!(m.try_liquidate(nonce, 615), Err(Some(Error::PositionLeft)));
    m.assert_nothing_left_behind();
}

#[test]
fn only_the_right_party_can_drive_each_call() {
    let m = Market::new();
    let nonce = m.armed();
    let not_locked = m.open();
    m.go_bad();
    let seller = FlashSellerClient::new(&m.env, &m.seller);
    let job = Job {
        nonce,
        qty: 1,
        desk: false,
    };
    m.env.set_auths(&[]);
    assert!(m.try_liquidate(nonce, 800).is_err());
    assert!(m.keeper.try_arm(&nonce, &1).is_err());
    assert!(m.keeper.try_cancel(&not_locked).is_err());
    assert!(seller.try_assign(&job).is_err());
    assert!(seller.try_seal(&nonce, &1).is_err());
    assert!(seller.try_cancel(&nonce).is_err());
    assert!(seller
        .try_exec_op(&m.keeper.address, &m.base.id, &SCALE, &0)
        .is_err());
}

#[test]
fn a_loan_that_the_keeper_did_not_take_is_refused() {
    let m = Market::new();
    let nonce = m.armed();
    let seller = FlashSellerClient::new(&m.env, &m.seller);
    let (keeper, base) = (&m.keeper.address, &m.base.id);
    type E = exitfloor_flash_seller::Error;
    let by = |caller: &Address, asset: &Address, fee: i128| {
        seller.try_exec_op(caller, asset, &SCALE, &fee)
    };
    assert_eq!(seller.try_sale(), Err(Ok(E::NoJob)));
    assert_eq!(by(&m.operator, base, 0), Err(Ok(E::WrongLoan)));
    assert_eq!(by(keeper, &m.quote.id, 0), Err(Ok(E::WrongLoan)));
    assert_eq!(by(keeper, base, 1), Err(Ok(E::WrongLoan)));
    assert_eq!(by(keeper, base, 0), Err(Ok(E::NoJob)));
    let qty = 2;
    let desk = false;
    seller.assign(&Job { nonce, qty, desk });
    assert_eq!(by(keeper, base, 0), Err(Ok(E::WrongSize)));
}
