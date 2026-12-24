# Acceptance suite

Every row names the host test that covers it. All tests run with `cargo test --workspace --locked`: 52 for the order book in `contracts/exitfloor/src/`, 35 for the liquidation in `contracts/keeper/src/`. These are Soroban host-environment tests, not network runs.

## Required scenarios

| Scenario | Test | Status |
| --- | --- | --- |
| 1,000 requested, floor 0.97: `q_max` = 800, worst = 776 tUSD | `test::flow::quote_bounds_the_treasury_at_800` | Pass |
| `seal(801)` rejected with `UnsafeSize`, `seal(800)` accepted, seller keeps tBILL | `test::flow::seal_rejects_801_and_accepts_800` | Pass |
| A revoked after `seal`: mask-7 plan rejected with `RouteChanged`, fresh B+C plan settles 400 + 400 for 776 tUSD | `test::flow::revoked_a_rejects_stale_route_then_b_and_c_settle` | Pass |
| A claims 594 while revoked, C claims 192, B has `NoRefund`, owed returns to 0 | same test | Pass |
| Failed final tUSD payout rolls back both tBILL deliveries and all accounting | `test::lifecycle::failed_final_payout_rolls_back_every_trade_effect` | Pass |
| Exact seller tree: root `settle(key, 800, 6, 7760000000)` with transfers to B and C of 4,000,000,000 atoms each, no maker signature | `test::auth::settle_tree_is_seller_root_with_two_exact_base_debits` | Pass |
| Tree missing either seller debit fails | `test::auth::settle_fails_without_either_seller_debit` | Pass |
| Signed mask and minimum are bound | `test::auth::settle_signature_binds_mask_and_minimum` | Pass |
| Exact maker tree: root `fund(...)` with one quote transfer of the computed deposit | `test::auth::fund_tree_is_buyer_root_with_exact_quote_deposit` | Pass |
| Only the stored buyer funds a slot; only the seller seals or cancels | `test::auth::fund_requires_the_stored_buyer`, `test::auth::buyers_cannot_seal_or_cancel`, `test::auth::seal_signature_binds_quantity` | Pass |
| `min_out_atoms` must lie between what the floor still needs and what the plan pays | `test::flow::signed_minimum_must_sit_between_floor_and_plan`, `test::flow::all_active_route_fills_a_then_b_and_min_out_is_a_bound` | Pass |
| Two missing permissions: `NoCoverage` for the whole size, and the last buyer may still buy what it can pay for at the floor | `test::flow::two_missing_permissions_have_no_coverage`, `test::standing::the_last_buyer_may_still_buy_at_the_floor`, `test::standing::a_lone_buyer_below_the_floor_and_an_empty_route_are_refused` | Pass |
| One locked size, sold in several parts, never more than what is left | `test::standing::one_order_serves_several_sales_until_its_size_is_used`, `test::standing::a_sale_beyond_what_is_left_is_refused` | Pass |
| The floor is an average over all sales of the order | `test::standing::the_floor_is_an_average_over_all_sales_of_the_order` | Pass |
| A part-sold order returns the rest after cancellation or expiry | `test::standing::a_part_sold_order_returns_the_rest_after_cancel_or_expiry` | Pass |
| An order of five days still settles one second before its deadline, with A gone | `test::standing::an_order_survives_a_long_weekend` | Pass |
| A buyer who deletes its trustline counts as lost and still gets its cash back | `test::standing::a_buyer_who_deletes_its_trustline_counts_as_lost` | Pass |
| The seller may leave out an approved buyer who cannot receive | `test::standing::the_seller_may_leave_out_an_approved_buyer_who_cannot_receive` | Pass |
| Seller eligibility and inventory are rechecked at settlement | `test::flow::seller_losing_eligibility_or_inventory_blocks_settlement` | Pass |
| Deadline exclusive for trading, inclusive for expiry; claims after expiry | `test::lifecycle::deadline_is_exclusive_for_trading_and_inclusive_for_expiry`, `test::lifecycle::no_funding_or_quote_after_deadline` | Pass |
| Cancel moves no tokens; claims return full deposits | `test::lifecycle::cancel_releases_claims_without_moving_tokens` | Pass |
| Duplicate open, fund, seal, settle, claim, expire; tombstone key not reusable | `test::lifecycle::duplicate_calls_are_rejected` | Pass |
| Two simultaneous orders keep cash isolated; owed equals the sum of remainders | `test::flow::two_simultaneous_orders_keep_cash_isolated` | Pass |
| Expire and claim need no signature | `test::auth::expire_and_claim_need_no_signature` | Pass |
| A failed claim rolls back only itself | `test::lifecycle::failed_claim_rolls_back_only_that_claim` | Pass |
| Open and fund input validation | `test::lifecycle::open_validates_key_bounds_deadline_and_parties`, `test::lifecycle::fund_validates_slot_bounds_deadline_and_eligibility` | Pass |
| Incomplete or ineligible book cannot be quoted or sealed | `test::lifecycle::quote_and_seal_require_a_complete_fully_eligible_book` | Pass |
| A size can be locked before the seller holds the asset, and a sale cannot | `test::lifecycle::a_size_can_be_locked_before_the_seller_holds_the_asset` | Pass |
| No safe size: `q_max` 0, worst absent, seal rejected | `test::lifecycle::no_safe_size_means_nothing_can_be_sealed` | Pass |
| Unsolicited transfer is surplus, never a bid or a refund right, and disturbs no step | `test::lifecycle::unsolicited_transfer_is_surplus_not_a_bid`, `test::lifecycle::unsolicited_cash_disturbs_no_step_of_an_order` | Pass |
| TTL extended to 120,960 ledgers, also on a network that gives new entries less than the longest window | `test::lifecycle::ttl_is_extended_on_creation_and_mutation`, `test::lifecycle::an_order_outlives_its_longest_window_on_any_network` | Pass |
| Constructor accepts only two different tokens with seven decimals | `test::lifecycle::constructor_accepts_only_two_different_seven_decimal_tokens` | Pass |
| All seven golden books through math and contract, unchanged | `test::vectors::vectors_match_pure_math`, `test::vectors::vectors_match_contract_settlements` | Pass |

