# ExitFloor

**Sell an issuer-gated Stellar asset to approved buyers in one transaction, at or above your floor price.**

Tokenized funds on Stellar can only move between wallets that the issuer has approved, so there is rarely an open market to sell into. ExitFloor is a Soroban contract for that sale. Three approved buyers deposit cash, the contract works out how much the seller can safely sell, and everything settles at once. If the issuer withdraws one buyer's approval before settlement, the seller can still sell the whole locked amount to the other two, at the agreed minimum average price.

On top of it, a [keeper for Blend V2](#liquidating-a-loan-on-blend) liquidates loans that are secured by such assets. The liquidator needs no cash and no approval from the issuer.

[Open the app](https://axlnd3r.github.io/ExitFloor/) · [Run it locally](#run-it) · [Testnet record](evidence/testnet-live-sale-20261223.md) · [What was checked](EVIDENCE.md)

![ExitFloor simulator: 800 tBILL is the largest safe sale at a floor of 0.97 tUSD](docs/exitfloor.png)

## Run it

Linux or WSL2 with Node.js 22.12+, npm and Python 3:

```sh
cd web && npm ci && npm start
```

Open <http://127.0.0.1:4178>. No wallet, key or account is needed for these four:

1. **Live sale.** Press **Start live sale**. The page creates six throwaway testnet accounts, issues a gated asset, deploys a fresh copy of the contract and runs the sale. Halfway through, the issuer withdraws a buyer's approval. The same sale as an ordinary batch payment fails on the ledger. ExitFloor still sells 800 units. Each step links to its transaction. It takes about 90 seconds.
2. **Blend loan.** Press **Start liquidation**. The page opens a private pool from Blend's own published contract, makes a loan, lets the price fall and liquidates it. It takes about 20 minutes, because Blend raises its offer over 200 ledgers.
3. **Order desk → Verify demo order.** Reads the sale of 15 December from the deployed contract and compares its receipt.
4. **Check a real asset.** Reads BENJI, or any other asset, from Stellar mainnet and says whether a buyer can be refused at delivery.

## Who needs this

The clearest user is a lending pool that accepts tokenized fund shares as collateral, when one of its loans goes bad. RedStone's 2026 report describes this case for BENJI, Franklin Templeton's money market fund: the pool has no onchain bids, a buyer's wallet must be approved by the issuer, and redemption happens once a day, offchain, for investors who passed the issuer's checks. The same report finds no onchain market for about 83% of tokenized asset value on Stellar ([source](https://www.redstone.finance/research/next-phase-rwa-stellar-2026/)).

| Way out | Good for | Problem for this seller |
| --- | --- | --- |
| Redeem with the issuer | Full value | Needs an approved investor account and waits for the issuer |
| Ordinary atomic batch payment | Free, no contract | One buyer without approval fails the whole transaction |
| Offers on the Stellar exchange | Assets with active bids | No bids, and no minimum on the average price |
| [RedStone Settle](https://www.redstone.finance/research/next-phase-rwa-stellar-2026/) | Auctions among approved liquidators | The report says it runs on EVM chains, not on Stellar |
| **ExitFloor** | A known set of approved buyers | Does not find buyers or discover the price |

Use something simpler if anyone can hold the asset, or if the issuer redeems fast enough for you.

## Liquidating a loan on Blend

On Blend, anyone may repay part of a bad loan and take the collateral behind it. With a gated asset that stops working. A liquidator that the issuer has not approved can pay the debt but cannot take the collateral out.

The keeper replaces both things a liquidator lacks, the cash and the approval. One transaction does this:

| Step | tBILL | tUSD |
| --- | ---: | ---: |
| 1. Borrow the size to sell from the pool, as a flash loan | +800 | |
| 2. Take over the auctioned share of the loan: its debt and its collateral | +822.68 | 760 owed |
| 3. Sell through ExitFloor to the buyers who are still approved | -800 | +776 |
| 4. Repay the debt with the buyers' cash | | -760 |
| 5. Return the flash loan out of the collateral | -800 | |
| Left for the borrower, or another approved address | **22.68** | |
| Left for the liquidator | | **16** |

If any step fails, none of them happens.

Before that, the liquidator calls `arm`. ExitFloor locks a size only for a seller that holds the asset, and the keeper holds nothing. So it borrows the collateral for the length of one call, locks 800 units and gives it back. From then on the sale survives losing any one buyer while Blend's auction runs.

- **The issuer** approves three contracts once: the pool, the keeper and its flash seller. The asset contract still refuses every receiver without approval, so this opens no side door.
- **The liquidator** signs four calls: `open`, `arm`, `liquidate`, and `cancel` if someone else was faster. It can demand a minimum gain.
- **Blend** needs no change. We test against its published pool contract, Wasm hash `a41fc53d…`, which is the one behind [the Fixed V2 pool on mainnet](https://stellar.expert/explorer/public/contract/CAJJZSGMMM3PD7N33TAPHGBUGTB43OC73HVIK2L2G6BNGGGYOSSYBXBD).
- **ExitFloor** is unchanged too. The keeper is an ordinary seller to it.

There are two contracts because Soroban does not let a contract be called again while it is still running. The [keeper](contracts/keeper/src/lib.rs) takes the loan, and the [flash seller](contracts/flash-seller/src/lib.rs) receives it and sells.

What it does not solve: buyers still have to be found. The pool must be active, because Blend stops flash loans when it is on ice. All of Blend's collateral is on offer after 200 ledgers, about 17 minutes, and an order lasts at most an hour.

## How the size is chosen

The seller holds 1,000 tBILL and wants an average of at least 0.97 tUSD.

| Buyer | Wants up to | Pays per unit | Deposits |
| --- | ---: | ---: | ---: |
| A | 600 | 0.99 | 594 |
| B | 400 | 0.98 | 392 |
| C | 600 | 0.96 | 576 |

The contract removes each buyer in turn and checks what the other two would pay.

| Size | Without A | Without B | Without C | Floor | |
| ---: | ---: | ---: | ---: | ---: | --- |
| 1,000 | 968 | 978 | 986 | 970 | Refused |
| 801 | 776.96 | 786.96 | 790.98 | 776.97 | Refused, short by 0.01 |
| **800** | **776** | **786** | **790** | **776** | **Accepted** |

The seller locks 800 and keeps 200. If A then loses approval, B and C take 400 each and the seller receives 776 tUSD. A and C withdraw their unused cash. When the third bid is deep enough, the safe size is the whole request and nothing is held back (`request_is_safe` in [the golden books](spec/vectors.json)).

## How a sale works

1. **Open.** The seller names three buyers, a target size, a floor and a deadline of up to one hour.
2. **Fund.** Each buyer deposits the full value of its bid. The contract checks that the issuer has approved it.
3. **Seal.** The contract computes the largest safe size. The seller locks a size up to that limit and keeps the asset.
4. **Settle.** The contract reads the approvals again. If they changed, the old route is refused and the seller signs the new one. Deliveries and payment happen in one transaction or not at all.
5. **Claim.** Unused cash goes back to the buyer it came from.

There is no admin, upgrade path, fee or oracle. The approval check uses the `authorized` function of the [Stellar Asset Contract](https://developers.stellar.org/docs/tokens/stellar-asset-contract), so it reads the issuer's real decision and not a copy of an allowlist.

## What we measured

We counted every approval that the BENJI issuer withdrew on mainnet over 120 days: 125,053 operations, 1,414 approved wallets, **5 withdrawals** outside of single-transaction approvals ([method and transactions](evidence/benji-permissions-20261223.md)).

So the loss is real but rare. At that rate, one of three buyers would lose approval during a one-hour order about once in 270,000 orders. The size limit is a safety margin. The reason to use ExitFloor is that the sale has no other onchain venue. We publish the number because it weakens our own headline scenario.

## On Stellar testnet

| Item | Link |
| --- | --- |
| Contract | [`CCGG5AOZOTPHTLOCAJ4YJYXQNGF7KYLQHH5RA6IN3Y7VSQVWXEKAQZVA`](https://stellar.expert/explorer/testnet/contract/CCGG5AOZOTPHTLOCAJ4YJYXQNGF7KYLQHH5RA6IN3Y7VSQVWXEKAQZVA) |
| Wasm hash | `3f754d4bcbfad697c4b39ab7aa12aad4cb07210a62de60500b2087e9210e30d2`, [rebuilt from this source with the same hash](https://github.com/Axlnd3r/ExitFloor/actions/runs/51235101881) |
| Seller locks 800 tBILL | [`9479d32f…`](https://stellar.expert/explorer/testnet/tx/9479d32f31512fa22b58b6153b4b3c72640b8354bfc0dad0b4ac39fb27e7a372) |
| Issuer withdraws A's approval | [`62d0fbc0…`](https://stellar.expert/explorer/testnet/tx/62d0fbc0c5bf99603ce9a25016323abbb1e7a02eb99a4f934a78c69ce5c02d70) |
| B and C receive 400 each, seller receives 776 tUSD | [`0e1e1596…`](https://stellar.expert/explorer/testnet/tx/0e1e15962a4f0de8310e7f6aef282ccad66b0dc7fbfe3a2aa45ccf64acdfa8ec) |
| A withdraws 594 tUSD without approval for tBILL | [`f2c8ab65…`](https://stellar.expert/explorer/testnet/tx/f2c8ab65fe3fac8c48238c10b862b17525fe84f992711a13b36f17d30d63ffbc) |

These are from the first run on 15 December. [All 30 transactions](evidence/testnet-20261215075822.md).

The live sale deploys the same Wasm hash again for each visitor. In [the run of 23 December](evidence/testnet-live-sale-20261223.md), the plain batch [failed in ledger 6394586](https://stellar.expert/explorer/testnet/tx/70e19af26a1ca2ae7919a27658b6ee54c9f89a9a324819b86f32c015fe799f96) and ExitFloor [settled in the next one](https://stellar.expert/explorer/testnet/tx/63db7a6e8abcfa0d2b30d40b3b502e280741d745fc67c8d030b34a02d78e37d1).

## Real, simulated and missing

| Part | State |
| --- | --- |
| Contract, escrow, size limit, approval check, settlement, refunds | Real, on testnet |
| tBILL and tUSD | Synthetic test assets with real issuer flags |
| The issuer's withdrawal of approval | A real issuer transaction, made by the demo |
| Blend pool in the liquidation | Blend's own contract, in a private pool that the demo opens |
| Price feed and backstop figures of that pool | Staged by [a test contract](contracts/stage/src/lib.rs), so that the price can fall on demand |
| Exit simulator at the top of the page | Local arithmetic, no network |
| Mainnet deployment, real buyers, price discovery | Missing |
| Audit | None. Do not use this with real funds |

## Test it

| Command | What it proves |
| --- | --- |
| `cd web && npm test` | Pricing, input limits, signing checks, mainnet parsing, shipped contract code. 19 tests |
| `bash scripts/demo.sh` | The story above on the contract in the Soroban test host |
| `bash scripts/check.sh` | Independent price model, formatting, Clippy, 49 contract tests, Wasm build. 10 of the tests liquidate loans in Blend's real pool contract |
| `bash scripts/e2e.sh` | The browser's live sale and its Blend liquidation against the compiled contracts on a local ledger |
| `node tools/permission_history.mjs` | Repeats the BENJI count from Horizon |

The Rust commands need [rustup](https://rustup.rs) and [Stellar CLI 30.0.1](https://github.com/stellar/stellar-cli/releases/tag/v30.0.1). `rust-toolchain.toml` pins the compiler.

[`tools/localnet`](tools/localnet) is a small in-memory ledger that we wrote for the end-to-end test. It runs contract calls in `soroban-env-host`, the same host that validators use, with each transaction's own footprint, instruction limit and signatures. It is a test tool, not a network.

## Where things are

| Path | Contents |
| --- | --- |
| `contracts/exitfloor/src/math.rs` | Pricing: best fill, one-buyer-missing check, search for the safe size |
| `contracts/exitfloor/src/lib.rs` | Entry points and guards |
| `contracts/exitfloor/src/test/` | Story, authorization trees, lifecycle, golden books |
| `web/src/sandbox.mjs` | The live sale |
| `web/src/stellar.mjs` | Testnet client and wallet checks for the order desk |
| [BLUEPRINT.md](BLUEPRINT.md) · [docs/ACCEPTANCE.md](docs/ACCEPTANCE.md) | Contract specification and required tests |
| [AGENTS.md](AGENTS.md) | Conventions and gates for contributors |

## Known limits

- Exactly three buyers, one asset pair per deployment, whole units, and orders of one hour at most.
- The size limit covers the loss of one buyer. If two lose approval, the seller can cancel or let the order expire, and all deposits are returned.
- A deposited bid cannot be changed or withdrawn before the order closes. Buyers earn nothing for waiting.
- The seller's own approval, balance and trustlines can still stop a settlement. Nothing moves in that case.
- A wallet that the issuer approves only for the length of one transaction cannot bid. We saw two such BENJI wallets.
- The order desk works with Varial (formerly Freighter). Its signing code passed tests with a local signer. Signing with the real extension has not been tested.
- A testnet reset removes the recorded contracts and their history. The live runs keep working, because the page brings the contract code and uploads it when the network has lost it.
- Errors from the asset contract share number codes with this contract. Check which contract failed before naming an error.

Apache-2.0 licensed.
