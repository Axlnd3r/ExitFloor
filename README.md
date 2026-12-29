# Outro

**Liquidate a loan against a gated fund, even when the fund is closed.**

Stellar carries [more than $5 billion](https://dorahacks.io/hackathon/stellar-hacks-full-orbit/detail) of tokenized real-world assets. When [RedStone counted in October](https://www.redstone.finance/research/next-phase-rwa-stellar-2026/), about 0.1% of them backed a loan. One reason is the exit. Funds such as Franklin Templeton's BENJI only move between wallets that the issuer has approved, and the issuer [pays out cash only in business hours](https://www.franklintempleton.com/forms-literature/download-preview/9001-P). When a loan goes bad at night, a liquidator without approval cannot take the collateral, and one with approval cannot turn it into cash before the fund opens.

Outro gives a [Blend](https://docs.blend.capital) pool a way out that is ready beforehand. **Before the pool accepts one unit of the fund, the cash to sell it is already locked. Nobody can pull it out before the deadline, and it still covers the pool if any one of the three buyers is lost.** When a loan goes bad, **anyone** can clear it in one transaction that takes the loan over, sells the collateral to those buyers and repays the pool. Whoever sends it needs no cash and no approval.

[Open the app](https://axlnd3r.github.io/ExitFloor/) · [The recorded liquidation](evidence/liquidation-testnet.md) · [The order that waited four days](evidence/outro-liquidation-testnet.md) · [The one used while the fund was closed](evidence/outro-liquidation-2-testnet.md) · [What was checked](EVIDENCE.md)

![The start page: the same bad loan liquidated by Outro, by a liquidator without approval, and through the closed fund](docs/outro.png)

## For judges

| Question | Answer | Confirm it |
| --- | --- | --- |
| Does it work? | A bad loan on Blend's own pool contract was repaid by an account without cash or approval, five seconds after the usual way had failed | [Repaid](https://stellar.expert/explorer/testnet/tx/f4f19cfc5b01e86947027a104753572f3244a3fb10f30086bacc1c4e95373114) · [Failed](https://stellar.expert/explorer/testnet/tx/2855efb701d2e9a4f85c693f3e64e9958ecf0b13aca420e2dc62f8cc8dcc5540) · **Watch the run** in the app |
| Can the way out really wait? | An order that was locked on Thursday cleared a loan that went bad on Sunday night. The accounts that used it did not exist when it was locked. A second order did the same while BENJI was closed | [Locked](https://stellar.expert/explorer/testnet/tx/0374c3d6c6c2e1c1a6f7e7de9b5ff76737bde1dd3bc91f39a1acc83411f979e7) · [Repaid](https://stellar.expert/explorer/testnet/tx/dbebaa2b89ed91e54b6371930acf263ca3ccea5bac51cee337199b8979a8474c), 91 hours later · [Repaid while the fund was closed](https://stellar.expert/explorer/testnet/tx/9fa915af33eb926755c7270de2a8cbb7e397c65afd04945d78717cf017f7e35c) · [the whole story](#one-order-for-the-whole-weekend) |
| Is it new on Stellar? | RedStone's report of October 2026 names a liquidation among pre-approved buyers as what is missing on Stellar. Other projects of this hackathon work on it too. In the two closest, the cash can leave at short notice. Here it cannot, and the pool takes no more than it covers | [Compared with seven other ways](#other-ways-to-do-it) |
| Would anyone need it? | 102 of 359 requests to redeem BENJI had to wait, half of them longer than 13.9 hours | [Every request, read from mainnet](evidence/benji-redemptions-20261223.md) |
| Can others build on it? | 87 contract tests, 35 of them in Blend's published pool contract, and 3 end-to-end tests on a local ledger. CI rebuilds the contracts byte for byte | [CI](https://github.com/Axlnd3r/ExitFloor/actions/workflows/ci.yml) · [Test it](#test-it) |
| What is from the hackathon? | All of it. The first commit is from 15 December 2026 | [History](https://github.com/Axlnd3r/ExitFloor/commits/main) |

## One bad loan, three ways out

Recorded on Stellar testnet on Wednesday, December 23, 2026 at 9:06 PM in New York, with Blend's own pool contract and the first version of ours.

| Way out | Cash to start with | Approval | Result |
| --- | ---: | --- | --- |
| Liquidate directly | 760 tUSD | Missing | [**Failed**](https://stellar.expert/explorer/testnet/tx/2855efb701d2e9a4f85c693f3e64e9958ecf0b13aca420e2dc62f8cc8dcc5540) in ledger 6,410,868. The lender had the cash but may not receive the collateral |
| Redeem the collateral with the fund | 760 tUSD | Needed | **Closed.** By BENJI's [measured hours](evidence/benji-redemptions-20261223.md), a request made then waits 10 h 24 min, until Thursday 7:31 AM |
| **Outro** | **None** | **Not needed** | [**Repaid 752.40 tUSD**](https://stellar.expert/explorer/testnet/tx/f4f19cfc5b01e86947027a104753572f3244a3fb10f30086bacc1c4e95373114) in ledger 6,410,869, five seconds later, although one of its three buyers had lost its approval on the way |

The second row is not a testnet transaction, because there is no real fund on testnet. It applies the hours that we read from 359 real redemptions on mainnet.

**When the fund is open, redeem.** That pays the full value within minutes. Outro is for the other 52% of the hours.

## One order for the whole weekend

In the first version somebody had to line up the buyers after the loan had gone bad. Now the order is there before the loan is. To show it, we locked one on a Thursday and let strangers use it on Monday. The two parts have nothing in common but public facts.

| When (UTC) | What happens | On the ledger |
| --- | --- | --- |
| Thu 24 Dec, 09:41 | Three buyers have paid in 1,562 tUSD. 800 tBILL are locked, before the pool holds any | [Ledger 6,416,325](https://stellar.expert/explorer/testnet/tx/0374c3d6c6c2e1c1a6f7e7de9b5ff76737bde1dd3bc91f39a1acc83411f979e7) |
| 09:41 | Blend's supply cap is set to those 800. Blend refuses to take 801 | [Cap](https://stellar.expert/explorer/testnet/tx/4f3fd9545e9cd82d08d460d7d169b7aaa994c8e0bd258bc61ad0572f2bc7b173) · [refused](https://stellar.expert/explorer/testnet/tx/d46de95981ca437ea9a1822e34d09f8a7ec95022855d178fc0cb776eb4de82b4) |
| 09:42 | A loan of 700 tUSD against 800 tBILL. Then the issuer withdraws buyer A's approval and freezes the redemption desk | [Loan](https://stellar.expert/explorer/testnet/tx/11762a2ce360c2b586a6009b53565ec84715aaee742a1977d7dbec1aebff0a5b) · [buyer A](https://stellar.expert/explorer/testnet/tx/bfd49221076c2a3fedf2928b5f44b364620164f6727d42044a5620003a3d3949) · [desk](https://stellar.expert/explorer/testnet/tx/e06ec3ed5f279a91df46740a0e74ffd03c08dd8578a562d2cfd7d2a3b92db94e) |
| Mon 28 Dec, 04:00 | tBILL falls to 0.97 and the loan goes bad. In New York it is Sunday, 11 PM, and by BENJI's measured hours the fund has been closed since Thursday afternoon | [Announced in advance](https://stellar.expert/explorer/testnet/tx/ddb7a33b9750d17c04992d292ab0378542a8907f54d5a5dd18fdedec2d316365) |
| 05:09 | Two new accounts arrive, look the order up and start Blend's auction | [Auction](https://stellar.expert/explorer/testnet/tx/00b5da20eff690b1c23b038d6016145f01a36e7d616c07e45611a6d8396e30bb) |
| 05:25 | The one with cash but no approval tries the usual way | [Failed](https://stellar.expert/explorer/testnet/tx/c6a96f170ecbd3f905d81cf5b86bb85de57becd05c4d61683c8ccda7d0ddd150) |
| 05:26 | The one without cash repays 490.09 tUSD through Outro, 91 h 45 min after the order was locked. 283 tBILL stay locked for the next loan | [**Repaid**](https://stellar.expert/explorer/testnet/tx/dbebaa2b89ed91e54b6371930acf263ca3ccea5bac51cee337199b8979a8474c) |

What this run does not show: we had planned it for 04:17, while the fund was still closed. GitHub's schedule did not start it, so somebody did at 05:09. By then it was past midnight in New York, and BENJI takes requests again. So we locked a second order, to repeat it at a time when the fund is closed.

### The second order, used while the fund was closed

It has new accounts and a new pool, but the same contract code.

| When (UTC) | What happens | On the ledger |
| --- | --- | --- |
| Mon 28 Dec, 05:38 | 800 tBILL are [locked](evidence/outro-order-2-testnet.md). The loan follows, then the issuer withdraws buyer A's approval and freezes the desk | [Ledger 6,482,535](https://stellar.expert/explorer/testnet/tx/55a6f49a65d5e88ff2903f426c38e6d47fc4e4fa43f037397ba9603c57952c81) |
| 22:05 | tBILL falls to 0.97 and the loan goes bad. By BENJI's measured hours the fund closed five minutes ago, at 5 PM in New York | [Announced in advance](https://stellar.expert/explorer/testnet/tx/7f612f08d6a3224f101df1d63ca466df5c06a9f4ae666969f7ab7aeb5bb328ae) |
| 22:12 | Two new accounts start Blend's auction | [Auction](https://stellar.expert/explorer/testnet/tx/e282d1d2f50a25cc4f7da93e3ce3a000f510d22b43dbd59ae577d368c5afec47) |
| 22:28:06 | The one with cash but no approval tries the usual way | [Failed](https://stellar.expert/explorer/testnet/tx/0525e7112e810bc8045d3a4f726074a04428117855b1e3f74ebe01eae188b597) |
| 22:28:36 | The one without cash repays 490.01 tUSD through Outro. By the measured hours, a request to redeem made then waits 14 h 2 min, until Tuesday 7:31 AM in New York | [**Repaid**](https://stellar.expert/explorer/testnet/tx/9fa915af33eb926755c7270de2a8cbb7e397c65afd04945d78717cf017f7e35c) |

We chose the time so that the fund would be closed. [The run](https://github.com/Axlnd3r/ExitFloor/actions/runs/52241468214) was started by hand at 06:41 UTC, and a timer held it back until 22:11. [The record](evidence/outro-liquidation-2-testnet.md) has every step.

### Is a pool covered?

Anyone can ask the ledger. This asks about the second order:

```sh
cd web && npm ci && node check-order.mjs CCGW7LHHOUKTA6YQWQCYL6N2IKVGRNGDJLF32Z3ZVYWMC6UDJPEJWBZG 1
```

This was the answer on 29 December at 00:52 UTC, after the liquidation:

```
Order   283 tBILL left to sell at 0.97 or better on average, until 2027-01-02 04:38 UTC
Buyers  approved: B and C. Lost: A
Desk    frozen
Pool    holds 281 tBILL and may take up to 800
Code    the same Wasm as in this repository

COVERED. The buyers who are left can take 283 tBILL now, for 271.68. The pool may still take in more than that, so line up a new order.
```

The exit code says the same, so a cron job can raise the alarm. The order ends on 2 January at 04:38 UTC. After that the command says that it is over. Before the loan went bad, the pool held 800 tBILL, and the answer was `COVERED. The buyers who are left can take 800 tBILL now, for 776.00.`

### Contracts

The contracts of the first order, all on Stellar testnet:

| Contract | ID |
| --- | --- |
| Outro order book | [`CABI4LOUXORBNXEQSEWLQQU4J4NBOSD2Z6HMCKECLQUZZYHI2PWZC4TE`](https://stellar.expert/explorer/testnet/contract/CABI4LOUXORBNXEQSEWLQQU4J4NBOSD2Z6HMCKECLQUZZYHI2PWZC4TE) |
| Keeper | [`CBKSSWPCEYHZMNAJQMQ45LVGRZCJDSJKAFD3FUURWXDT7AABL2UHJBXL`](https://stellar.expert/explorer/testnet/contract/CBKSSWPCEYHZMNAJQMQ45LVGRZCJDSJKAFD3FUURWXDT7AABL2UHJBXL) |
| Flash seller | [`CDZ4VRHTCB7464C3JX6VG2N2IHPJYEGBPKOX5U5EBEXAKN25MOGZE3JV`](https://stellar.expert/explorer/testnet/contract/CDZ4VRHTCB7464C3JX6VG2N2IHPJYEGBPKOX5U5EBEXAKN25MOGZE3JV) |
| Blend V2 pool | [`CB4XYQAJSIQOHW5ZTHL6NFLJP4OMBM6ASLBFTV4ZKTG76BZLHUA6UQLR`](https://stellar.expert/explorer/testnet/contract/CB4XYQAJSIQOHW5ZTHL6NFLJP4OMBM6ASLBFTV4ZKTG76BZLHUA6UQLR) |

The records of [the order](evidence/outro-order-testnet.md) and [the liquidation](evidence/outro-liquidation-testnet.md) add the staged price feed and desk, every transaction and the hash of each contract's code. The [second order](evidence/outro-order-2-testnet.md) and [the run of 23 December](evidence/liquidation-testnet.md) have their own contracts.

## How to run

Linux or WSL2 with Node.js 22.12+, npm and Python 3:

```sh
cd web && npm ci && npm start
```

Open <http://127.0.0.1:4178>. No wallet, key, account or environment variable is needed.

- **Watch the run** replays the recorded run in about a minute. Every step links to its transaction.
- **Run it live on testnet** does it again with new accounts: it issues a gated asset, opens a private Blend pool, locks an order, makes a loan, lets it go bad and liquidates it both ways. That takes about 20 minutes, because Blend raises its offer over 200 ledgers.

## How it works

**Before the fund closes.** The operator of a pool opens an order for up to five days and names three buyers. Each deposits cash and a price. The contract finds the largest size that still brings the floor price if any one buyer is gone, and locks it. The pool sets Blend's own supply cap to that size, so that it never takes a unit without a way out.

**When a loan goes bad.** Anyone calls `liquidate`, which does all of this or nothing. The numbers are from the recorded run:

| Step | tBILL | tUSD |
| --- | ---: | ---: |
| 1. Borrow the size to sell from the pool, as a flash loan | +800 | |
| 2. Take over the auctioned share of the loan: its debt and its collateral | +822.68 | up to 760 owed |
| 3. Sell to the buyers who are still approved | -800 | +776 |
| 4. Repay the debt with the buyers' cash | | -752.40 |
| 5. Return the flash loan out of the collateral | -800 | |
| Left for the borrower | **22.68** | |
| Left for the caller | | **23.59** |

Who calls whom, and where the money goes:

```mermaid
sequenceDiagram
    actor Anyone
    participant Keeper
    participant Pool as Blend pool
    participant Seller as Flash seller
    participant Book as Order book with the buyers' cash
    Anyone->>Keeper: liquidate
    Keeper->>Pool: flash loan and requests
    Pool->>Seller: 800 tBILL
    Seller->>Book: sell to the approved buyers
    Book-->>Seller: 776 tUSD
    Seller-->>Keeper: 776 tUSD
    Keeper-->>Pool: 752.40 tUSD repays the debt
    Pool-->>Keeper: 22.68 tBILL left over, for the borrower
    Keeper-->>Anyone: 23.59 tUSD
```

If the pool has a redemption desk, step 3 asks it first and passes what it pays above the buyers' price on to them, because they stood by. A desk that is frozen, empty or too cheap is skipped in the same transaction. What a sale leaves of the locked size stays locked for the next loan.

**What a pool can rely on:**

| Promise | Checked by |
| --- | --- |
| The locked size can be sold without any one buyer, in any number of parts, and never misses the floor on average | A [proof](BLUEPRINT.md#7-pricing-algorithm), and all 320,224 sales that 1,728 small books allow |
| Nobody can withdraw a locked order before its deadline, not even its operator | `nobody_can_withdraw_a_locked_order_not_even_its_operator` |
| A buyer, borrower or desk whose account is frozen, full or deleted blocks nothing | [The tests marked K5](docs/ACCEPTANCE.md#liquidations-on-blend-v2) and an end-to-end run |
| The pool gets the whole debt of the share, or nothing happens | `the_proceeds_must_repay_the_whole_debt` |

There is no admin, upgrade path, fee or price feed in Outro. It asks the asset contract itself whether a buyer is approved, so it follows the issuer's real decision and not a copy of a list. The issuer approves the pool, the keeper and its flash seller once. Blend needs no change: the Wasm we use, `a41fc53d…`, is the one behind [its Fixed V2 pool on mainnet](https://stellar.expert/explorer/public/contract/CAJJZSGMMM3PD7N33TAPHGBUGTB43OC73HVIK2L2G6BNGGGYOSSYBXBD).

### Drive it from your own bot

| Call | Contract | Sent by | What it does |
| --- | --- | --- | --- |
| `open(operator, terms)` | [keeper](contracts/keeper/src/lib.rs) | Operator | Names three buyers, the size, the floor and a deadline of up to five days |
| `fund(key, slot, cap, price, expires_at)` | [order book](contracts/exitfloor/src/lib.rs) | Each buyer | Deposits cash for a bid |
| `arm(nonce, qty)` | keeper | Operator | Locks the size, while all three buyers are still approved |
| `liquidate(caller, nonce, borrower, percent, qty, min_gain, desk)` | keeper | **Anyone** | The transaction above. Fails if the caller's gain is below `min_gain` |
| `expire(key)` · `claim(key, slot)` | order book | Anyone | After the deadline, sends each buyer the rest of its cash |

Interfaces: [keeper](spec/keeper.rs.txt) and [order book](spec/interface.rs.txt). [`web/src/liquidation.mjs`](web/src/liquidation.mjs) is a complete client.

## Who it is for

**A lending pool that wants to accept a gated fund as collateral.** Today almost none does. RedStone's [report](https://www.redstone.finance/research/next-phase-rwa-stellar-2026/) says that a contract cannot redeem BENJI, because redeeming needs an approved US investor, and that what is missing on Stellar is a liquidation among buyers whom the issuer approved in advance. RedStone sells such a product for EVM chains.

The Stellar Development Foundation [expects DeFi protocols](https://stellar.org/blog/ecosystem/stellar-defi-security-standards-and-best-practices) to limit concentration, to show that liquidations work under stress, and to have safeguards that need nobody on call. With Outro the pool's supply cap equals the size that has a way out. That size counts only cash that is already deposited, with the worst buyer gone. Anyone can use the order, and nobody can withdraw it.

We measured how often the fund itself is no way out:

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
| [Overdose](https://github.com/EternalZaeron/overdose) | Liquidates gated collateral on Blend against a redemption desk that pays the full value less a fee | The desk stands in for the issuer's redemption. For BENJI that is the part that closes. Outro asks such a desk first and has buyers behind it |
| [Standby](https://github.com/successaje/standby) | Also clears Blend auctions with the cash of approved providers. It takes up to eight of them, can pay them a fee for waiting, and needs no new order every few days | A provider can leave with 401 ledgers' notice, about 33 minutes. Outro's buyers are bound until the deadline, and the pool's cap equals what they cover |
| [Curb](https://github.com/0xdopewilly/curb) | A shared USDC pool buys fund shares near the fund's price at any hour, also from holders without a loan | Its lenders may withdraw free USDC at any time, so nothing promises that the cash is there when a loan goes bad |
| RedStone Settle | Auctions among approved liquidity providers | Runs on EVM chains, not on Stellar |

Standby, Curb and Overdose are projects of the same hackathon and may have changed. We read their repositories on 28 December 2026 and did not test them.

## Real, simulated and missing

| Part | State |
| --- | --- |
| Liquidation, buyers' escrow, approval checks, both compared transactions, the two orders that waited | Real, on Stellar testnet |
| Blend | Its own published V2 pool contract, in a private pool |
| Redemption hours and waits | Real, read from mainnet |
| tBILL and tUSD | Test assets with real issuer flags |
| The issuer withdrawing an approval, and all other roles | Real transactions, all made by the demo |
| Price feed and backstop figures of the pool, redemption desk | Staged by [a test contract](contracts/stage/src/lib.rs), so that the price can fall on demand and the desk can fail |
| Users | None yet. No issuer, buyer or pool has agreed to use it |
| Mainnet deployment, finding buyers, price discovery | Missing |
| Audit | None. Do not use this with real funds |

## Test it

| Command | What it proves |
| --- | --- |
| `bash scripts/check.sh` | Independent price model, formatting, Clippy, 87 contract tests, Wasm build. 35 of the tests run Blend's real pool contract |
| `bash scripts/e2e.sh` | The whole story against the compiled contracts on a local ledger: lock, wait three days, fail the direct way, liquidate, return every deposit |
| `cd web && npm test` | The records add up and used the contract code they name. Pricing, opening hours against all 359 recorded redemptions, network handling |
| `node tools/redemption_wait.mjs` | Repeats the redemption count from mainnet |

The Rust commands need [rustup](https://rustup.rs) and [Stellar CLI 30.0.1](https://github.com/stellar/stellar-cli/releases/tag/v30.0.1). `rust-toolchain.toml` pins the compiler. CI rebuilds the contracts and compares them byte for byte with the ones the site ships.

[`tools/localnet`](tools/localnet) is a small in-memory ledger that we wrote for the end-to-end test. It runs contract calls in `soroban-env-host`, the host that validators use. It is a test tool, not a network.

| Path | Contents |
| --- | --- |
| `contracts/keeper/` · `contracts/flash-seller/` | The liquidation. Two contracts, because Soroban does not let one be called again while it is running |
| `contracts/exitfloor/` | The buyers' order book: deposits, safe size, approval check, settlement, refunds |
| `web/src/liquidation.mjs` · `web/check-order.mjs` | Both sides of the run, step by step · the check for pool operators |
| [BLUEPRINT.md](BLUEPRINT.md) · [docs/ACCEPTANCE.md](docs/ACCEPTANCE.md) · [AGENTS.md](AGENTS.md) | Specification with proofs · every scenario with its test · conventions for contributors |

Outro was called ExitFloor until 23 December 2026. The contract code and earlier records keep that name.

## Known limits

- Buyers still have to be found, and the issuer must approve them. Outro settles with them. It does not search for them.
- **Buyers have no reason to do this unpaid.** Their cash is tied up until the deadline, they must buy at their price however far the fund falls, and on a quiet weekend they earn nothing. That is a put option for free. A real pool would have to pay a premium for it, and Outro cannot collect or pay one yet. This is its biggest open question.
- The contract tells buyers apart by address only. If one owner stands behind two of them, losing that owner means losing two buyers, and the promise does not hold. The operator has to know who they are.
- One lost buyer is always covered. If two are lost, the desk or the last buyer may still help, at the floor or better, but that is not promised.
- The floor is an average over all sales of an order. A later sale can bring less than an earlier one.
- The issuer has to approve three contracts and can stop everything by withdrawing that. The issuer of the payment asset can freeze the deposits. No issuer has reviewed Outro, and no lawyer has. BENJI's prospectus warns that a transfer at a price other than net asset value may have legal implications in certain circumstances.
- Somebody still has to call, or run a bot. From the 200th ledger of an auction Blend forgives a part of the debt with every ledger, as in all its auctions.
- Blend delays a change of the cap in a live pool by seven days, so a pool sets the cap once and renews the order. It makes no flash loans while a pool is on ice. We have not tested Blend V2.1.
- Exactly three buyers per order, whole units, one asset pair per deployment.
- A testnet reset removes the recorded transactions. The live run keeps working, because the page brings the contract code along.

Apache-2.0 licensed.
