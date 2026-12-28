# An order that waits

Stellar testnet. Locked on Thursday, December 24, 09:41 UTC, open until Tuesday, December 29, 08:40 UTC. Written by `web/record.mjs lock`. Every account was created for this run, and its keys are gone.

Until then anyone can sell up to 800 tBILL through it to clear a bad loan of this pool, and nobody can withdraw it, not even the operator who opened it. Three buyers deposited cash before the pool held any collateral, and the pool may not take more than the 800 tBILL that are proven to have a way out. The price feed was told in advance to let tBILL fall from 1.00 to 0.97 on Monday, December 28, 04:00 UTC, which makes the loan go bad.

| Contract | Address |
| --- | --- |
| Blend V2 pool | [`CB4XYQAJSIQOHW5ZTHL6NFLJP4OMBM6ASLBFTV4ZKTG76BZLHUA6UQLR`](https://stellar.expert/explorer/testnet/contract/CB4XYQAJSIQOHW5ZTHL6NFLJP4OMBM6ASLBFTV4ZKTG76BZLHUA6UQLR) |
| Keeper | [`CBKSSWPCEYHZMNAJQMQ45LVGRZCJDSJKAFD3FUURWXDT7AABL2UHJBXL`](https://stellar.expert/explorer/testnet/contract/CBKSSWPCEYHZMNAJQMQ45LVGRZCJDSJKAFD3FUURWXDT7AABL2UHJBXL) |
| Flash seller | [`CDZ4VRHTCB7464C3JX6VG2N2IHPJYEGBPKOX5U5EBEXAKN25MOGZE3JV`](https://stellar.expert/explorer/testnet/contract/CDZ4VRHTCB7464C3JX6VG2N2IHPJYEGBPKOX5U5EBEXAKN25MOGZE3JV) |
| Outro order book | [`CABI4LOUXORBNXEQSEWLQQU4J4NBOSD2Z6HMCKECLQUZZYHI2PWZC4TE`](https://stellar.expert/explorer/testnet/contract/CABI4LOUXORBNXEQSEWLQQU4J4NBOSD2Z6HMCKECLQUZZYHI2PWZC4TE) |
| Redemption desk (stand-in) | [`CBEMHUQPEIWWRAIK4L753A4ZZMMPBGATJ4J2MXQ4JFUVJQI5FIQ4YNDE`](https://stellar.expert/explorer/testnet/contract/CBEMHUQPEIWWRAIK4L753A4ZZMMPBGATJ4J2MXQ4JFUVJQI5FIQ4YNDE) |
| Price feed (staged) | [`CCZ3NTXUDHHMAMHKZFMVAH34UGAJGHKYRRQMZ5NWFSAURDOMB6N7SZP3`](https://stellar.expert/explorer/testnet/contract/CCZ3NTXUDHHMAMHKZFMVAH34UGAJGHKYRRQMZ5NWFSAURDOMB6N7SZP3) |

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
| Issue a gated asset | Done. Only the borrower and three buyers may hold tBILL. | 6416308 | [`ba8407eaef27…`](https://stellar.expert/explorer/testnet/tx/ba8407eaef279f65401009a94dd300e9ec54efe61259526e80e44f406f82c93a) |
| Check that the contracts are on the network | Done. Uploaded 4 of 5. | 6416309 | [`e64d2ca32831…`](https://stellar.expert/explorer/testnet/tx/e64d2ca32831d6530ab3b495ec4920a2ee8d485180fb5e70bcaeef0adfb05773) |
| Deploy a private Blend V2 pool | Done. The same Wasm as Blend’s Fixed V2 pool on mainnet. The price feed is ours, so that the price can fall. | 6416314 | [`dc3ac2e8ee5b…`](https://stellar.expert/explorer/testnet/tx/dc3ac2e8ee5b6b6f2c450d63ead46b131e99e71822c8885676ec7a0f26ee6007) |
| Deploy the keeper and its flash seller | Done. They know one redemption desk, which pays 0.999. It is a stand-in. | 6416316 | [`9a87cb14554b…`](https://stellar.expert/explorer/testnet/tx/9a87cb14554b1ef23d37bc0c6712c001ca78b82aaa0d765307b226ea5a4b8023) |
| Issuer approves the pool, the desk and the two contracts | Done. Once per pool. No liquidator needs an approval of its own. | 6416320 | [`767db9709a0f…`](https://stellar.expert/explorer/testnet/tx/767db9709a0fe912e666e1896acee3b94cdb8dfe5aacbb965234f406875bd9cd) |
| Line up buyers at 0.97 tUSD or better | Done. An Outro order. There is no loan yet, and the pool holds no tBILL. | 6416321 | [`519e02eb3473…`](https://stellar.expert/explorer/testnet/tx/519e02eb34733479f8528af626837aa63f54f16ebdf77457fa6d9145ee32d2fc) |
| Three approved buyers deposit cash | Done. A 600 at 0.99, B 400 at 0.98, C 600 at 0.96. | 6416324 | [`a824a5046f61…`](https://stellar.expert/explorer/testnet/tx/a824a5046f6116e948f174b78b4c1ebde54f04d32b6e2604be7e777bceb474f4) |
| Lock the size that survives losing any one buyer | Done. 800 tBILL can be sold at any hour, for any loan of the pool. Nobody can withdraw this before the deadline. | 6416325 | [`0374c3d6c6c2…`](https://stellar.expert/explorer/testnet/tx/0374c3d6c6c2e1c1a6f7e7de9b5ff76737bde1dd3bc91f39a1acc83411f979e7) |
| Let the pool take 800 tBILL and no more | Done. The pool’s own supply cap, set to the size that is proven to have a way out. | 6416330 | [`4f3fd9545e9c…`](https://stellar.expert/explorer/testnet/tx/4f3fd9545e9cd82d08d460d7d169b7aaa994c8e0bd258bc61ad0572f2bc7b173) |
| Offer the pool 801 tBILL | Refused, as intended. Blend refuses the one unit that could not be sold. | 6416331 | [`d46de95981ca…`](https://stellar.expert/explorer/testnet/tx/d46de95981ca437ea9a1822e34d09f8a7ec95022855d178fc0cb776eb4de82b4) |
| Borrow 700 tUSD against 800 tBILL | Done. A healthy loan at a price of 1.00. | 6416333 | [`11762a2ce360…`](https://stellar.expert/explorer/testnet/tx/11762a2ce360c2b586a6009b53565ec84715aaee742a1977d7dbec1aebff0a5b) |
| Issuer withdraws buyer A’s approval | Done. A can no longer receive tBILL. | 6416334 | [`bfd49221076c…`](https://stellar.expert/explorer/testnet/tx/bfd49221076c2a3fedf2928b5f44b364620164f6727d42044a5620003a3d3949) |
| Issuer freezes the redemption desk | Done. A pool that relied on this desk alone would be stuck now. | 6416335 | [`e06ec3ed5f27…`](https://stellar.expert/explorer/testnet/tx/e06ec3ed5f279a91df46740a0e74ffd03c08dd8578a562d2cfd7d2a3b92db94e) |
| The price of tBILL falls to 0.97 | Done. Announced for 2026-12-28 04:00 UTC. The price feed does it on its own. | 6416336 | [`ddb7a33b9750…`](https://stellar.expert/explorer/testnet/tx/ddb7a33b9750d17c04992d292ab0378542a8907f54d5a5dd18fdedec2d316365) |

A step with several transactions shows the ledger of its last one, and its link may lead to an earlier one.
