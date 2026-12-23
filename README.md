# Outro

**Sell a gated Stellar asset at your floor price, even when the issuer is closed.**

BENJI is Franklin Templeton's tokenized money market fund, with more than a billion dollars on Stellar. Approved wallets may pass it on at any hour, but the fund [redeems it for cash only in business hours](https://www.franklintempleton.com/forms-literature/download-preview/9001-P). We measured what that means for holders: **102 of 359 redemption requests had to wait, for a median of 13.9 hours and up to 92 hours.** Money sent by ACH then takes another two to three business days. On the Stellar exchange, nobody bids for BENJI at all.

Outro is a Soroban contract for selling at those hours. Three approved buyers deposit cash. The contract works out how much can safely be sold at the seller's minimum price, and asset and cash change hands in one transaction, on any day at any time.

[Open the app](https://axlnd3r.github.io/ExitFloor/) · [Run it locally](#run-it) · [Testnet record](evidence/testnet-live-sale-20261223.md) · [What was checked](EVIDENCE.md)

![Every BENJI redemption request from 25 August to 23 December 2026 by weekday and hour in New York. Requests before 5 PM on weekdays settled within minutes, except on holidays. All others had to wait.](docs/benji-redemptions.png)

*Outro was called ExitFloor until 23 December 2026. The repository address, the contract code and earlier records keep the old name, so the code can still be matched with its published hash.*

## The problem in numbers

| Mainnet, 25 August to 23 December 2026 | |
| --- | ---: |
| Days on which at least one BENJI holder asked to redeem | 106 of 120 |
| Requests that had to wait for the issuer to open | 102 of 359 |
| Weekend requests that settled at once | 0 of 33 |
| Offers on the Stellar exchange to buy BENJI, at any price | 0 |

A similar asset that anyone may hold has no such problem. On 23 December, the same exchange quoted 1,150.43 USDC for 1,000 USDY in one step, and nothing for a single BENJI. RedStone's 2026 report finds no onchain market for about 83% of tokenized asset value on Stellar ([source](https://www.redstone.finance/research/next-phase-rwa-stellar-2026/)).

Holidays make it worse. Christmas Day 2026 is a Friday, so a redemption requested then [is processed on Monday 28 December](https://cryptoslate.com/franklin-templetons-benji-fund-has-a-new-distribution-deal-when-can-investors-cash-out/).

Every figure is in [the evidence](evidence/benji-redemptions-20261223.md), with [all 359 pairs of times](evidence/benji-redemptions-20261223.csv) and the script that reads them from the ledger.

## Run it

Linux or WSL2 with Node.js 22.12+, npm and Python 3:

```sh
cd web && npm ci && npm start
```

Open <http://127.0.0.1:4178>. No wallet, key or account is needed.

1. **Exit check.** Press **Check my exits**. The page reads mainnet and shows three ways out of BENJI, or of another asset, at this moment: the open market, the issuer, and approved buyers.
2. **Live sale.** Press **Start live sale**. The page issues a gated asset on testnet with throwaway accounts, deploys a fresh copy of the contract and sells 800 units. Halfway through, the issuer withdraws a buyer's approval. An ordinary batch payment for the same sale fails on the ledger, and Outro still settles. It takes about 90 seconds, and every step links to its transaction.
3. **Blend loan.** Press **Start liquidation**. The page opens a private pool from Blend's own published contract, makes a loan, lets the price fall and liquidates it. It takes about 20 minutes, because Blend raises its offer over 200 ledgers.
4. **Order desk → Verify demo order.** Reads the sale of 15 December from the deployed contract and compares its receipt.

## Who it is for

**The seller** holds a gated asset and needs cash after hours: a treasury that has to pay on Saturday, or a fund that has to meet a margin call at night.

**The buyer** is another wallet that the issuer has already approved. It pays slightly less than the redemption value now and redeems when the issuer opens. The price of that service is small. For a return of 10% a year, a buyer would ask:

| Wait to bridge | Discount on 100,000 USD |
| --- | ---: |
| Median night, 13.9 hours | 16 USD |
| Friday 5:30 PM to Monday 7:31 AM, 62 hours | 71 USD |
| Longest in our data, 92.2 hours | 105 USD |

Each further day until the buyer's own redemption money arrives adds about 27 USD.

**The lender** has the same problem when a loan goes bad. See [liquidating a loan on Blend](#liquidating-a-loan-on-blend).

| Way out | Good for | Problem for this seller |
| --- | --- | --- |
| Redeem with the issuer | Full value, settled within minutes when open | Closed in the evening, on weekends and on holidays. ACH adds two to three business days |
| A fund that redeems at any hour, such as [Ondo's OUSG](https://www.upshift.finance/blog/buidl-vs-usyc-vs-benji) | Holders of that fund | Does not help holders of a fund that keeps office hours |
| Offers on the Stellar exchange | Assets with active bids | No bids, and no minimum on the average price |
| Ordinary atomic batch payment | Free, no contract | One buyer without approval fails the whole transaction |
| [RedStone Settle](https://www.redstone.finance/research/next-phase-rwa-stellar-2026/) | Auctions among approved liquidators | The report says it runs on EVM chains, not on Stellar |
| **Outro** | A known set of approved buyers, at any hour | Does not find buyers or discover the price |

Use something simpler if anyone can hold the asset, or if you can wait for the issuer.

## What the data changed

We measured before we believed our own story, and it moved the project.

- **The common problem is a closed door, not a lost buyer.** We first built Outro for the case that a buyer loses approval in the middle of a sale. On mainnet that is rare: [5 withdrawals among 1,414 approved wallets in 120 days](evidence/benji-permissions-20261223.md), or about one order in 270,000. Waiting for the issuer hits more than one request in four. The size limit below is a safety margin. The opening hours are the reason to use it.
- **The fund's own rules leave the side door open.** The [prospectus](https://www.franklintempleton.com/forms-literature/download-preview/9001-P) lets approved wallets transfer shares to each other at any hour, and not necessarily at net asset value. It also says that the transfer agent does not bring buyers and sellers together. Outro is the missing settlement step. It never holds the asset, so the contract itself needs no approval.
- **The ledger is more exact than the prospectus.** "Business hours" turn out to be about midnight to 5 PM New York time, and everything else waits until 7:31 AM on the next business day. That rule explains 348 of the 359 cases, and a test replays all of them.
- **No contract on Stellar holds BENJI today**, so no lending pool takes it as collateral. The Blend keeper is for a pool that wants to. We do not claim that one is waiting.
- **Blend's real pool behaves differently from what we assumed.** It refuses to liquidate more of a loan than brings it back to health, and an auction only opens one ledger after it is created. We found both by testing against the published contract instead of a mock.

## How the size is chosen

![The simulator at the top of the page: 800 tBILL is the largest safe sale at a floor of 0.97 tUSD](docs/outro.png)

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

## Liquidating a loan on Blend

On [Blend](https://docs.blend.capital), anyone may repay part of a bad loan and take the collateral behind it. With a gated asset that stops working. A liquidator that the issuer has not approved can pay the debt but cannot take the collateral out.

The keeper replaces both things a liquidator lacks, the cash and the approval. One transaction does this:

| Step | tBILL | tUSD |
| --- | ---: | ---: |
| 1. Borrow the size to sell from the pool, as a flash loan | +800 | |
| 2. Take over the auctioned share of the loan: its debt and its collateral | +822.68 | 760 owed |
| 3. Sell through Outro to the buyers who are still approved | -800 | +776 |
| 4. Repay the debt with the buyers' cash | | -760 |
| 5. Return the flash loan out of the collateral | -800 | |
| Left for the borrower, or another approved address | **22.68** | |
| Left for the liquidator | | **16** |

If any step fails, none of them happens.

Before that, the liquidator calls `arm`. Outro locks a size only for a seller that holds the asset, and the keeper holds nothing. So it borrows the collateral for the length of one call, locks 800 units and gives it back. From then on the sale survives losing any one buyer while Blend's auction runs.

- **The issuer** approves three contracts once: the pool, the keeper and its flash seller. The asset contract still refuses every receiver without approval, so this opens no side door.
- **The liquidator** signs four calls: `open`, `arm`, `liquidate`, and `cancel` if someone else was faster. It can demand a minimum gain.
- **Blend** needs no change. We test against its published V2 pool contract, Wasm hash `a41fc53d…`, which is the one behind [the Fixed V2 pool on mainnet](https://stellar.expert/explorer/public/contract/CAJJZSGMMM3PD7N33TAPHGBUGTB43OC73HVIK2L2G6BNGGGYOSSYBXBD).
- **Outro** is unchanged too. The keeper is an ordinary seller to it.

There are two contracts because Soroban does not let a contract be called again while it is still running. The [keeper](contracts/keeper/src/lib.rs) takes the loan, and the [flash seller](contracts/flash-seller/src/lib.rs) receives it and sells.

What it does not solve: buyers still have to be found. We have not tested V2.1 of Blend. The pool must be active, because Blend stops flash loans when it is on ice. All of Blend's collateral is on offer after 200 ledgers, about 17 minutes, and an order lasts at most an hour.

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

The live sale deploys the same Wasm hash again for each visitor. In [the run of 23 December](evidence/testnet-live-sale-20261223.md), the plain batch [failed in ledger 6394586](https://stellar.expert/explorer/testnet/tx/70e19af26a1ca2ae7919a27658b6ee54c9f89a9a324819b86f32c015fe799f96) and Outro [settled in the next one](https://stellar.expert/explorer/testnet/tx/63db7a6e8abcfa0d2b30d40b3b502e280741d745fc67c8d030b34a02d78e37d1).

## Real, simulated and missing

| Part | State |
| --- | --- |
| Redemption times, market quotes and approval counts | Real, read from mainnet |
| Contract, escrow, size limit, approval check, settlement, refunds | Real, on testnet |
| tBILL and tUSD | Synthetic test assets with real issuer flags |
| The issuer's withdrawal of approval | A real issuer transaction, made by the demo |
| Blend liquidation | Blend's own pool contract. So far on a local ledger only, not on a public network |
| Price feed and backstop figures of that pool | Staged by [a test contract](contracts/stage/src/lib.rs), so that the price can fall on demand |
| Exit simulator at the top of the page | Local arithmetic, no network |
| Users | None yet. No issuer, buyer or pool has agreed to use it |
| Mainnet deployment, finding buyers, price discovery | Missing |
| Audit | None. Do not use this with real funds |

## Test it

| Command | What it proves |
| --- | --- |
| `cd web && npm test` | Pricing, opening hours against all 359 recorded redemptions, input limits, signing checks, mainnet parsing, shipped contract code. 27 tests |
| `bash scripts/demo.sh` | The sale above on the contract in the Soroban test host |
| `bash scripts/check.sh` | Independent price model, formatting, Clippy, 49 contract tests, Wasm build. 10 of the tests liquidate loans in Blend's real pool contract |
| `bash scripts/e2e.sh` | The browser's live sale and its Blend liquidation against the compiled contracts on a local ledger |
| `node tools/redemption_wait.mjs` | Repeats the redemption count from Horizon |
| `node tools/permission_history.mjs` | Repeats the count of withdrawn approvals from Horizon |

The Rust commands need [rustup](https://rustup.rs) and [Stellar CLI 30.0.1](https://github.com/stellar/stellar-cli/releases/tag/v30.0.1). `rust-toolchain.toml` pins the compiler.

[`tools/localnet`](tools/localnet) is a small in-memory ledger that we wrote for the end-to-end test. It runs contract calls in `soroban-env-host`, the same host that validators use, with each transaction's own footprint, instruction limit and signatures. It is a test tool, not a network.

## Where things are

| Path | Contents |
| --- | --- |
| `contracts/exitfloor/src/math.rs` | Pricing: best fill, one-buyer-missing check, search for the safe size |
| `contracts/exitfloor/src/lib.rs` | Entry points and guards |
| `contracts/exitfloor/src/test/` | Story, authorization trees, lifecycle, golden books |
| `contracts/keeper/` · `contracts/flash-seller/` | Liquidation on Blend |
| `web/src/sandbox.mjs` · `liquidation.mjs` | The live sale and the live liquidation |
| `web/src/hours.mjs` | Opening hours of BENJI redemptions |
| `web/src/stellar.mjs` | Testnet client and wallet checks for the order desk |
| [BLUEPRINT.md](BLUEPRINT.md) · [docs/ACCEPTANCE.md](docs/ACCEPTANCE.md) | Contract specification and required tests |
| [AGENTS.md](AGENTS.md) | Conventions and gates for contributors |

## Known limits

- BENJI's prospectus warns that a transfer at a price other than net asset value may have legal implications in certain circumstances. No lawyer and no issuer has reviewed Outro.
- Exactly three buyers, one asset pair per deployment, whole units, and orders of one hour at most.
- The size limit covers the loss of one buyer. If two lose approval, the seller can cancel or let the order expire, and all deposits are returned.
- A deposited bid cannot be changed or withdrawn before the order closes. Buyers earn nothing for waiting.
- The seller's own approval, balance and trustlines can still stop a settlement. Nothing moves in that case.
- A wallet that the issuer approves only for the length of one transaction cannot bid. We saw two such BENJI wallets.
- The order desk works with Varial (formerly Freighter). Its signing code passed tests with a local signer. Signing with the real extension has not been tested.
- A testnet reset removes the recorded contracts and their history. The live runs keep working, because the page brings the contract code and uploads it when the network has lost it.
- Errors from the asset contract share number codes with this contract. Check which contract failed before naming an error.

Apache-2.0 licensed.
