# Evidence ledger

Only results that were actually run are listed as done. Updated 24 December 2026.

## Verification on 24 December

The site and the README were reduced to one feature, the liquidation. The simulator, exit check, plain sale and order desk were removed from the site. Their results below remain as history.

| Check | Result | Kind |
| --- | --- | --- |
| **Liquidation on the public testnet**, losing buyer A | One transaction in ledger 6410869: 776 tUSD from two buyers, 752.40 repaid to Blend's pool, 23.59 for a liquidator that started with nothing. [Record](evidence/liquidation-testnet.md) | Testnet transactions. [This one](https://stellar.expert/explorer/testnet/tx/f4f19cfc5b01e86947027a104753572f3244a3fb10f30086bacc1c4e95373114) and the next were also read back from Horizon and Stellar Expert |
| **The same loan, liquidated directly** by a lender with cash but no approval | [Failed](https://stellar.expert/explorer/testnet/tx/2855efb701d2e9a4f85c693f3e64e9958ecf0b13aca420e2dc62f8cc8dcc5540) in ledger 6410868, five seconds earlier, with all of the collateral on offer. The same call with an approved receiver passes in simulation | Testnet transaction. On the local ledger the reason is visible: error 11 of the asset contract, receiver not authorized |
| First attempt on testnet | [Stopped](https://github.com/Axlnd3r/ExitFloor/actions/runs/51484908543) when three buyers deposited at the same time. Each deposit makes the order bigger, and a transaction may only write as much as its simulation did. Buyers now deposit one after the other, and the local ledger enforces the limit | GitHub Actions run, reproduced on the local ledger |
| Both ways on a local ledger, losing buyer A and losing buyer B | Passed | `scripts/e2e.sh` |
| **Run it live** in Chrome, 1280 px and 390 px wide | The first run hung for a reason we did not find, probably a request without a time limit. The next 18 completed. Requests now have a limit and are repeated, and 6 more runs completed | Local ledger, not the public network |
| **Watch the run** in Chrome, 1280, 1440, 900 and 390 px wide | 54 seconds, no console errors, no overflow | Local build |
| Share of hours in which a BENJI request would have had to wait | 52% between 25 August and 23 December | `npm test`, computed from the measured opening hours |

**Correction.** Until 23 December this file said that a direct liquidation was refused because of the missing approval. That check ran in the first ledger of the auction, when Blend offers no collateral yet, so it would have failed with an approval too. The check of 24 December runs at the end of the auction and replaces it.

## Verification on 23 December

| Check | Result | Kind |
| --- | --- | --- |
| BENJI redemptions | 102 of 359 requests in 120 days had to wait, median 13.9 h, longest 92.2 h. [Record](evidence/benji-redemptions-20261223.md) | Mainnet read through Horizon |
| Opening hours in `web/src/hours.mjs` | Explain 348 of the 359 cases to within ten minutes | `npm test`, replay of the recorded cases |
| Fund rules behind it | Redemptions in business hours only, transfers between approved wallets at any hour, ACH money two to three business days later | [BENJI prospectus of 1 August 2026](https://www.franklintempleton.com/forms-literature/download-preview/9001-P) |
| Market quotes | No path and no offer for BENJI, 1,150.43 USDC for 1,000 USDY | Mainnet read through Horizon |
| **Check my exits** in Chrome, 1280 px and 390 px wide | Three exits shown for BENJI and USDY, also for a simulated Friday evening. No console errors | Recorded Horizon answers, not a live read |
| Blend liquidation, losing buyer A | A liquidator without cash or approval got 776 tUSD from the buyers, repaid the debt and kept the rest. 22.68 tBILL went back to the borrower. Keeper, flash seller and Outro ended at zero | `scripts/e2e.sh`, local ledger, Blend's published pool Wasm |
| Blend liquidation, losing buyer B | 786 tUSD from the buyers | Same |
| Direct liquidation by a lender with cash but no approval | Refused, but this check was flawed. See the correction above | Same |
| Refusals of the keeper | Too early in the auction, debt not covered, gain below the minimum, two buyers lost, wrong caller: nothing moves | 10 host tests with Blend's pool Wasm |
| Size of the liquidation transaction | 11.7 million instructions, 21 entries and 6 KB written | Simulation on the local ledger |
| Blend's pool Wasm is the one on mainnet | Hash `a41fc53d…4ec1350e` for [the Fixed V2 pool](https://stellar.expert/explorer/public/contract/CAJJZSGMMM3PD7N33TAPHGBUGTB43OC73HVIK2L2G6BNGGGYOSSYBXBD) | Read on Stellar Expert |
| **Start liquidation** in Chrome, 1280 px, and layout at 390 px | Completed, no console errors | Local ledger |
| Live sale on the public site, losing buyer A | Completed in 69 seconds: 800 tBILL for 776 tUSD. The plain batch failed on the ledger. [Record](evidence/testnet-live-sale-20261223.md) | Testnet transactions, two of them read back from Horizon |
| **Verify demo order** and **Read from mainnet** on the public site | Receipt matched the 15 December run. BENJI showed 1,414 of 2,611 trustlines | Testnet and mainnet reads |
| Live sale, losing buyer A | 800 tBILL for 776 tUSD. 801 refused with `UnsafeSize`, the old route refused with `RouteChanged`, the plain batch recorded as failed with `not_authorized`, refunds 594 and 192, escrow at zero | `scripts/e2e.sh`, local ledger |
| Live sale, losing buyer B | 800 tBILL for 786 tUSD, refunds 392 and 384, escrow at zero | `scripts/e2e.sh`, local ledger |
| Live sale with lagging and busy RPC answers | Same result as above | `scripts/e2e.sh`, local ledger |
| Live sale button in Chrome, 1280 px and 390 px wide | Completed, no console errors | Local ledger |
| Deploying the published Wasm hash for a new pair | Accepted, no restoration needed, resource fee 2.27 XLM | Testnet RPC simulation at ledger 6393261. Nothing was sent |
| Web unit tests | 17 passed | `npm test` |
| BENJI approvals | 5 withdrawals in 120 days. [Record](evidence/benji-permissions-20261223.md) | Mainnet read through Horizon |
| Contract gates on a second machine | `scripts/check.sh` passed: 39 contract tests, model check, formatting, Clippy, same exported interface | Linux x86_64, Rust 1.95.0, Stellar CLI 30.0.1 |
| Wasm rebuilt from source by GitHub Actions | 27,668 bytes, hash `3f754d4bcbfad697c4b39ab7aa12aad4cb07210a62de60500b2087e9210e30d2`, **identical to the contract on testnet** | [CI run of 23 December](https://github.com/Axlnd3r/ExitFloor/actions/runs/51235101881), Rust 1.95.0 and Stellar CLI 30.0.1 |
| Live sale with exactly that Wasm | 5 end-to-end tests passed | Same CI run, local ledger |
| Wasm rebuilt without the prebuilt `wasm32v1-none` standard library | Same size, different hash (`080088e6…`). Use the pinned toolchain to reproduce the published hash | Local build |

The local-ledger rows come from a test tool, not from a network. The public testnet run is the first row.

## Verification on 21 December

- `bash scripts/check.sh` passed with 39 contract tests, seven golden books, 40,281 allocation checks, 15,309 small books and the unchanged 27,668-byte Wasm below.
- Horizon returned success for all 30 recorded transactions. A browser read at testnet ledger 6359567 showed the 800-unit seal, A/B/C allocations of 0/400/400 and 776 tUSD paid. With the live order endpoint deliberately unavailable locally, the browser confirmed four linked hashes on Horizon.
- In `web/`, 14 Node tests and the browser build passed. `npm run verify:testnet` checked the receipt, remaining deposits and reserve coverage, then simulated an unsigned `open`. No new order was submitted.
- Wallet tests used an ephemeral in-memory signer. No wallet extension was available for the end-to-end test. The original deployment and on-chain transactions are from the 15 December CLI run. See [UI checks](docs/internal/UI-CHECKS.md).

## Earlier checks

The 16 December offline simulator passed four Node tests, including the 800/801 boundary and reconciliation across all 1,000 sizes and four routes. The interactive preview matched all four 800-unit payouts.

| Claim | Evidence | Kind | Status |
| --- | --- | --- | --- |
| Golden books are arithmetically consistent | `python3 tools/check_vectors.py` → `PASS  7 books / 40281 allocation checks` and `PASS  15309 small books: binary search equals linear scan` | Offline model | Done |
| Checker rejects corrupted vectors | Five mutations of `treasury_example` (q_max 801, no_a off by one atom, swapped fills, refund C 193, boundary 801 passing) all failed the checker | Offline model | Done, one-off run, script not committed |
| Contract compiles cleanly | `cargo clippy --workspace --all-targets --locked -- -D warnings` | Local build | Done |
| Contract behaviour | `cargo test --workspace --locked` → 39 passed, 0 failed | Soroban host tests | Done |
| Wasm builds | `stellar contract build --locked` → 27,668 bytes, hash `3f754d4bcbfad697c4b39ab7aa12aad4cb07210a62de60500b2087e9210e30d2`, 13 exported functions | Local build | Done |
| Interface matches the blueprint ABI | `stellar contract info interface` → `spec/interface.rs.txt` | Local build | Done |
| README story end to end | `scripts/demo.sh`: q_max 800, `seal(801)` UnsafeSize, stale mask 7 RouteChanged, B+C settle 776 tUSD, A claims 594, C claims 192, owed 0 | Soroban host test | Done |
| Testnet deployment and full story with real issuer revocation | `scripts/testnet-demo.sh` run `20261215075822`: contract `CCGG5AOZOTPHTLOCAJ4YJYXQNGF7KYLQHH5RA6IN3Y7VSQVWXEKAQZVA`, 30 transactions, final balances seller 200 tBILL + 776 tUSD, B 400 tBILL, C 400 tBILL + 192 tUSD, A 594 tUSD, escrow 0. [Run record](evidence/testnet-20261215075822.md) | Transactions in testnet ledgers | Done |
| Every recorded hash is in a ledger and successful | `python3 tools/verify_testnet_evidence.py evidence/testnet-20261215075822.md` → `PASS  30/30` from Horizon | Independent network read | Done |
| `seal(801)`, stale mask-7 `settle`, B's empty `claim` rejected | `Error(Contract, #16)`, `#18`, `#20` | RPC simulation only, not in a ledger | Done |
| Independent review or audit | — | — | None. Do not describe the contract as audited |

## Environment of the runs above

- WSL2 Ubuntu on Windows 11, x86_64.
- Rust 1.95.0 (`rust-toolchain.toml`), target `wasm32v1-none`.
- soroban-sdk 30.0.0, soroban-env-host 30.0.1 (from `Cargo.lock`).
- Stellar CLI 30.0.1 (`f2a7b74`), release tarball checked against the SHA-256 digest published on its GitHub release.
- Python 3.12 inside WSL.

## Known limits of this evidence

- Host tests use contract addresses for participants. G-account trustlines and issuer flags are covered by one testnet run, not by repeated or adversarial network tests.
- The testnet run did not exercise the failed-payout rollback, expiry or cancellation on chain; those are host tests only.
- The Wasm was reproduced byte for byte with the pinned toolchain on GitHub Actions. Other toolchains can give a different hash.
- Archival and restoration of order entries has not been exercised.
- The Blend liquidation has not run on a public network yet. The demo pool's price feed and backstop figures are staged.
- `docs/internal/START-HERE.md` originally quoted `27376 allocation checks` from a checker that was not part of this kit. The checker here is a new implementation and reports `40281`.
