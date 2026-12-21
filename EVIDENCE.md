# Evidence ledger

Only results that were actually run are listed as done. Updated 21 December 2026.

## Verification on 21 December

- `bash scripts/check.sh` passed with 39 contract tests, seven golden books, 40,281 allocation checks, 15,309 small books and the unchanged 27,668-byte Wasm below.
- Horizon returned success for all 30 recorded transactions. A browser read at testnet ledger 6359567 showed the 800-unit seal, A/B/C allocations of 0/400/400 and 776 tUSD paid. With the live order endpoint deliberately unavailable locally, the browser confirmed four linked hashes on Horizon.
- In `web/`, 14 Node tests and the browser build passed. `npm run verify:testnet` checked the receipt, remaining deposits and reserve coverage, then simulated an unsigned `open`. No new order was submitted.
- Wallet tests used an ephemeral in-memory signer. No wallet extension was available for the end-to-end test. The original deployment and on-chain transactions are from the 15 December CLI run. See [UI checks](web/CHECKS.md).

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
- Byte-for-byte Wasm reproducibility on another machine has not been checked.
- Archival and restoration of order entries has not been exercised.
- `START-HERE.md` originally quoted `27376 allocation checks` from a checker that was not part of this kit. The checker here is a new implementation and reports `40281`.
