# One bad loan, three ways out

Stellar testnet, 2026-12-24 01:48 UTC, 19 minutes. Written by `web/record-liquidation.mjs`, which runs the same code as the site. Every account was created for this run.

A loan of 950 tUSD against 1,070 tBILL goes bad on Blend. tBILL is a test asset that, like BENJI, only moves between wallets its issuer has approved.

| Way out | What happened |
| --- | --- |
| A liquidator with cash but no approval | **Failed** in ledger 6410868: [the transaction](https://stellar.expert/explorer/testnet/tx/2855efb701d2e9a4f85c693f3e64e9958ecf0b13aca420e2dc62f8cc8dcc5540). It may not receive the collateral |
| Redeem the collateral with the issuer | **Closed.** It was Wednesday 9:06 PM in New York. By BENJI's measured hours, a request made then waits 10 h 24 min, until Thursday 7:31 AM. Not a testnet step, see [the measurement](benji-redemptions-20261223.md) |
| Outro | **Repaid** in ledger 6410869: [the transaction](https://stellar.expert/explorer/testnet/tx/f4f19cfc5b01e86947027a104753572f3244a3fb10f30086bacc1c4e95373114). The liquidator had no cash and no approval, and buyer A had lost its approval on the way |

In that one transaction two buyers paid 776.00 tUSD for 800 tBILL and Blend got 752.400535 tUSD back. The liquidator kept 23.599465 tUSD, and the borrower got 22.680521 tBILL back.

| Contract | Address |
| --- | --- |
| Blend V2 pool | [`CA6T4N5KLLJUCSJBBBGCCIWH4LJ7ZSOK44LSTZ6XMFAZSHTEEZF2KH4K`](https://stellar.expert/explorer/testnet/contract/CA6T4N5KLLJUCSJBBBGCCIWH4LJ7ZSOK44LSTZ6XMFAZSHTEEZF2KH4K) |
| Keeper | [`CCOQ4JT4PHYUGULRRDC7YIDLL2MRB6NAGR4SSYYJAKXXO6PLICPCGVDM`](https://stellar.expert/explorer/testnet/contract/CCOQ4JT4PHYUGULRRDC7YIDLL2MRB6NAGR4SSYYJAKXXO6PLICPCGVDM) |
| Flash seller | [`CBAJJLDECKSGURH2F6N7QKEVQDF2T6ZYS53HILBBUIWKS6556UXRVKAG`](https://stellar.expert/explorer/testnet/contract/CBAJJLDECKSGURH2F6N7QKEVQDF2T6ZYS53HILBBUIWKS6556UXRVKAG) |
| Outro | [`CA2F65RF5KPR2GFOY5QVIRBC3NDMADGE4VPUEW5PLCTRKEWA7HGYOSAT`](https://stellar.expert/explorer/testnet/contract/CA2F65RF5KPR2GFOY5QVIRBC3NDMADGE4VPUEW5PLCTRKEWA7HGYOSAT) |

| Wasm | SHA-256 |
| --- | --- |
| exitfloor | `3f754d4bcbfad697c4b39ab7aa12aad4cb07210a62de60500b2087e9210e30d2` |
| keeper | `67e1fa8bb4e33d047b8fa4bf57e58b5ec849d5a751f763fa386d6d3c24537d12` |
| seller | `318ee7fe4f7a8c010f219457dc7129330d5040a70f1f39253c33a03ba49233ef` |
| stage | `39202f2a31a0a9b685ce62127c6ec035c1d985e8c2739a053b719c24835e8225` |
| pool | `a41fc53d6753b6c04eb15b021c55052366a4c8e0e21bc72700f461264ec1350e` |

The pool's Wasm is Blend's own. The price feed and the pool's backstop figures come from `contracts/stage`, so that the price can fall from 1.00 to 0.97 on demand.

| Step | Result | Ledger | Transaction |
| --- | --- | ---: | --- |
| Create throwaway accounts | Done. Friendbot paid the fees. Eight new accounts, keys held only here. |  | By Friendbot |
| Issue a gated asset | Done. The borrower and three buyers may hold tBILL. The lender and the liquidator may not. | 6410649 | [`82cb88cde248…`](https://stellar.expert/explorer/testnet/tx/82cb88cde24897ba1bb2a4f65ba41dd3ae351c875b5f24a842da5f3f12e8d32f) |
| Check that the contracts are on the network | Done. All five were there already. |  | Nothing sent |
| Open a private Blend V2 pool | Done. The same Wasm as Blend’s Fixed V2 pool on mainnet. The price feed is ours, so that the price can fall. | 6410657 | [`81f8173bb50a…`](https://stellar.expert/explorer/testnet/tx/81f8173bb50a7776e8e860965479910f1474d40d8e5df7b9283b9108f0330143) |
| Deploy the keeper and its flash seller | Done. Neither holds any tokens between transactions. | 6410659 | [`a9edf7ce3160…`](https://stellar.expert/explorer/testnet/tx/a9edf7ce3160dad7a078f75efd90cbdc1d88d5ebb476de33f874f4c65632948d) |
| Issuer approves the pool and the two contracts | Done. Once per pool. No liquidator needs an approval of its own. | 6410662 | [`15518fa864df…`](https://stellar.expert/explorer/testnet/tx/15518fa864df74480c3ad2f71a9a63153170ca09a4e7aa7c57e849150d020207) |
| Borrow 950 tUSD against 1,070 tBILL | Done. A healthy loan at a price of 1.00. | 6410664 | [`4666c5272b12…`](https://stellar.expert/explorer/testnet/tx/4666c5272b12e21d5497bc2ef2604d93b20f732c267fcaa70ad5d24f4d81beca) |
| The price of tBILL falls to 0.97 | Done. The loan is now under Blend’s safety limit. | 6410665 | [`7a956475cbf4…`](https://stellar.expert/explorer/testnet/tx/7a956475cbf48cadb461624c0f46e2030b2872b709e8c91737d3d79750112963) |
| Start Blend’s liquidation auction | Done. 80% of the loan is for sale. The share of collateral on offer grows with each ledger. | 6410666 | [`5800b7793e7d…`](https://stellar.expert/explorer/testnet/tx/5800b7793e7dca48add9595a2d303cf0c6add21509caee5e16c44b39959ddb21) |
| Line up buyers at 0.97 tUSD or better | Done. An Outro order. The liquidator has no cash and no approval for tBILL. | 6410667 | [`e1effbf55d2b…`](https://stellar.expert/explorer/testnet/tx/e1effbf55d2b66d1e4eed8bf30e8af71e2d61f03813fb17c7a31a0da26802228) |
| Three approved buyers deposit cash | Done. A 600 at 0.99, B 400 at 0.98, C 600 at 0.96. | 6410670 | [`4238305bf1a3…`](https://stellar.expert/explorer/testnet/tx/4238305bf1a3992ed84c08b6c669e91efc23000df4dfd307cfb529df1a4e78e4) |
| Lock 800 tBILL before the liquidator owns any | Done. A flash loan shows Outro the collateral. The sale now survives losing any one buyer. | 6410671 | [`9b7263db0bf8…`](https://stellar.expert/explorer/testnet/tx/9b7263db0bf859458c584e825e49903fa168cf29a148051538352ea36e6dc16b) |
| Issuer withdraws buyer A’s approval | Done. A can no longer receive tBILL. | 6410672 | [`7d6d97f86065…`](https://stellar.expert/explorer/testnet/tx/7d6d97f8606503e9e849303ec572043a2a6ba55be928616f68999564ed888af5) |
| Wait until Blend offers all of the collateral | Done. All of it is on offer. |  | Nothing sent |
| The lender tries first, with its own cash | Refused. It can pay the 760 tUSD, but the issuer has not approved it to hold tBILL. The transaction fails. The same call with an approved receiver passes. | 6410868 | [`2855efb701d2…`](https://stellar.expert/explorer/testnet/tx/2855efb701d2e9a4f85c693f3e64e9958ecf0b13aca420e2dc62f8cc8dcc5540) |
| Liquidate, sell and repay in one transaction | Done. Buyers paid 776.00 tUSD. Blend got 752.400535 back. | 6410869 | [`f4f19cfc5b01…`](https://stellar.expert/explorer/testnet/tx/f4f19cfc5b01e86947027a104753572f3244a3fb10f30086bacc1c4e95373114) |
| Buyers take back unused cash | Done. A 594.00, C 192.00 tUSD. | 6410871 | [`ee1691aa19b2…`](https://stellar.expert/explorer/testnet/tx/ee1691aa19b2933e76b7231d240250f06ea05b677aded8158ed6e0b819388821) |

A step with several transactions shows the ledger of its last one, and its link may lead to an earlier one. After the run the script read the balances back: the keeper, the flash seller and Outro held nothing, and the keeper had no position left in the pool.
