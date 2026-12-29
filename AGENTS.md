# AGENTS.md · Outro

Instructions for coding agents (Codex, Claude Code, AGY or similar). `CLAUDE.md` points here.

## Ground rules

- Normative spec: [BLUEPRINT.md](BLUEPRINT.md). Acceptance: [docs/ACCEPTANCE.md](docs/ACCEPTANCE.md). Evidence: [EVIDENCE.md](EVIDENCE.md).
- Reply to the project owner in Indonesian. Keep code identifiers, comments and public repository docs in English.
- Preserve the owner's changes. Read a file before editing it.
- Do not deploy, publish, push, use mainnet, collect or print private keys, or add a UI, agent service or unrelated dependency unless the owner asks for that milestone.
- Never claim an audit, a passing check that was not run, or a transaction that was only simulated. A missing tool blocks its check; it is not a pass.
- Golden data in `spec/vectors.json` is never edited to fit the implementation.

## Run the demo

```sh
cd web && npm ci && npm start
```

Then open <http://127.0.0.1:4178> and press **Watch the run**. It needs Node.js 22.12+ and Python 3, but no environment variable, wallet or key. **Run it live on testnet** sends real testnet transactions with throwaway accounts and takes about 20 minutes.

## Layout

| Path | Purpose |
| --- | --- |
| `contracts/exitfloor/src/lib.rs` | Contract entry points and shared guards |
| `contracts/exitfloor/src/math.rs` | Pure pricing engine, no host calls |
| `contracts/exitfloor/src/types.rs` · `error.rs` · `events.rs` · `storage.rs` | Wire types, stable errors, typed events, storage and TTL |
| `contracts/exitfloor/src/test/` | Host tests: `flow`, `auth`, `lifecycle`, `standing`, `vectors` |
| `contracts/keeper/` · `contracts/flash-seller/` | Liquidation of gated collateral on Blend V2. The keeper takes the flash loan, the flash seller is the seller in Outro |
| `contracts/keeper/src/test.rs` · `test/` | Host tests in Blend's own pool Wasm: the liquidation itself, `standing` orders, the redemption `desk` |
| `contracts/links/` | Interfaces of Outro, Blend V2 and a redemption desk that the two contracts call |
| `contracts/stage/` | Test only: price feed and backstop figures for a private Blend pool, a stand-in desk, test cash |
| `contracts/keeper/testdata/` | Blend's published pool Wasm and its licence |
| `spec/vectors.json` | Golden books (integers, large values as strings) |
| `spec/interface.rs.txt` · `spec/keeper.rs.txt` | Interfaces exported from the compiled Wasm |
| `tools/check_vectors.py` | Independent offline model check, stdlib only |
| `scripts/check.sh` · `scripts/demo.sh` | All gates · one-command local demo |
| `scripts/testnet-demo.sh` · `tools/verify_testnet_evidence.py` | Testnet run with evidence · Horizon check of recorded hashes |
| `evidence/` | Testnet run records and market evidence; raw CLI logs stay in git-ignored `evidence/raw/` |
| `web/src/liquidation.mjs` · `sandbox.mjs` | `Guard` locks an order and lends, `Liquidation` comes later with new accounts and public facts only. `sandbox.mjs` holds the network handling |
| `web/src/run.js` · `record.mjs` | The step list, which replays the recorded run or shows a live one. What a record says, for the page and the report |
| `web/wasm/` | Contract code that the page installs. Only builds from CI, which checks them byte for byte. If they differ, CI prints the right ones in base64 |
| `web/record.mjs` | Locks an order on testnet, or liquidates with a recorded one. Needs owner approval. Workflow: `record.yml` |
| `web/check-order.mjs` · `web/src/check.mjs` | Compares a pool with its order on the ledger. Reads only |
| `evidence/liquidation-testnet.json` · `.md` | The recorded run of 23 December, with version 1 of the contracts. The page replays the JSON, and a test compares both files and the README |
| `evidence/outro-order-testnet.json` · `outro-liquidation-testnet.json`, each with its `.md` | The order that was locked on 24 December with the contracts of this repository, and the liquidation that used it on the 28th |
| `evidence/outro-order-2-testnet.json` · `.md` | A second order, locked on 28 December, to repeat the liquidation while BENJI is closed. `record.yml` uses it by default |
| `evidence/outro-liquidation-2-testnet.json` · `.md` | The liquidation that used the second order on 28 December at 22:28 UTC, while BENJI was closed |
| `web/src/hours.mjs` · `week.js` | Opening hours of BENJI redemptions and the chart of all recorded requests |
| `tools/localnet/` | In-memory Stellar ledger for end-to-end tests. Separate workspace and lockfile |
| `scripts/e2e.sh` | Runs the browser's liquidation against the compiled contracts on `tools/localnet` |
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

The contracts in `web/wasm/` belong to the recorded orders on testnet. Any change of contract code, also of a doc comment on an exported item, changes their hashes and separates the repository from those orders.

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
| M7 | Keeper and flash seller for Blend V2 liquidations | Done. Testnet record: `evidence/liquidation-testnet.md`. New runs need owner approval |
| M8 | One feature on the site and in the README: the liquidation. Everything else was removed on 24 December | Done |
| M9 | Standing orders: locked up to five days ahead, usable by anyone, in parts, final. Desk first, pool cap, check for operators | Done. Order locked on testnet on 24 December, used on 28 December. A second one was locked and used on 28 December, while BENJI was closed. New runs need owner approval |

## SDK 30 facts that shaped the code

- `Option<custom struct>` fields inside `#[contracttype]` do not compile with testutils in soroban-sdk 30. The blueprint's `Option<Bid>`, `Option<Seal>` and `Option<Receipt>` are the enums `Slot`, `SealRecord` and `ReceiptRecord`. Do not switch back to `Option`.
- SAC failures surface as `Error(Contract, #n)` in the same code space as this contract's errors. For example SAC code 11 (`BalanceDeauthorizedError`) decodes as this crate's `BadQty` in a test client. Check which contract failed before mapping a code.
- A contract cannot be entered twice in one call. Blend calls the receiver of a flash loan while the borrower is still on the stack, so the receiver must be a second contract.
- Blend's pool turns errors of the asset contract into a plain VM trap. To show that an approval is the cause, compare with the same call without the transfer.
- A transaction may only write as many bytes as its own simulation did. Buyers who deposit into the same order at the same time make each other fail, so clients deposit one after the other.
- In the first ledger of a Blend auction there is no collateral on offer, and a withdrawal fails whatever the approvals are. Compare liquidators only when the lot is full. After the 200th ledger Blend forgives part of the debt instead.
- `authorized()` of the asset contract fails for an account without a trustline, instead of answering `false`. Anyone can delete an empty trustline of its own, so ask with `try_authorized`.
- A delivery fails if the receiver's trustline has no room, although the receiver is approved.
- The contracts must keep their own entries alive. A test network with a short minimum lifetime shows what they forget.
- Tests build `Env` with `capture_snapshot_at_drop: false`. Snapshot files on `/mnt/c` cost seconds per `Env`.
- Use `CARGO_TARGET_DIR` on the Linux filesystem when the checkout lives on a Windows drive.

## Conventions

- Checked arithmetic only. No floats, `as` casts on money, wrapping or saturating math.
- `require_auth()` on the stored participant for every actor-gated mutation. No caller-supplied signer.
- Effects, then interactions. The quote payout in `settle` stays last.
- New behavior needs a failing test first, named for the behavior.
