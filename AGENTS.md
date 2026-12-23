# AGENTS.md · ExitFloor

Instructions for coding agents (Codex, Claude Code, AGY or similar). `CLAUDE.md` points here.

## Ground rules

- Normative spec: [BLUEPRINT.md](BLUEPRINT.md). Acceptance: [docs/ACCEPTANCE.md](docs/ACCEPTANCE.md). Evidence: [EVIDENCE.md](EVIDENCE.md).
- Reply to the project owner in Indonesian. Keep code identifiers, comments and public repository docs in English.
- Preserve the owner's changes. Read a file before editing it.
- Do not deploy, publish, push, use mainnet, collect or print private keys, or add a UI, agent service or unrelated dependency unless the owner asks for that milestone.
- Never claim an audit, a passing check that was not run, or a transaction that was only simulated. A missing tool blocks its check; it is not a pass.
- Golden data in `spec/vectors.json` is never edited to fit the implementation.

## Layout

| Path | Purpose |
| --- | --- |
| `contracts/exitfloor/src/lib.rs` | Contract entry points and shared guards |
| `contracts/exitfloor/src/math.rs` | Pure pricing engine, no host calls |
| `contracts/exitfloor/src/types.rs` · `error.rs` · `events.rs` · `storage.rs` | Wire types, stable errors, typed events, storage and TTL |
| `contracts/exitfloor/src/test/` | Host tests: `flow`, `auth`, `lifecycle`, `vectors` |
| `contracts/keeper/` · `contracts/flash-seller/` | Liquidation of gated collateral on Blend V2. The keeper takes the flash loan, the flash seller is the seller in ExitFloor |
| `contracts/links/` | Interfaces of ExitFloor and Blend V2 that the two contracts call |
| `contracts/stage/` | Test only: price feed and backstop figures for a private Blend pool |
| `contracts/keeper/testdata/` | Blend's published pool Wasm and its licence |
| `spec/vectors.json` | Golden books (integers, large values as strings) |
| `spec/interface.rs.txt` | Interface exported from the compiled Wasm |
| `tools/check_vectors.py` | Independent offline model check, stdlib only |
| `scripts/check.sh` · `scripts/demo.sh` | All gates · one-command local demo |
| `scripts/testnet-demo.sh` · `tools/verify_testnet_evidence.py` | Testnet run with evidence · Horizon check of recorded hashes |
| `evidence/` | Testnet run records and market evidence; raw CLI logs stay in git-ignored `evidence/raw/` |
| `web/src/sandbox.mjs` · `live.js` | One-click testnet sale with keys generated in the browser |
| `web/src/liquidation.mjs` · `loan.js` | One-click Blend liquidation. `run.js` is the step list both runs share |
| `web/wasm/` | Contract code that the page installs. Only builds from CI, which checks them byte for byte |
| `web/record-liquidation.mjs` | Runs the liquidation on testnet and writes the record. Needs owner approval |
| `web/src/mainnet.mjs` · `check.js` | Exit check: open market, issuer hours and approvals of a real asset, read-only through Horizon |
| `web/src/hours.mjs` · `week.js` | Opening hours of BENJI redemptions and the chart of all recorded requests |
| `tools/localnet/` | In-memory Stellar ledger for end-to-end tests. Separate workspace and lockfile |
| `scripts/e2e.sh` | Runs the browser's sale and liquidation against the compiled contracts on `tools/localnet` |
| `tools/permission_history.mjs` · `tools/redemption_wait.mjs` | Count withdrawn approvals and redemption waits from Horizon |
| `docs/internal/` | Owner notes. Not part of the public documentation |

## Toolchain

Linux or WSL2 Ubuntu. On Windows run every command inside WSL.

- Rust `1.95.0` pinned in `rust-toolchain.toml`, target `wasm32v1-none`.
- `soroban-sdk = "=30.0.0"`, Stellar CLI `30.0.1`, Python 3.10+.
- Commit `Cargo.lock`. Use `--locked` everywhere.

## Gates

Run `bash scripts/check.sh`. It stops at the first failure and runs:

```sh
python3 tools/check_vectors.py
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
stellar contract build --locked
```

The web app has its own gates: `npm test` in `web/` and `bash scripts/e2e.sh`.

Report the real output of each gate. Record new results in `EVIDENCE.md`.

## Milestones

| ID | Scope | Status |
| --- | --- | --- |
| M0 | Workspace, pinned toolchain, lockfile, offline checker, vectors | Done |
| M1 | Pure pricing engine with exhaustive small-book and golden tests | Done |
| M2 | Types, errors, events, storage, `open` and `fund` | Done |
| M3 | `quote` and `seal` with the one-exclusion bound | Done |
| M4 | `preview`, `settle`, live route check and rollback | Done |
| M5 | `cancel`, `expire`, `claim`, isolation, local demo, evidence | Done |
| M6 | Testnet run per [docs/TESTNET.md](docs/TESTNET.md) | Done once: `evidence/testnet-20261215075822.md`. New runs need owner approval |
| M7 | Keeper and flash seller for Blend V2 liquidations | Done on a local ledger. Testnet run needs owner approval |

## SDK 30 facts that shaped the code

- `Option<custom struct>` fields inside `#[contracttype]` do not compile with testutils in soroban-sdk 30. The blueprint's `Option<Bid>`, `Option<Seal>` and `Option<Receipt>` are the enums `Slot`, `SealRecord` and `ReceiptRecord`. Do not switch back to `Option`.
- SAC failures surface as `Error(Contract, #n)` in the same code space as this contract's errors. For example SAC code 11 (`BalanceDeauthorizedError`) decodes as this crate's `BadQty` in a test client. Check which contract failed before mapping a code.
- A contract cannot be entered twice in one call. Blend calls the receiver of a flash loan while the borrower is still on the stack, so the receiver must be a second contract.
- Blend's pool turns errors of the asset contract into a plain VM trap. To show that an approval is the cause, compare with the same call without the transfer.
- Tests build `Env` with `capture_snapshot_at_drop: false`. Snapshot files on `/mnt/c` cost seconds per `Env`.
- Use `CARGO_TARGET_DIR` on the Linux filesystem when the checkout lives on a Windows drive.

## Conventions

- Checked arithmetic only. No floats, `as` casts on money, wrapping or saturating math.
- `require_auth()` on the stored participant for every actor-gated mutation. No caller-supplied signer.
- Effects, then interactions. The quote payout in `settle` stays last.
- New behavior needs a failing test first, named for the behavior.
