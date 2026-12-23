# Acceptance suite

Every row names the host test that covers it. All tests live in `contracts/exitfloor/src/` and run with `cargo test --workspace --locked`. These are Soroban host-environment tests, not network runs.

## Required scenarios

| Scenario | Test | Status |
| --- | --- | --- |
| 1,000 requested, floor 0.97: `q_max` = 800, worst = 776 tUSD | `test::flow::quote_bounds_the_treasury_at_800` | Pass |
| `seal(801)` rejected with `UnsafeSize`, `seal(800)` accepted, seller keeps tBILL | `test::flow::seal_rejects_801_and_accepts_800` | Pass |
| A revoked after `seal`: mask-7 plan rejected with `RouteChanged`, fresh B+C plan settles 400 + 400 for 776 tUSD | `test::flow::revoked_a_rejects_stale_route_then_b_and_c_settle` | Pass |
| A claims 594 while revoked, C claims 192, B has `NoRefund`, owed returns to 0 | same test | Pass |
| Failed final tUSD payout rolls back both tBILL deliveries and all accounting | `test::lifecycle::failed_final_payout_rolls_back_every_trade_effect` | Pass |
| Exact seller tree: root `settle(key, 6, 7760000000)` with transfers to B and C of 4,000,000,000 atoms each, no maker signature | `test::auth::settle_tree_is_seller_root_with_two_exact_base_debits` | Pass |
| Tree missing either seller debit fails | `test::auth::settle_fails_without_either_seller_debit` | Pass |
| Signed mask and minimum are bound | `test::auth::settle_signature_binds_mask_and_minimum` | Pass |
| Exact maker tree: root `fund(...)` with one quote transfer of the computed deposit | `test::auth::fund_tree_is_buyer_root_with_exact_quote_deposit` | Pass |
| Only the stored buyer funds a slot; only the seller seals or cancels | `test::auth::fund_requires_the_stored_buyer`, `test::auth::buyers_cannot_seal_or_cancel`, `test::auth::seal_signature_binds_quantity` | Pass |
| `min_out_atoms` must lie in `[floor_total, out_atoms]` | `test::flow::signed_minimum_must_sit_between_floor_and_plan`, `test::flow::all_active_route_fills_a_then_b_and_min_out_is_a_bound` | Pass |
| Two missing permissions: `NoCoverage`, no lone-maker fallback | `test::flow::two_missing_permissions_have_no_coverage` | Pass |
| Seller eligibility and inventory are rechecked at settlement | `test::flow::seller_losing_eligibility_or_inventory_blocks_settlement` | Pass |
| Deadline exclusive for trading, inclusive for expiry; claims after expiry | `test::lifecycle::deadline_is_exclusive_for_trading_and_inclusive_for_expiry`, `test::lifecycle::no_funding_or_quote_after_deadline` | Pass |
| Cancel moves no tokens; claims return full deposits | `test::lifecycle::cancel_releases_claims_without_moving_tokens` | Pass |
| Duplicate open, fund, seal, settle, claim, expire; tombstone key not reusable | `test::lifecycle::duplicate_calls_are_rejected` | Pass |
| Two simultaneous orders keep cash isolated; owed equals the sum of remainders | `test::flow::two_simultaneous_orders_keep_cash_isolated` | Pass |
| Expire and claim need no signature | `test::auth::expire_and_claim_need_no_signature` | Pass |
| A failed claim rolls back only itself | `test::lifecycle::failed_claim_rolls_back_only_that_claim` | Pass |
| Open and fund input validation | `test::lifecycle::open_validates_key_bounds_deadline_and_parties`, `test::lifecycle::fund_validates_slot_bounds_deadline_and_eligibility` | Pass |
| Incomplete or ineligible book cannot be quoted or sealed | `test::lifecycle::quote_and_seal_require_a_complete_fully_eligible_book` | Pass |
| Seal checks inventory without reserving it | `test::lifecycle::seal_checks_seller_inventory_without_reserving_it` | Pass |
| No safe size: `q_max` 0, worst absent, seal rejected | `test::lifecycle::no_safe_size_means_nothing_can_be_sealed` | Pass |
| Unsolicited transfer is surplus, never a bid or a refund right | `test::lifecycle::unsolicited_transfer_is_surplus_not_a_bid` | Pass |
| TTL extended to 120,960 ledgers on mutation | `test::lifecycle::ttl_is_extended_on_creation_and_mutation` | Pass |
| Constructor rejects identical tokens | `test::lifecycle::constructor_rejects_identical_tokens` | Pass |
| All seven golden books through math and contract, unchanged | `test::vectors::vectors_match_pure_math`, `test::vectors::vectors_match_contract_settlements` | Pass |

