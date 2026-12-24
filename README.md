# Outro

**Liquidate a loan against a gated fund, even when the fund is closed.**

Tokenized funds such as Franklin Templeton's BENJI only move between wallets that the issuer has approved, and the issuer [pays out cash only in business hours](https://www.franklintempleton.com/forms-literature/download-preview/9001-P). That makes them poor collateral. When a loan goes bad at night, a liquidator without approval cannot take the collateral, and one with approval cannot turn it into cash before the fund opens.

Outro closes that gap on [Blend](https://docs.blend.capital). One transaction takes over the bad loan, sells the collateral to buyers who are already approved, and repays the pool with their cash. Whoever sends it needs no cash and no approval.

[Open the app](https://axlnd3r.github.io/ExitFloor/) · [The recorded run](evidence/liquidation-testnet.md) · [What was checked](EVIDENCE.md)

![The start page: the same bad loan liquidated by Outro, by a liquidator without approval, and through the closed fund](docs/outro.png)

## One bad loan, three ways out

Recorded on Stellar testnet on Wednesday, December 23, 2026 at 9:06 PM in New York, with Blend's own pool contract.

| Way out | Cash to start with | Approval | Result |
| --- | ---: | --- | --- |
| Liquidate directly | 760 tUSD | Missing | [**Failed**](https://stellar.expert/explorer/testnet/tx/2855efb701d2e9a4f85c693f3e64e9958ecf0b13aca420e2dc62f8cc8dcc5540) in ledger 6,410,868. The lender had the cash but may not receive the collateral |
| Redeem the collateral with the fund | 760 tUSD | Needed | **Closed.** By BENJI's [measured hours](evidence/benji-redemptions-20261223.md), a request made then waits 10 h 24 min, until Thursday 7:31 AM |
| **Outro** | **None** | **Not needed** | [**Repaid 752.40 tUSD**](https://stellar.expert/explorer/testnet/tx/f4f19cfc5b01e86947027a104753572f3244a3fb10f30086bacc1c4e95373114) in ledger 6,410,869, five seconds later, although one of its three buyers had lost its approval on the way |

The second row is not a testnet transaction, because there is no real fund on testnet. It applies the hours that we read from 359 real redemptions on mainnet.

**When the fund is open, redeem.** That pays the full value within minutes. Outro is for the other 52% of the hours.

## Run it

Linux or WSL2 with Node.js 22.12+, npm and Python 3:

```sh
cd web && npm ci && npm start
```

Open <http://127.0.0.1:4178>. No wallet, key or account is needed.

- **Watch the run** replays the recorded run in about a minute. Every step links to its transaction.
- **Run it live on testnet** does it again with new accounts: it issues a gated asset, opens a private Blend pool, makes a loan, lets the price fall and liquidates it both ways. That takes about 20 minutes, because Blend raises its offer over 200 ledgers.

## How it works

One transaction, `liquidate`, does all of this or nothing:

| Step | tBILL | tUSD |
| --- | ---: | ---: |
| 1. Borrow the size to sell from the pool, as a flash loan | +800 | |
| 2. Take over the auctioned share of the loan: its debt and its collateral | +822.68 | up to 760 owed |
| 3. Sell to the buyers who are still approved | -800 | +776 |
| 4. Repay the debt with the buyers' cash | | -752.40 |
| 5. Return the flash loan out of the collateral | -800 | |
| Left for the borrower | **22.68** | |
| Left for the liquidator | | **23.59** |

Blend lowers the debt a little with each ledger after the 200th, so the liquidator's share depends on the moment.

- **The fund's issuer** approves three contracts once: the pool, the keeper and its flash seller. Its token still refuses every other wallet it has not approved.
- **Three approved buyers** deposit cash beforehand and name a price. The contract locks a size that still meets the floor price if any one of them loses approval. Unused cash goes back.
- **The liquidator** can be anyone, a person or a bot. The contracts do not let it sell below the floor or keep the collateral.
- **Blend** needs no change. The Wasm we use, `a41fc53d…`, is the one behind [its Fixed V2 pool on mainnet](https://stellar.expert/explorer/public/contract/CAJJZSGMMM3PD7N33TAPHGBUGTB43OC73HVIK2L2G6BNGGGYOSSYBXBD).

There is no admin, upgrade path, fee or price feed in Outro. It asks the asset contract itself whether a buyer is approved, so it follows the issuer's real decision and not a copy of a list.

### Drive it from your own bot

| Call | Contract | Sent by | What it does |
| --- | --- | --- | --- |
| `open(operator, terms)` | [keeper](contracts/keeper/src/lib.rs) | Liquidator | Names three buyers, the size, the floor and a deadline of up to one hour |
| `fund(key, slot, cap, price, expires_at)` | [order book](contracts/exitfloor/src/lib.rs) | Each buyer | Deposits cash for a bid |
| `arm(nonce, qty)` | keeper | Liquidator | Locks the size, while all three buyers are still approved |
| `liquidate(nonce, borrower, percent, min_gain, surplus_to)` | keeper | Liquidator | The transaction above. Fails if the gain is below `min_gain` |
| `cancel(nonce)` | keeper | Liquidator | Frees the buyers if someone else was faster |

[`web/src/liquidation.mjs`](web/src/liquidation.mjs) is a complete client for these calls in about 300 lines.

## Who it is for

**A lending pool that wants to accept a gated fund as collateral.** Today almost none does. RedStone's [report of October 2026](https://www.redstone.finance/research/next-phase-rwa-stellar-2026/) counts about 0.1% of the tokenized assets on Stellar as loan collateral. It also says that a contract cannot redeem BENJI, because redeeming needs an approved US investor, and that what is missing on Stellar is a liquidation among buyers whom the issuer approved in advance. RedStone sells such a product for EVM chains.

We measured the other half of the problem, the closing hours:

![Every BENJI redemption request from 25 August to 23 December 2026 by weekday and hour in New York. Requests before 5 PM on weekdays settled within minutes, except on holidays. All others had to wait.](docs/benji-redemptions.png)

| BENJI on mainnet, 25 August to 23 December 2026 | |
| --- | ---: |
| Redemption requests that had to wait | 102 of 359 |
| Median wait | 13.9 hours |
| Longest wait | 92 hours |
| Weekend requests that settled at once | 0 of 33 |
| Share of all hours in which a request would have had to wait | 52% |

[Method, limits and all 359 pairs of times](evidence/benji-redemptions-20261223.md). A test replays every case against the rule that the page uses.

## Other ways to do it

| Alternative | When it is better | Why it does not cover this case |
| --- | --- | --- |
| Redeem with the fund | Whenever it is open | Closed 52% of the time |
| An approved liquidator with its own cash | It can wait for the fund to open | Someone has to hold both the approval and the cash at 2 AM |
| Offers on Stellar's own exchange | A person sells an asset that has bids. A [path payment](https://developers.stellar.org/docs/build/guides/transactions/path-payments) can also enforce a minimum amount | A Soroban contract cannot reach that exchange, and nobody bids for BENJI there |
| [Overdose](https://github.com/EternalZaeron/overdose) | Liquidates gated collateral on Blend against a redemption desk that pays the full value less a fee | The desk stands in for the issuer's redemption. For BENJI that is the part that closes |
| RedStone Settle | Auctions among approved liquidity providers | Runs on EVM chains, not on Stellar |

## Real, simulated and missing

| Part | State |
| --- | --- |
| Liquidation, buyers' escrow, approval checks, both compared transactions | Real, on Stellar testnet |
| Blend | Its own published V2 pool contract, in a private pool |
| Redemption hours and waits | Real, read from mainnet |
| tBILL and tUSD | Test assets with real issuer flags |
| The issuer withdrawing an approval, and all other roles | Real transactions, all made by the demo |
| Price feed and backstop figures of the pool | Staged by [a test contract](contracts/stage/src/lib.rs), so that the price can fall on demand |
| Users | None yet. No issuer, buyer or pool has agreed to use it |
| Mainnet deployment, finding buyers, price discovery | Missing |
| Audit | None. Do not use this with real funds |

## Test it

| Command | What it proves |
| --- | --- |
| `cd web && npm test` | The recorded run adds up and used the contract code in this repository. Pricing, opening hours against all 359 recorded redemptions, network handling |
| `bash scripts/check.sh` | Independent price model, formatting, Clippy, 49 contract tests, Wasm build. 10 of the tests liquidate loans in Blend's real pool contract |
| `bash scripts/e2e.sh` | The whole run against the compiled contracts on a local ledger, including the failed direct liquidation |
| `node tools/redemption_wait.mjs` | Repeats the redemption count from mainnet |

The Rust commands need [rustup](https://rustup.rs) and [Stellar CLI 30.0.1](https://github.com/stellar/stellar-cli/releases/tag/v30.0.1). `rust-toolchain.toml` pins the compiler. CI rebuilds the contracts and compares them byte for byte with the ones the site ships.

[`tools/localnet`](tools/localnet) is a small in-memory ledger that we wrote for the end-to-end test. It runs contract calls in `soroban-env-host`, the host that validators use. It is a test tool, not a network.

| Path | Contents |
| --- | --- |
| `contracts/keeper/` · `contracts/flash-seller/` | The liquidation. Two contracts, because Soroban does not let one be called again while it is running |
| `contracts/exitfloor/` | The buyers' order book: deposits, safe size, approval check, settlement, refunds |
| `web/src/liquidation.mjs` | The run, step by step |
| `web/src/hours.mjs` | Opening hours of BENJI redemptions |
| [BLUEPRINT.md](BLUEPRINT.md) · [docs/ACCEPTANCE.md](docs/ACCEPTANCE.md) | Specification of the order book and its required tests |
| [AGENTS.md](AGENTS.md) | Conventions and gates for contributors |

Outro was called ExitFloor until 23 December 2026. The contract code and earlier records keep that name, so the code can still be matched with its published hash. The order book was [first used on testnet](evidence/testnet-20261215075822.md) on 15 December for a plain sale.

## Known limits

- Buyers still have to be found, and they must be approved by the issuer. Outro settles with them. It does not search for them.
- The issuer has to approve three contracts. No issuer has reviewed Outro, and no lawyer has. BENJI's prospectus warns that a transfer at a price other than net asset value may have legal implications in certain circumstances.
- Exactly three buyers per order, whole units, one asset pair per deployment and one hour at most. All of Blend's collateral is on offer after about 17 minutes, so the hour is enough for one auction.
- The locked size survives the loss of one buyer. If two lose approval, the order can be cancelled and every deposit goes back.
- A deposit cannot be withdrawn before the order closes. Buyers earn nothing for waiting.
- The pool must be active. Blend stops flash loans when it is on ice. We have not tested Blend V2.1.
- A testnet reset removes the recorded transactions. The live run keeps working, because the page brings the contract code along.

Apache-2.0 licensed.
