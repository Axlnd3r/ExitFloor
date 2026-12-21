# Outro · A price floor for Stellar assets

**How many units can I sell at my minimum average price if one approved buyer loses permission to receive the asset?**

Outro helps treasury teams size a sale of a permissioned Stellar asset. Three buyers deposit their bids before the seller commits. The contract checks what the seller would receive if each buyer lost permission in turn. At settlement it reads the current authorizations again and requires the seller to approve the route.

**Stellar Testnet · 21 December 2026.** The issuer revoked buyer A's access during the 15 December run. The seller received 776 tUSD for 800 tBILL from B and C. A sale of 801 would have missed the floor by 0.01 tUSD. The web app can check the receipt without a wallet. Assets are synthetic. The repository, Rust crate and deployed contract retain their original ExitFloor identifiers.

[Try Outro online](https://outro-price-floors-for-stellar-assets-simulate-auppb42hkc.openbot.site/) · [Watch the 48-second demo](docs/Outro-Demo.mp4) · [Recorded transactions](evidence/testnet-20261215075822.md) · [Checks and limitations](EVIDENCE.md)

The public demo is hosted until 20 January 2027. You can also run the same app locally.

## How to run

From the repository root on Linux or WSL2 with Node.js 22.12+, npm and Python 3, run this command. For WSL, use a checkout on the Linux filesystem.

```sh
cd web && npm ci && npm start
```

Open [the local app](http://127.0.0.1:4178). These two checks need no wallet.

1. Enter **801** tBILL and inspect the shortfall. Choose **Max safe**, then **Simulate exit**. Exclude **Buyer A** to see the two 400-unit fills. This fixed example also works offline by opening `web/dist/index.html` after the build.
2. Choose **Testnet app** and **Verify demo order**. The app compares the deployed pair, buyers, floor, size and settlement receipt with the example. If the order cannot be read, it tries to confirm four historical transaction hashes through Horizon. In that mode, the amounts shown come from the saved example.

![Outro simulator with the 800 tBILL maximum at a 0.97 tUSD average floor](docs/outro.png)

### Working with testnet orders

Use the local server or an HTTPS site for wallet access. Connect a single-key [Varial (formerly Freighter) wallet](https://developers.stellar.org/docs/build/guides/freighter/integrate-freighter-react) on Stellar Testnet. **New order** takes three buyer addresses. Share the seller address and order number with each buyer so they can use **Find order**. Refresh after each deposit. The seller reviews the size and settlement separately. The app also exposes cancellation, expiry and refunds when available.

Transactions require funded test accounts. To complete a sale with this deployed pair, participants need the appropriate trustlines and issuer permissions, the seller needs tBILL and buyers need tUSD. The site does not distribute tokens. The [CLI walkthrough](docs/TESTNET.md) creates an independent test setup with its own issuer, assets and deployment.

In `web/`, `npm test` runs 14 tests. `npm run verify:testnet` reads the recorded order and reserves, then assembles an unsigned open after simulation. It needs the deployed state and sends no transaction. For a separate check of all 30 historical transactions, run `python3 tools/verify_testnet_evidence.py evidence/testnet-20261215075822.md` from the repository root.

## On Stellar testnet

| Item | Link |
| --- | --- |
| ExitFloor contract | [`CCGG5AOZOTPHTLOCAJ4YJYXQNGF7KYLQHH5RA6IN3Y7VSQVWXEKAQZVA`](https://stellar.expert/explorer/testnet/contract/CCGG5AOZOTPHTLOCAJ4YJYXQNGF7KYLQHH5RA6IN3Y7VSQVWXEKAQZVA) |
| tBILL SAC (asset, auth required + revocable) | [`CAF5CDJ4A35NF743MJXSQB3H5JLMYBW5CIST5GGB3P32MQGRQ27CJJHN`](https://stellar.expert/explorer/testnet/contract/CAF5CDJ4A35NF743MJXSQB3H5JLMYBW5CIST5GGB3P32MQGRQ27CJJHN) |
| tUSD SAC (payment) | [`CBKMVV56SPG3WYVSTEUWP7FUFUBG3PD5P3CU5O4P34EBNKMCTPNTNMJ2`](https://stellar.expert/explorer/testnet/contract/CBKMVV56SPG3WYVSTEUWP7FUFUBG3PD5P3CU5O4P34EBNKMCTPNTNMJ2) |
| `seal(800)` | [`9479d32f…`](https://stellar.expert/explorer/testnet/tx/9479d32f31512fa22b58b6153b4b3c72640b8354bfc0dad0b4ac39fb27e7a372) |
| Issuer revokes buyer A for tBILL | [`62d0fbc0…`](https://stellar.expert/explorer/testnet/tx/62d0fbc0c5bf99603ce9a25016323abbb1e7a02eb99a4f934a78c69ce5c02d70) |
| `settle` on the fresh B+C route: 400 + 400 tBILL for 776 tUSD | [`0e1e1596…`](https://stellar.expert/explorer/testnet/tx/0e1e15962a4f0de8310e7f6aef282ccad66b0dc7fbfe3a2aa45ccf64acdfa8ec) |
| A claims 594 tUSD while still revoked for tBILL | [`f2c8ab65…`](https://stellar.expert/explorer/testnet/tx/f2c8ab65fe3fac8c48238c10b862b17525fe84f992711a13b36f17d30d63ffbc) |

`seal(801)`, the stale mask-7 settlement and B's empty claim were rejected in RPC simulation with errors #16, #18 and #20, so they never reached the ledger. All 30 transactions of the run, final balances and identifiers: [evidence/testnet-20261215075822.md](evidence/testnet-20261215075822.md). Reproduce with `bash scripts/testnet-demo.sh` (creates new disposable identities through friendbot).

## Run the contract locally

From the repository root on Linux or WSL2 Ubuntu, use [rustup](https://rustup.rs), Python 3.10+ and [Stellar CLI 30.0.1](https://github.com/stellar/stellar-cli/releases/tag/v30.0.1). `rust-toolchain.toml` installs Rust 1.95.0 and the `wasm32v1-none` target on first use. No environment variables or keys are needed.

```sh
bash scripts/demo.sh     # one-command demo: offline model check, then the story below on the real contract
bash scripts/check.sh    # all gates: model check, fmt, clippy, tests, Wasm build
```

The demo runs the contract inside the Soroban host test environment, not on a network. Expected tail of its output:

```text
quote: q_max = 800 units, worst one-exclusion proceeds = 776.0000000 tUSD
seal(801) -> UnsafeSize
settle(mask 7, old plan) -> RouteChanged
preview -> mask 6 fills A 0 B 400 C 400 out 776.0000000 tUSD
claims: A 594.0000000 tUSD, B None, C 192.0000000 tUSD
reserves after claims: owed 0 balance 0
```

`tools/check_vectors.py` alone needs only Python. It checks optimal proceeds for every buyer subset in the fixture books with methods independent of the contract, plus the boundary, routes, refunds and conservation. It does not call Stellar.

## A treasury needs to raise cash

The seller holds 1,000 synthetic tBILL and sets a minimum **average** price of 0.97 tUSD per unit. Offers may fill partially. The entire quantity the seller finally approves must fill in one settlement.

| Buyer | Capacity in whole tBILL | tUSD per unit | tUSD deposited |
| --- | ---: | ---: | ---: |
| A | 600 | 0.99 | 594 |
| B | 400 | 0.98 | 392 |
| C | 600 | 0.96 | 576 |
| Total | 1,600 | | 1,562 |

| Quantity | All active | A excluded | B excluded | C excluded | Required | Passes all three exclusions |
| ---: | ---: | ---: | ---: | ---: | ---: | :---: |
| 1,000 | 986 | 968 | 978 | 986 | 970 | No |
| 801 | 790.98 | 776.96 | 786.96 | 790.98 | 776.97 | No |
| **800** | **790** | **776** | **786** | **790** | **776** | **Yes** |

The last unit matters. With A gone, B buys the first 400 and C pays 0.96 for each remaining unit. At 801, proceeds miss the minimum by 0.01. At 800, B and C take 400 each, so the seller receives exactly 776. **The seller still owns the other 200 tBILL.** They are never deposited.

At that fill, A can reclaim 594, B has no refund and C can reclaim 192. The 776 payout and 786 remaining reconcile to the 1,562 deposit. Each buyer's unused cash is separately claimable.

## The contract boundary

1. **Open.** The seller names three distinct addresses, a target size, a floor and a common deadline.
2. **Fund.** Each buyer transfers its full bid value into escrow. Bid replacement and early withdrawal are disabled.
3. **Quote and seal.** The contract checks the three live authorizations and computes the maximum size under any one exclusion. The seller explicitly selects a positive size up to that bound. A seal records the size and terms. The seller keeps the asset.
4. **Preview and settle.** The seller inspects the active buyer set, authorizes the concrete transfer tree and submits. Any route change invalidates that plan. On a fresh valid plan, all asset deliveries and the payout commit together.
5. **Claim.** Unspent cash returns only to the originating buyer after settlement, cancellation or expiry.

A single buyer going offline after funding does not in itself invalidate a bid. No new buyer signature is required to settle. The modeled failure is losing the asset-receiving authorization of one address. Changes to the seller's balance, trustline capacity, ledger footprint, payment asset or issuer policies can still prevent execution. If a settlement fails, the trade is rolled back. Earlier deposits remain accounted for and network fees can apply.

## Why Stellar

The demo uses two [Stellar Asset Contracts](https://developers.stellar.org/docs/tokens/stellar-asset-contract) and a real issuer [authorization change](https://developers.stellar.org/docs/tokens/control-asset-access) on testnet. The asset moves directly from the seller to authorized buyers. Escrow holds payment tokens only. The proposed contribution is sizing a trade against losing one funded counterparty, alongside enforceable minimum proceeds.

## Scope

- One fixed pair per deployment, three named buyers per order, independent order keys, whole asset units and exact seven-decimal payment arithmetic.
- Synthetic assets on Stellar testnet. No issuer redemption, issuer approval service, KYC decision, lending, routing to public DEXs, fees or oracle pricing.
- A buyer may earn a spread, but capital can sit idle until the common deadline. The first version deliberately measures that cost. A production fee model requires separate validation.

## For builders

| Read | Use |
| --- | --- |
| [START-HERE.md](START-HERE.md) | Indonesian handoff and the prompt for Codex, Claude Code or AGY |
| [AGENTS.md](AGENTS.md) | Scope, repository conventions and verification gates |
| [BLUEPRINT.md](BLUEPRINT.md) | Normative Rust/Soroban contract spec, wire types, math, state transitions and invariants |
| [Acceptance tests](docs/ACCEPTANCE.md) | Required scenarios, property tests, authorization and rollback checks |
| [Testnet playbook](docs/TESTNET.md) | Demo setup, issuer revocation, evidence collection and failure diagnostics |
| [Reference vectors](spec/vectors.json) | Fixed machine-readable examples with integer units |

### Build

Rust 1.95.0 (pinned), `soroban-sdk = "=30.0.0"`, Stellar CLI 30.0.1 and `wasm32v1-none` for the Protocol 30 baseline, with the lockfile committed. These commands were run and pass locally ([evidence](EVIDENCE.md)):

```sh
python3 tools/check_vectors.py
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
stellar contract build --locked
```

Local build: 27,668-byte Wasm, hash `3f754d4bcbfad697c4b39ab7aa12aad4cb07210a62de60500b2087e9210e30d2`. Byte-for-byte reproducibility on another machine is not yet checked.

### Repository layout

| Path | Contents |
| --- | --- |
| [web/](web/) | Offline simulator, Motion Canvas diagrams, Stellar Testnet client and browser tests |
| `contracts/exitfloor/src/math.rs` | Pure pricing engine: best fill, one-exclusion test, `q_max` search |
| `contracts/exitfloor/src/lib.rs` | Contract entry points and guards |
| `contracts/exitfloor/src/test/` | Host tests for the story, authorization trees, lifecycle and golden vectors |
| `spec/` | Golden vectors and the interface exported from the Wasm |
| `tools/`, `scripts/` | Offline checker, Horizon evidence check, demo, gate and testnet scripts |
| `evidence/` | Recorded testnet runs |

### Known limitations

- Testnet only, one recorded run. Host tests use contract addresses as participants; G-account trustlines and real issuer revocation are covered by the testnet run, not by `cargo test`.
- The CLI executed the recorded sale. Browser reads and unsigned simulation were verified on testnet. The wallet flow was tested with a local signer only. Live extension signing and submission through the UI remain unverified.
- Orders can be archived. Testnet resets can also remove deployments and transaction history. The simulator and recorded evidence remain available offline.
- soroban-sdk 30 cannot derive test XDR for `Option<custom struct>` fields, so the blueprint's `Option<Bid>`, `Option<Seal>` and `Option<Receipt>` are the enums `Slot`, `SealRecord` and `ReceiptRecord`.
- SAC failures share the `Error(Contract, #n)` code space with this contract. Clients must check which contract failed before naming an error.
- Not audited.
