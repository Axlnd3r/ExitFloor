# One bad loan, three ways out

Stellar testnet, Monday, December 28, 22:28 UTC, 16 h 50 min after the order was [locked](outro-order-2-testnet.md). Written by `web/record.mjs liquidate` with accounts that did not exist when the order was made.

| Way out | What happened |
| --- | --- |
| A liquidator with cash but no approval | **Failed** in ledger 6494645: [the transaction](https://stellar.expert/explorer/testnet/tx/0525e7112e810bc8045d3a4f726074a04428117855b1e3f74ebe01eae188b597). It may not receive the collateral |
| Redeem the collateral with the issuer | **Closed.** It was Monday 5:28 PM in New York. By BENJI's measured hours, a request made then waits 14 h 2 min, until Tuesday 7:31 AM. Not a testnet step, see [the measurement](benji-redemptions-20261223.md) |
| Outro | **Repaid** in ledger 6494651: [the transaction](https://stellar.expert/explorer/testnet/tx/9fa915af33eb926755c7270de2a8cbb7e397c65afd04945d78717cf017f7e35c). The caller had no cash, no approval and no part in the order |

The issuer had frozen the desk and one of the three buyers by then. The other two paid 504.32 tUSD for 517 tBILL. Blend got 490.0176374 tUSD back, the caller kept 14.3023626 tUSD, and 2.822576 tBILL went back to the borrower. 283 tBILL of the size stay locked for the next loan.

| Contract | Address |
| --- | --- |
| Blend V2 pool | [`CCJR2DVGH7ETBAPOV2XBGPTQVMMGCODVRSYR52H45D6QLSIQGHOMVI42`](https://stellar.expert/explorer/testnet/contract/CCJR2DVGH7ETBAPOV2XBGPTQVMMGCODVRSYR52H45D6QLSIQGHOMVI42) |
| Keeper | [`CCGW7LHHOUKTA6YQWQCYL6N2IKVGRNGDJLF32Z3ZVYWMC6UDJPEJWBZG`](https://stellar.expert/explorer/testnet/contract/CCGW7LHHOUKTA6YQWQCYL6N2IKVGRNGDJLF32Z3ZVYWMC6UDJPEJWBZG) |
| Flash seller | [`CDYMZTE2Z65NMWIJ7NSPJ237JAYYC7FEMYOGXBBMDCIJJPJWGTSMCAAU`](https://stellar.expert/explorer/testnet/contract/CDYMZTE2Z65NMWIJ7NSPJ237JAYYC7FEMYOGXBBMDCIJJPJWGTSMCAAU) |
| Outro order book | [`CAW62C3YN6LPFAMED4YGQV6UCAXH7NOME3ODVHVMWUDE47UYLEGHJ62K`](https://stellar.expert/explorer/testnet/contract/CAW62C3YN6LPFAMED4YGQV6UCAXH7NOME3ODVHVMWUDE47UYLEGHJ62K) |
| Redemption desk (stand-in) | [`CBQSVEAAJSJ3BEY3MVRDWAYDNXSNN2G7Z6HFN5QZLBRCNVZMUPOWHEB3`](https://stellar.expert/explorer/testnet/contract/CBQSVEAAJSJ3BEY3MVRDWAYDNXSNN2G7Z6HFN5QZLBRCNVZMUPOWHEB3) |
| Price feed (staged) | [`CBU4CMQ5TUZJHOWRTR66P4GSIIYOLAH7Y2MNRAICN5ATWRURDJVLWAKA`](https://stellar.expert/explorer/testnet/contract/CBU4CMQ5TUZJHOWRTR66P4GSIIYOLAH7Y2MNRAICN5ATWRURDJVLWAKA) |

| Step | Result | Ledger | Transaction |
| --- | --- | ---: | --- |
| Create throwaway accounts | Done. Friendbot paid the fees. 2 new accounts, and no key is stored. |  | By Friendbot |
| Two accounts that had no part in this arrive | Done. One has 1,000 tUSD, the other has nothing. The issuer has approved neither. | 6494453 | [`ea714700dd11…`](https://stellar.expert/explorer/testnet/tx/ea714700dd1198b6de395137babeee64445091aa7b816f6a913be3c6aed51e70) |
| Look the order up | Done. 800 tBILL are locked. The issuer no longer approves buyer A and the desk. |  | Nothing sent |
| Start Blend’s liquidation auction | Done. 70% of the loan is for sale, 490.00 tUSD of debt. The collateral on offer grows with each ledger. | 6494454 | [`e282d1d2f50a…`](https://stellar.expert/explorer/testnet/tx/e282d1d2f50a25cc4f7da93e3ce3a000f510d22b43dbd59ae577d368c5afec47) |
| Wait until Blend offers enough of the collateral | Done. 94% on offer. |  | Nothing sent |
| The one with cash tries to liquidate directly | Refused, as intended. It can pay the debt, but it may not receive tBILL. The transaction fails. The same call with an approved receiver passes. | 6494645 | [`0525e7112e81…`](https://stellar.expert/explorer/testnet/tx/0525e7112e810bc8045d3a4f726074a04428117855b1e3f74ebe01eae188b597) |
| The one without cash liquidates through Outro | Done. The buyers who are left paid 504.32 tUSD for 517 tBILL. Blend got 490.01 back. | 6494651 | [`9fa915af33eb…`](https://stellar.expert/explorer/testnet/tx/9fa915af33eb926755c7270de2a8cbb7e397c65afd04945d78717cf017f7e35c) |

A step with several transactions shows the ledger of its last one, and its link may lead to an earlier one. After the run the script read the balances back: the keeper and the flash seller held nothing, the keeper had no position in the pool, and Outro held exactly the deposits that are still open.