## Property checks

| Property | Where | Status |
| --- | --- | --- |
| Greedy `F(M,q)` equals brute-force optimum on 4,096 small books, all masks, q ≤ 13 | `math::tests::exhaustive_small_books_match_brute_force` | Pass |
| The worst case is the loss of the best payer, whatever its slot | `math::tests::the_worst_case_is_found_in_every_slot` | Pass |
| Binary search equals linear scan and passing sizes form a prefix | `math::tests::exhaustive_small_books_match_brute_force`, and `tools/check_vectors.py` (15,309 small books) | Pass |
| Whatever single buyer is missing at each sale, a safe size can always be sold and never misses the floor, however it is split: 1,728 books, 320,224 sales | `math::tests::exhaustive_sale_sequences_never_miss_the_floor`, proof in BLUEPRINT §7 | Pass |
| Upper bounds do not overflow; overflow is reported, not wrapped | `math::tests::upper_bounds_do_not_overflow`, `math::tests::overflow_is_reported_not_wrapped` | Pass |
| Optimal proceeds in golden books by independent LP-vertex and full enumeration | `tools/check_vectors.py` | Pass |

## Invariants

| ID | Covered by |
| --- | --- |
| I1 deposit = spent + refunded + remaining | flow, lifecycle and vectors tests compare balances, claims and remainders |
| I2 owed = Σ remainders, balance ≥ owed | `two_simultaneous_orders_keep_cash_isolated`, `unsolicited_transfer_is_surplus_not_a_bid`, reserve checks in code |
| I3 fills from active buyers, sum to the quantity, within caps, all sales within the size | vectors, standing and exhaustive math tests |
| I4 base debit = base credits, payout = Σ costs = escrow debit = owed reduction | revoked-A and vectors tests; `spent == out_atoms` guard in `settle` |
| I5 every sale meets the signed minimum, all sales so far meet the floor | minimum tests, average test, exhaustive sale sequences |
| I6 slot funds once; claim only positive remainder to original buyer | duplicate and claim tests |
| I7 deadline rules; claims never need the seller | deadline and no-signature tests |
| I8 failed invocation leaves state unchanged | payout and claim rollback tests, partial-auth tests |

## Not covered yet

- State archival and restoration with a fresh RPC simulation (needs a network or a snapshot-based test). An order cannot be archived before its deadline, but an unclaimed deposit can be afterwards and then has to be restored first.
- Randomized property tests on large books (only exhaustive small books and golden books today).
- On-chain rollback, expiry and cancellation. The single testnet run covers the main story with G-account trustlines and a real issuer revocation; see [TESTNET.md](TESTNET.md).
- Client-side decoding of errors: SAC and this contract share the `Error(Contract, #n)` space.

## Liquidations on Blend V2

Tests live in `contracts/keeper/src/test.rs` and `contracts/keeper/src/test/`. They run against Blend's published pool Wasm, with real accounts and trustlines. Entries expire after 1,000 ledgers there unless the contracts keep them alive.

