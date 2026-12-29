# Evidence ledger

Only results that were actually run are listed as done. Updated 29 December 2026.

## The second order was used while BENJI was closed, 28 December

| Check | Result | Kind |
| --- | --- | --- |
| **Strangers cleared the loan while the fund was closed** | 16 h 50 min after the lock, the direct way [failed](https://stellar.expert/explorer/testnet/tx/0525e7112e810bc8045d3a4f726074a04428117855b1e3f74ebe01eae188b597) in ledger 6494645 and Outro [repaid](https://stellar.expert/explorer/testnet/tx/9fa915af33eb926755c7270de2a8cbb7e397c65afd04945d78717cf017f7e35c) 490.0176374 tUSD in ledger 6494651, at 22:28:36 UTC. 517 tBILL were sold for 504.32 tUSD, with buyer A and the desk lost. [Record](evidence/outro-liquidation-2-testnet.md) | Testnet transactions, sent by [this GitHub Actions run](https://github.com/Axlnd3r/ExitFloor/actions/runs/52241468214). All 4 that the record links to were read back from Horizon: 3 successful, 1 failed as intended |
| Was the fund closed? | Yes, by [our own measurement](evidence/benji-redemptions-20261223.md). It was Monday 5:28 PM in New York, and BENJI had closed at 5 PM. A request made then waits 14 h 2 min | Rule from mainnet redemptions, applied to the time of the ledger. No real redemption was sent |
| How was the time chosen? | On purpose. The price was set in advance to fall at 22:05 UTC. The run was started by hand at 06:41 UTC, and a timer of GitHub held it back until 22:11 | |
| Is the pool still covered? | `check-order.mjs`: the pool holds 281 tBILL, and the 283 that are left of the order can be sold for 271.68 tUSD | Read from testnet in the same run, and again on 29 December at 00:52 UTC |

## A second order, 28 December

The liquidation of the first order came after BENJI had opened again. This order was locked to repeat it while the fund is closed.

| Check | Result | Kind |
| --- | --- | --- |
| **A second order locked on the public testnet** | 800 tBILL locked in [ledger 6482535](https://stellar.expert/explorer/testnet/tx/55a6f49a65d5e88ff2903f426c38e6d47fc4e4fa43f037397ba9603c57952c81), open until 2 January, 04:38 UTC. Blend [refused 801](https://stellar.expert/explorer/testnet/tx/500ab369c35ce0bf1e0301387f0b4eb6136767e9897f590aded3c2ed8d15fa69). The price falls on 28 December at 22:05 UTC. [Record](evidence/outro-order-2-testnet.md) | Testnet transactions, sent by [this GitHub Actions run](https://github.com/Axlnd3r/ExitFloor/actions/runs/52232964214). All 13 that the record links to were read back from Horizon: 12 successful, 1 failed as intended |
| Is that pool covered? | `check-order.mjs`: 800 tBILL can be sold for 776.00 tUSD with buyer A and the desk lost. The Wasm on the ledger equals this repository | Read from testnet |
| The liquidation with that order | Done, see above | |
| The recorder takes the name of an order | 3 end-to-end tests passed. The four contracts were built with the same hashes as before | `scripts/e2e.sh`, WSL2 Ubuntu, local ledger |

**Correction.** The records said that a step with several transactions links to the last one. In some setup steps the link leads to an earlier one, while the ledger is that of the last. The sentence is fixed in all records. The recorded data is unchanged.

## The order of 24 December was used, 28 December

| Check | Result | Kind |
| --- | --- | --- |
| **Strangers cleared the loan with the order that had waited for them** | 91 h 45 min after the lock, the direct way [failed](https://stellar.expert/explorer/testnet/tx/c6a96f170ecbd3f905d81cf5b86bb85de57becd05c4d61683c8ccda7d0ddd150) in ledger 6482377 and Outro [repaid](https://stellar.expert/explorer/testnet/tx/dbebaa2b89ed91e54b6371930acf263ca3ccea5bac51cee337199b8979a8474c) 490.0962136 tUSD in ledger 6482383. 517 tBILL were sold for 504.32 tUSD, with buyer A and the desk lost. [Record](evidence/outro-liquidation-testnet.md) | Testnet transactions, sent by [this GitHub Actions run](https://github.com/Axlnd3r/ExitFloor/actions/runs/52229288110). Both were also read back from Horizon: one failed, one successful |
| Is the pool still covered? | `check-order.mjs`: the pool holds 281 tBILL, and the 283 that are left of the order can be sold for 271.68 tUSD | Read from testnet in the same run |
| Was the fund closed? | **Not any more.** The run was planned for 04:17 UTC. GitHub's schedule did not start it, and it was started by hand at 05:09 UTC. That is after midnight in New York, when BENJI takes requests again by [our own measurement](evidence/benji-redemptions-20261223.md). Only the run of 23 December showed a closed fund, until the second order was used (above) | Until today the README said that BENJI opens at 7:31 AM. That is when requests from the night before are paid. It was our mistake |

## Verification on 28 December

Commit `c236efe` was cloned into an empty folder and checked as a stranger would do it.

| Check | Result | Kind |
| --- | --- | --- |
| Contract gates | Model check, formatting, Clippy and 87 contract tests passed. The four contracts that the site ships were rebuilt with the same bytes | WSL2 Ubuntu, Rust 1.95.0, Stellar CLI 30.0.1 |
| `scripts/e2e.sh` | 3 end-to-end tests passed | Same machine, Node.js 24.23.0, local ledger |
| `npm ci`, `npm test`, `npm run build` | 18 tests passed | Windows 11, Node.js 24.19.0 |
| **Watch the run** in Chrome, 1568 px wide | Played to the end, no console errors | Local build |
| All 28 transactions that the README and the two testnet records of 24 December link to | 26 successful. The other 2 failed, as described: the direct liquidation, and the offer of 801 tBILL | Read from Horizon |
| Is the pool of the waiting order covered? | At 00:47 UTC: 800 tBILL can be sold for 776.00 tUSD, with buyer A and the desk lost | `check-order.mjs`, read from testnet |
| BENJI redemptions of the last nine days, counted again | 20 of 20 follow the measured opening hours. The 12 that lie before the published count are identical to it | `tools/redemption_wait.mjs 9`, mainnet read through Horizon |

## Version 2 of the contracts, 24 December

An order is now locked before anything goes wrong, lasts up to five days, can be used by anyone and in parts, and cannot be withdrawn.

| Check | Result | Kind |
| --- | --- | --- |
| **An order locked on the public testnet**, for a loan that goes bad four days later | 800 tBILL locked in [ledger 6416325](https://stellar.expert/explorer/testnet/tx/0374c3d6c6c2e1c1a6f7e7de9b5ff76737bde1dd3bc91f39a1acc83411f979e7), before the pool held any. The pool's cap was set to 800, and Blend [refused 801](https://stellar.expert/explorer/testnet/tx/d46de95981ca437ea9a1822e34d09f8a7ec95022855d178fc0cb776eb4de82b4) in ledger 6416331. [Record](evidence/outro-order-testnet.md) | Testnet transactions, sent by [this GitHub Actions run](https://github.com/Axlnd3r/ExitFloor/actions/runs/51557556465). Both were also read back from Horizon: one successful, one failed |
| Is that pool covered? | `check-order.mjs`: 800 tBILL can be sold for 776.00 tUSD with buyer A and the desk lost. The Wasm on the ledger equals this repository | Read from testnet in the same run |
| The liquidation with that order | Done on 28 December, see above | Testnet transaction |
| Rehearsal: the same two commands with 0.1, 1, 3.77 and 4.6 days in between | 517 tBILL sold for 504.32 tUSD each time, 490.00 to 490.12 repaid, 283 left for the next loan | Local ledger |
| Contract gates | 87 tests: 52 for the order book, 35 for the liquidation in Blend's published pool Wasm. Model check, formatting, Clippy and build | `scripts/check.sh`, also in [CI](https://github.com/Axlnd3r/ExitFloor/actions/workflows/ci.yml) |
| Every way to split a safe size | 320,224 sales on 1,728 small books, any one buyer missing each time: always filled, never below the floor on average | `cargo test` |
| Faults planted on purpose, one at a time | 354 in the order book, keeper and flash seller. 43 do not compile, and the tests notice 306. The other 5 make no difference that matters: three transfer or approve zero, one sets a counter to zero that already counts as zero, one is caught by the next check | [cargo-mutants](https://mutants.rs) 27.1.0 on a local copy. Its log was not kept in this repository, so this row is our word only. The run showed that a test for the worst case was missing. It is there now |
| Both sides of the run, deleted trustlines, command line tools | 3 end-to-end tests passed | `scripts/e2e.sh`, local ledger |
| Size of the liquidation transaction with buyer A and the desk lost | 13.7 million instructions, 41 entries, 21 of them written, 6.3 KB | Simulation on the local ledger |
| **Run it live** in Chrome, 1280 px wide | Completed, no console errors | Local ledger |
| Wasm | Order book `f39d9bf0…`, keeper `eda29509…`, flash seller `77d7219b…`, stage `0523d603…`. The full hashes are in the record above | Built by CI, which compares the shipped files byte for byte |

**Found on the way.** Version 1 asked the asset contract whether a buyer is approved and stopped when that question failed. It fails for an account that has deleted its trustline, which any buyer can do at any time. So a single buyer could block the sale that was supposed to survive losing one. Tests with real accounts showed it. Version 2 counts such a buyer as lost, and leaves out one whose trustline has no room.

## Verification on 24 December, version 1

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

- Host tests of the order book use contract addresses for participants. Those of the liquidation use accounts with trustlines. Neither replaces adversarial tests on a network.
- The testnet run did not exercise the failed-payout rollback, expiry or cancellation on chain; those are host tests only.
- The Wasm was reproduced byte for byte with the pinned toolchain on GitHub Actions. Other toolchains can give a different hash.
- Archival and restoration of order entries has not been exercised.
- The price feed, the backstop figures and the redemption desk of the demo pool are staged.
- `docs/internal/START-HERE.md` originally quoted `27376 allocation checks` from a checker that was not part of this kit. The checker here is a new implementation and reports `40281`.
