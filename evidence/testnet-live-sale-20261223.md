# Live sale from the public site, 23 December 2026

One press of **Start live sale** on <https://axlnd3r.github.io/ExitFloor/>, with buyer A losing approval. It finished in 69 seconds. The page created every account and signed every transaction in the browser. No wallet was used.

- Contract deployed by this run: [`CCZQVQIXWVT7B5XQG45PD3JVU25W5VJPDDQ3W4YTRQS3KXR7VYTDCHBZ`](https://stellar.expert/explorer/testnet/contract/CCZQVQIXWVT7B5XQG45PD3JVU25W5VJPDDQ3W4YTRQS3KXR7VYTDCHBZ)
- Assets: synthetic tBILL and tUSD, issued by this run

| Step | Result | Transaction |
| --- | --- | --- |
| Issue a gated asset and approve three buyers | Done | [`e7ac984cec63…`](https://stellar.expert/explorer/testnet/tx/e7ac984cec63d94092d629e7831b814fc022031c84c91c26236d0194266b810e) |
| Deploy a fresh ExitFloor for this pair | Done | [`dcb8b3f8ae88…`](https://stellar.expert/explorer/testnet/tx/dcb8b3f8ae88eedddbe11e447a7c35324b66b296275a15c3f4f7659157e37c73) |
| Open a sale at 0.97 tUSD or better | Done | [`6fdadd33c495…`](https://stellar.expert/explorer/testnet/tx/6fdadd33c4953e927962740d1e3bd58cd5c9a58c7573fda0eae390302404cd70) |
| Buyer A deposits 594 tUSD | Done | [`7ab8e233a5c0…`](https://stellar.expert/explorer/testnet/tx/7ab8e233a5c04799d6576d79b7e2fde0848db6d6243e13b1c496c2180be5faf5) |
| Buyer B deposits 392 tUSD | Done | [`16275b44fd4b…`](https://stellar.expert/explorer/testnet/tx/16275b44fd4b8cd11511bd0bba099f6ac8b5e21d7caa9129202c63101135d85b) |
| Buyer C deposits 576 tUSD | Done | [`eea5832339d6…`](https://stellar.expert/explorer/testnet/tx/eea5832339d64f32e06e693ca988723873afc63b6b37a2f09f95c76a23ee7307) |
| Ask the contract to sell 801 | Refused, `UnsafeSize` | Checked by simulation, nothing sent |
| Lock 800 tBILL | Done | [`3763bd4c7682…`](https://stellar.expert/explorer/testnet/tx/3763bd4c76829d6f9278b87168e14cdfaf7bcda5b734495e7cfde9a89a703a2e) |
| Issuer withdraws buyer A's approval | Done | [`dd6ac1bf9365…`](https://stellar.expert/explorer/testnet/tx/dd6ac1bf9365185728418fbfa240b6a67a2fa678ad9e811290c83ed43ac1c830) |
| The same sale as a plain batch, without ExitFloor | **Failed on the ledger**, not authorized | [`70e19af26a1c…`](https://stellar.expert/explorer/testnet/tx/70e19af26a1ca2ae7919a27658b6ee54c9f89a9a324819b86f32c015fe799f96) |
| Replay the route agreed before the change | Refused, `RouteChanged` | Checked by simulation, nothing sent |
| Settle: B 400, C 400, seller receives 776 tUSD | Done | [`63db7a6e8abc…`](https://stellar.expert/explorer/testnet/tx/63db7a6e8abcfa0d2b30d40b3b502e280741d745fc67c8d030b34a02d78e37d1) |
| Buyer A takes back 594 tUSD | Done | [`ead4852e76b8…`](https://stellar.expert/explorer/testnet/tx/ead4852e76b80c73ed1e75471bc3c98b5632d9e90c57198e79be069a148eb51a) |
| Buyer C takes back 192 tUSD | Done | [`b33fbb31cea5…`](https://stellar.expert/explorer/testnet/tx/b33fbb31cea5c7ed843d396a10ad50c7a056b842c018f328512f666297f585e0) |

The page reported an empty escrow at the end. It also created two asset contracts, which it does not list.

Two transactions were then read from Horizon, separately from the page:

| Transaction | Ledger | `successful` | Time (UTC) |
| --- | ---: | --- | --- |
| Plain batch | 6394586 | `false`, first payment code -7, not authorized | 03:29:47 |
| ExitFloor settlement | 6394587 | `true` | 03:29:52 |