| Scenario | Test | Status |
| --- | --- | --- |
| A stranger without cash or approval clears a loan after A is lost | `anyone_without_cash_or_approval_clears_the_loan_after_a_buyer_is_lost` | Pass |
| The order was locked four days earlier | `a_stranger_uses_an_order_that_was_locked_days_before` | Pass |
| All buyers present: the sale brings 790 tUSD | `with_every_buyer_present_the_caller_earns_more` | Pass |
| Baseline: an unapproved liquidator with cash can repay, but cannot take the collateral | `without_the_keeper_an_unapproved_liquidator_cannot_take_the_collateral_out` | Pass |
| No size can be locked once a buyer has lost approval, and nothing is sold without a locked size | `locking_the_size_first_is_what_protects_the_liquidation` | Pass |
| One order clears loans of two borrowers, in three calls, until its size is used up | `one_order_clears_several_loans_until_its_size_is_used` | Pass |
| **K1** no position is left behind, also when the auction holds another asset | `a_loan_with_other_collateral_is_refused_rather_than_left_half_open` | Pass |
| **K2** collateral that a frozen borrower cannot receive is kept for it and handed over later | `a_borrower_who_cannot_receive_its_surplus_blocks_nothing`, `without_a_surplus_nothing_is_kept_for_the_borrower` | Pass |
| **K3** a working desk buys first, pays the buyers for standing by and leaves the order as it was | `a_working_desk_pays_the_buyers_for_standing_by` | Pass |
| **K4** nobody can withdraw a locked order, not even its operator. Before that the operator can | `nobody_can_withdraw_a_locked_order_not_even_its_operator`, `an_order_that_is_not_locked_yet_can_be_cancelled` | Pass |
| **K5** a desk that is frozen, out of cash or too cheap is skipped | `a_desk_that_cannot_buy_does_not_stop_the_liquidation`, `a_desk_that_pays_less_than_the_buyers_does_not_get_the_asset` | Pass |
| **K5** a desk that takes the asset and pays one atom too little gets nothing, and the caller can go without it | `a_desk_that_takes_the_asset_and_pays_too_little_can_be_skipped`, `a_desk_that_pays_exactly_what_the_buyers_would_is_good_enough`, `the_caller_decides_whether_the_desk_is_asked` | Pass |
| **K5** a buyer without room on its trustline is left out, and one who cannot take the standby pay is skipped | `a_buyer_without_room_for_the_asset_is_left_out`, `a_buyer_who_cannot_receive_standby_pay_blocks_nothing` | Pass |
| Two buyers lost: the desk or the last buyer can still save the loan, at the floor or better. Otherwise nothing is sold and every deposit comes back after the deadline | `the_desk_saves_the_loan_when_two_buyers_are_lost`, `one_buyer_is_enough_if_it_can_pay_for_everything`, `the_desk_has_to_meet_the_floor_when_no_buyers_are_left`, `one_buyer_without_room_and_one_without_approval_are_two_lost_buyers`, `losing_two_buyers_stops_the_sale_and_returns_every_deposit` | Pass |
| After the deadline only the desk still buys | `once_the_order_is_over_only_the_deposits_are_left`, `the_desk_still_buys_after_the_order_is_over` | Pass |
| **K6** the caller's minimum gain is exact, and the proceeds must cover the whole debt | `the_callers_minimum_gain_is_exact`, `the_proceeds_must_repay_the_whole_debt` | Pass |
| Too early in the auction: everything is undone and the order stays usable | `an_early_fill_that_cannot_cover_the_debt_changes_nothing` | Pass |
| Every call needs the right party, and a flash loan taken by anyone else is refused | `only_the_right_party_can_drive_each_call`, `a_loan_that_the_keeper_did_not_take_is_refused` | Pass |
| Blend's cap at the proven size: 800 accepted, 801 refused, and the only loan of the pool cleared after A is lost | `a_pool_can_cap_its_collateral_at_the_proven_size` | Pass |
| How Blend behaves: a change of the cap takes a week, the last unit of a pool cannot be borrowed, a pool on ice lends nothing | `blend_delays_a_change_of_the_cap_by_a_week`, `a_flash_loan_takes_all_but_the_last_unit_of_a_pool`, `a_pool_on_ice_has_to_be_reopened_first` | Pass |

## End to end

`scripts/e2e.sh` runs the site's own code and the command line tools against the compiled contracts on `tools/localnet`.

| Scenario | Test in `web/e2e/liquidation.mjs` |
| --- | --- |
| One side locks an order and leaves. Three days later the other side clears the loan with nothing but public facts. After the deadline a stranger sends every deposit back, and Outro ends at zero | `strangers clear a loan with an order that was locked days before it went bad` |
| A buyer and the borrower delete their trustlines | `a buyer and a borrower who delete their trustlines block nothing` |
| `record.mjs` and `check-order.mjs`, the way `record.yml` runs them | `the recorder and the check work from the command line` |
