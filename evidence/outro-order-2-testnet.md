# An order that waits

Stellar testnet. Locked on Monday, December 28, 05:38 UTC, open until Saturday, January 2, 04:38 UTC. Written by `web/record.mjs lock`. Every account was created for this run, and its keys are gone.

Until then anyone can sell up to 800 tBILL through it to clear a bad loan of this pool, and nobody can withdraw it, not even the operator who opened it. Three buyers deposited cash before the pool held any collateral, and the pool may not take more than the 800 tBILL that are proven to have a way out. The price feed was told in advance to let tBILL fall from 1.00 to 0.97 on Monday, December 28, 22:05 UTC, which makes the loan go bad.

| Contract | Address |
| --- | --- |
| Blend V2 pool | [`CCJR2DVGH7ETBAPOV2XBGPTQVMMGCODVRSYR52H45D6QLSIQGHOMVI42`](https://stellar.expert/explorer/testnet/contract/CCJR2DVGH7ETBAPOV2XBGPTQVMMGCODVRSYR52H45D6QLSIQGHOMVI42) |
| Keeper | [`CCGW7LHHOUKTA6YQWQCYL6N2IKVGRNGDJLF32Z3ZVYWMC6UDJPEJWBZG`](https://stellar.expert/explorer/testnet/contract/CCGW7LHHOUKTA6YQWQCYL6N2IKVGRNGDJLF32Z3ZVYWMC6UDJPEJWBZG) |
| Flash seller | [`CDYMZTE2Z65NMWIJ7NSPJ237JAYYC7FEMYOGXBBMDCIJJPJWGTSMCAAU`](https://stellar.expert/explorer/testnet/contract/CDYMZTE2Z65NMWIJ7NSPJ237JAYYC7FEMYOGXBBMDCIJJPJWGTSMCAAU) |
| Outro order book | [`CAW62C3YN6LPFAMED4YGQV6UCAXH7NOME3ODVHVMWUDE47UYLEGHJ62K`](https://stellar.expert/explorer/testnet/contract/CAW62C3YN6LPFAMED4YGQV6UCAXH7NOME3ODVHVMWUDE47UYLEGHJ62K) |
| Redemption desk (stand-in) | [`CBQSVEAAJSJ3BEY3MVRDWAYDNXSNN2G7Z6HFN5QZLBRCNVZMUPOWHEB3`](https://stellar.expert/explorer/testnet/contract/CBQSVEAAJSJ3BEY3MVRDWAYDNXSNN2G7Z6HFN5QZLBRCNVZMUPOWHEB3) |
| Price feed (staged) | [`CBU4CMQ5TUZJHOWRTR66P4GSIIYOLAH7Y2MNRAICN5ATWRURDJVLWAKA`](https://stellar.expert/explorer/testnet/contract/CBU4CMQ5TUZJHOWRTR66P4GSIIYOLAH7Y2MNRAICN5ATWRURDJVLWAKA) |

| Wasm | SHA-256 |
| --- | --- |
| exitfloor | `f39d9bf007e62cba5296315981d01b52ac9e60e1da384ac0ffaa4d22a1068058` |
| keeper | `eda2950917bd5b7f972e807d743ded76bcde3ac606527c2edc8e0bef738495b6` |
| seller | `77d7219b085cfdaaef900c82db3e01d725eae68cf7a6d51f1dca83e3ec395ecc` |
| stage | `0523d603b792e67845f3e8b3dff5ef09eb3b80b6633f6f4c6a19ff32982b5288` |
| pool | `a41fc53d6753b6c04eb15b021c55052366a4c8e0e21bc72700f461264ec1350e` |

The pool's Wasm is Blend's own. Price feed, backstop figures and desk come from `contracts/stage`.

| Step | Result | Ledger | Transaction |
| --- | --- | ---: | --- |
| Create throwaway accounts | Done. Friendbot paid the fees. 8 new accounts, and no key is stored. |  | By Friendbot |
| Issue a gated asset | Done. Only the borrower and three buyers may hold tBILL. | 6482518 | [`ca1ab3c8955b…`](https://stellar.expert/explorer/testnet/tx/ca1ab3c8955bbe3300f075902ef1f91cf03c31bf148236dee7df5bc6fccc3e93) |
| Check that the contracts are on the network | Done. All five were there already. |  | Nothing sent |
| Deploy a private Blend V2 pool | Done. The same Wasm as Blend’s Fixed V2 pool on mainnet. The price feed is ours, so that the price can fall. | 6482524 | [`60003ab76dc8…`](https://stellar.expert/explorer/testnet/tx/60003ab76dc86fceb3d5882adc25e31946be12a67d6cb995c280229bade6e88e) |
| Deploy the keeper and its flash seller | Done. They know one redemption desk, which pays 0.999. It is a stand-in. | 6482526 | [`413f92abb8a0…`](https://stellar.expert/explorer/testnet/tx/413f92abb8a01b13bee1aea63a57d09e2f104751e0ed8c42bd163f37d5c25b16) |
| Issuer approves the pool, the desk and the two contracts | Done. Once per pool. No liquidator needs an approval of its own. | 6482530 | [`91681048156c…`](https://stellar.expert/explorer/testnet/tx/91681048156c082ab49e7f1202fbdb93f7cdb19fd8642b739aab37dbf46e1e65) |
| Line up buyers at 0.97 tUSD or better | Done. An Outro order. There is no loan yet, and the pool holds no tBILL. | 6482531 | [`8a57f36c9872…`](https://stellar.expert/explorer/testnet/tx/8a57f36c9872a1d4c4c8eb945ed49079d0479dfbb462950f74f7f350f4373bf4) |
| Three approved buyers deposit cash | Done. A 600 at 0.99, B 400 at 0.98, C 600 at 0.96. | 6482534 | [`63ff3758fb3b…`](https://stellar.expert/explorer/testnet/tx/63ff3758fb3bbd82cfccdc1adbe623ab08ae5c00d0bc7d05f3f9c2be1c283074) |
| Lock the size that survives losing any one buyer | Done. 800 tBILL can be sold at any hour, for any loan of the pool. Nobody can withdraw this before the deadline. | 6482535 | [`55a6f49a65d5…`](https://stellar.expert/explorer/testnet/tx/55a6f49a65d5e88ff2903f426c38e6d47fc4e4fa43f037397ba9603c57952c81) |
| Let the pool take 800 tBILL and no more | Done. The pool’s own supply cap, set to the size that is proven to have a way out. | 6482540 | [`6e34ba6c32b9…`](https://stellar.expert/explorer/testnet/tx/6e34ba6c32b95f189579cb3f5243901e69cc1252404f01f003d80bbcef7314dd) |
| Offer the pool 801 tBILL | Refused, as intended. Blend refuses the one unit that could not be sold. | 6482541 | [`500ab369c35c…`](https://stellar.expert/explorer/testnet/tx/500ab369c35ce0bf1e0301387f0b4eb6136767e9897f590aded3c2ed8d15fa69) |
| Borrow 700 tUSD against 800 tBILL | Done. A healthy loan at a price of 1.00. | 6482543 | [`d6c8cc1ceb26…`](https://stellar.expert/explorer/testnet/tx/d6c8cc1ceb264712bfa11738b32054b12deec7f28692b1c109f65e22bb52d0b4) |
| Issuer withdraws buyer A’s approval | Done. A can no longer receive tBILL. | 6482544 | [`c81605d3b609…`](https://stellar.expert/explorer/testnet/tx/c81605d3b609d13a9620d47f4e706a7fb10ef73f85a50bce14408501b14f8903) |
| Issuer freezes the redemption desk | Done. A pool that relied on this desk alone would be stuck now. | 6482545 | [`988a749a3113…`](https://stellar.expert/explorer/testnet/tx/988a749a311364054fe20a5974f2e12b951312c4d065e7253f8dd7b3e88882a9) |
| The price of tBILL falls to 0.97 | Done. Announced for 2026-12-28 22:05 UTC. The price feed does it on its own. | 6482546 | [`7f612f08d6a3…`](https://stellar.expert/explorer/testnet/tx/7f612f08d6a3224f101df1d63ca466df5c06a9f4ae666969f7ab7aeb5bb328ae) |

A step with several transactions shows the ledger of its last one, and its link may lead to an earlier one.
