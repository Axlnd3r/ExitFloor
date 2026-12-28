# One bad loan, three ways out

Stellar testnet, Monday, December 28, 05:26 UTC, 91 h 45 min after the order was [locked](outro-order-testnet.md). Written by `web/record.mjs liquidate` with accounts that did not exist when the order was made.

| Way out | What happened |
| --- | --- |
| A liquidator with cash but no approval | **Failed** in ledger 6482377: [the transaction](https://stellar.expert/explorer/testnet/tx/c6a96f170ecbd3f905d81cf5b86bb85de57becd05c4d61683c8ccda7d0ddd150). It may not receive the collateral |
| Redeem the collateral with the issuer | Open at that moment. The better way while it lasts. Not a testnet step, see [the measurement](benji-redemptions-20261223.md) |
| Outro | **Repaid** in ledger 6482383: [the transaction](https://stellar.expert/explorer/testnet/tx/dbebaa2b89ed91e54b6371930acf263ca3ccea5bac51cee337199b8979a8474c). The caller had no cash, no approval and no part in the order |

The issuer had frozen the desk and one of the three buyers by then. The other two paid 504.32 tUSD for 517 tBILL. Blend got 490.0962136 tUSD back, the caller kept 14.2237864 tUSD, and 2.9059152 tBILL went back to the borrower. 283 tBILL of the size stay locked for the next loan.

| Contract | Address |
| --- | --- |
| Blend V2 pool | [`CB4XYQAJSIQOHW5ZTHL6NFLJP4OMBM6ASLBFTV4ZKTG76BZLHUA6UQLR`](https://stellar.expert/explorer/testnet/contract/CB4XYQAJSIQOHW5ZTHL6NFLJP4OMBM6ASLBFTV4ZKTG76BZLHUA6UQLR) |
| Keeper | [`CBKSSWPCEYHZMNAJQMQ45LVGRZCJDSJKAFD3FUURWXDT7AABL2UHJBXL`](https://stellar.expert/explorer/testnet/contract/CBKSSWPCEYHZMNAJQMQ45LVGRZCJDSJKAFD3FUURWXDT7AABL2UHJBXL) |
| Flash seller | [`CDZ4VRHTCB7464C3JX6VG2N2IHPJYEGBPKOX5U5EBEXAKN25MOGZE3JV`](https://stellar.expert/explorer/testnet/contract/CDZ4VRHTCB7464C3JX6VG2N2IHPJYEGBPKOX5U5EBEXAKN25MOGZE3JV) |
| Outro order book | [`CABI4LOUXORBNXEQSEWLQQU4J4NBOSD2Z6HMCKECLQUZZYHI2PWZC4TE`](https://stellar.expert/explorer/testnet/contract/CABI4LOUXORBNXEQSEWLQQU4J4NBOSD2Z6HMCKECLQUZZYHI2PWZC4TE) |
| Redemption desk (stand-in) | [`CBEMHUQPEIWWRAIK4L753A4ZZMMPBGATJ4J2MXQ4JFUVJQI5FIQ4YNDE`](https://stellar.expert/explorer/testnet/contract/CBEMHUQPEIWWRAIK4L753A4ZZMMPBGATJ4J2MXQ4JFUVJQI5FIQ4YNDE) |
| Price feed (staged) | [`CCZ3NTXUDHHMAMHKZFMVAH34UGAJGHKYRRQMZ5NWFSAURDOMB6N7SZP3`](https://stellar.expert/explorer/testnet/contract/CCZ3NTXUDHHMAMHKZFMVAH34UGAJGHKYRRQMZ5NWFSAURDOMB6N7SZP3) |

| Step | Result | Ledger | Transaction |
| --- | --- | ---: | --- |
| Create throwaway accounts | Done. Friendbot paid the fees. 2 new accounts, and no key is stored. |  | By Friendbot |
| Two accounts that had no part in this arrive | Done. One has 1,000 tUSD, the other has nothing. The issuer has approved neither. | 6482185 | [`e7e4bce5c7f9…`](https://stellar.expert/explorer/testnet/tx/e7e4bce5c7f95f6674a14f6d40e34f549a8a9c3336467384896a187209adde51) |
| Look the order up | Done. 800 tBILL are locked. The issuer no longer approves buyer A and the desk. |  | Nothing sent |
| Start Blend’s liquidation auction | Done. 70% of the loan is for sale, 490.00 tUSD of debt. The collateral on offer grows with each ledger. | 6482186 | [`00b5da20eff6…`](https://stellar.expert/explorer/testnet/tx/00b5da20eff690b1c23b038d6016145f01a36e7d616c07e45611a6d8396e30bb) |
| Wait until Blend offers enough of the collateral | Done. 94% on offer. |  | Nothing sent |
| The one with cash tries to liquidate directly | Refused, as intended. It can pay the debt, but it may not receive tBILL. The transaction fails. The same call with an approved receiver passes. | 6482377 | [`c6a96f170ecb…`](https://stellar.expert/explorer/testnet/tx/c6a96f170ecbd3f905d81cf5b86bb85de57becd05c4d61683c8ccda7d0ddd150) |
| The one without cash liquidates through Outro | Done. The buyers who are left paid 504.32 tUSD for 517 tBILL. Blend got 490.09 back. | 6482383 | [`dbebaa2b89ed…`](https://stellar.expert/explorer/testnet/tx/dbebaa2b89ed91e54b6371930acf263ca3ccea5bac51cee337199b8979a8474c) |

A step with several transactions shows the ledger of its last one, and its link may lead to an earlier one. After the run the script read the balances back: the keeper and the flash seller held nothing, the keeper had no position in the pool, and Outro held exactly the deposits that are still open.