## Property checks

| Property | Where | Status |
| --- | --- | --- |
| Greedy `F(M,q)` equals brute-force optimum on 4,096 small books, all masks, q ≤ 13 | `math::tests::exhaustive_small_books_match_brute_force` | Pass |
| Binary search equals linear scan and passing sizes form a prefix | same test, and `tools/check_vectors.py` (15,309 small books) | Pass |
| Upper bounds do not overflow; overflow is reported, not wrapped | `math::tests::upper_bounds_do_not_overflow`, `math::tests::overflow_is_reported_not_wrapped` | Pass |
| Optimal proceeds in golden books by independent LP-vertex and full enumeration | `tools/check_vectors.py` | Pass |

## Invariants

| ID | Covered by |
| --- | --- |
| I1 deposit = spent + refunded + remaining | flow, lifecycle and vectors tests compare balances, claims and remainders |
| I2 owed = Σ remainders, balance ≥ owed | `two_simultaneous_orders_keep_cash_isolated`, `unsolicited_transfer_is_surplus_not_a_bid`, reserve checks in code |
| I3 fills from active buyers, sum to size, within caps | vectors tests, exhaustive math test |
| I4 base debit = base credits, payout = Σ costs = escrow debit = owed reduction | revoked-A and vectors tests; `spent == out_atoms` guard in `settle` |
| I5 receipt meets floor and signed minimum, one receipt per key | minimum tests, duplicate test |
| I6 slot funds once; claim only positive remainder to original buyer | duplicate and claim tests |
| I7 deadline rules; claims never need the seller | deadline and no-signature tests |
| I8 failed invocation leaves state unchanged | payout and claim rollback tests, partial-auth tests |

## Not covered yet

- State archival and restoration with a fresh RPC simulation (needs a network or a snapshot-based test).
- Randomized property tests on large books (only exhaustive small books and golden books today).
- On-chain rollback, expiry and cancellation. The single testnet run covers the main story with G-account trustlines and a real issuer revocation; see [TESTNET.md](TESTNET.md).
- Client-side decoding of errors: SAC and this contract share the `Error(Contract, #n)` space.

## Liquidations on Blend V2

Tests live in `contracts/keeper/src/test.rs` and run against Blend's published pool Wasm.

| Scenario | Test | Status |
| --- | --- | --- |
| An operator without cash or approval clears the auctioned share of a loan after A is lost | `an_operator_without_cash_or_approval_clears_the_loan_after_losing_a_buyer` | Pass |
| All buyers present: the sale brings 790 tUSD | `with_every_buyer_present_the_operator_earns_more` | Pass |
| Baseline: an unapproved liquidator with cash can repay, but cannot take the collateral | `without_the_keeper_an_unapproved_liquidator_cannot_take_the_collateral_out` | Pass |
| No size can be locked once a buyer has lost approval, and nothing is sold without a locked size | `sealing_first_is_what_protects_the_liquidation` | Pass |
| Too early in the auction: everything is undone and the order stays usable | `an_early_fill_that_cannot_cover_the_debt_changes_nothing` | Pass |
| The buyers' cash must cover the whole debt | `buyers_cash_must_repay_the_whole_debt` | Pass |
| The operator's minimum gain is enforced | `a_gain_below_the_operators_minimum_is_refused` | Pass |
| Two buyers lost: no sale, and every deposit comes back | `losing_two_buyers_stops_the_sale_and_returns_every_deposit` | Pass |
| Only the operator, the keeper and the pool can drive the contracts | `only_the_operator_and_the_pool_can_drive_the_contracts` | Pass |
| A flash loan taken by anyone else, or for another asset, is refused | `a_loan_that_the_keeper_did_not_take_is_refused` | Pass |
