# How often does a BENJI wallet lose approval?

Question: ExitFloor sizes a sale so that it survives losing one approved buyer. Does that loss happen on a real gated asset, and how often?

Answer: it happens, and it is rare.

| Measure, 25 August to 23 December 2026 (120 days) | Count |
| --- | ---: |
| Operations by the BENJI issuer that were scanned | 125,053 |
| Approvals of BENJI trustlines | 146 |
| Approvals withdrawn on their own | **5**, from 5 wallets |
| Approvals withdrawn inside the transaction that granted them | 76, for 2 wallets |

Snapshot on 23 December 2026: 1,414 BENJI trustlines could receive the token and 1,197 could not. The second group mixes wallets that were never approved with wallets that lost approval, so it does not measure withdrawals.

## The five withdrawals

| Time (UTC) | Transaction |
| --- | --- |
| 2026-10-08 13:07 | [`0e98ac3d…`](https://stellar.expert/explorer/public/tx/0e98ac3df7cca642209787ab7982cb45a3caeceb1ab8b5266300dc28ced6de3d) |
| 2026-10-15 13:00 | [`5386665e…`](https://stellar.expert/explorer/public/tx/5386665ebd616e83083d1ec2e7d49fec90eec597cbc08693fdbe97b710cd31ec) |
| 2026-10-16 19:26 | [`edcbdcea…`](https://stellar.expert/explorer/public/tx/edcbdcea502c8af12777df0efb55837a5b009f63ef9fa80c66e13404670dffda) |
| 2026-11-02 17:37 | [`61cb1eae…`](https://stellar.expert/explorer/public/tx/61cb1eaefb1e31096bcfff64b9930408a00104ded73396f843fbba1186a1399c) |
| 2026-11-27 22:56 | [`bd79ad44…`](https://stellar.expert/explorer/public/tx/bd79ad44a88d4bee65171fbd4941b6e9dd79691190098b3aece6cc03c8995732) |

Four of the five wallets had been approved within the window. They lost approval 12.5, 15.8, 70.6 and 244.5 hours later.

## What this means for ExitFloor

- At this rate, the chance that one of three BENJI buyers loses approval during a one-hour order is about 1 in 270,000 (5 withdrawals ÷ 1,414 approved wallets ÷ 2,880 hours × 3 buyers). The size cap is a safety margin. It is not the main reason to use ExitFloor.
- The main reason is that a gated asset has no open market to sell into. See [the README](../README.md#who-needs-this).
- Two wallets are approved only for the length of one transaction. Such a wallet would fail the contract's approval check between transactions, so it could not bid here.

## Method and limits

[`tools/permission_history.mjs`](../tools/permission_history.mjs) reads the issuer's operations from Horizon and repeats the count for any classic Stellar asset:

```sh
node tools/permission_history.mjs                      # BENJI, last 120 days
node tools/permission_history.mjs CODE:ISSUER 30       # another asset
```

The figures above come from the same logic run in a browser console on 23 December 2026, because the build machine could not reach Horizon. The first scanned operation was at 2026-08-25 01:36:36 UTC and the last at 2026-12-23 01:02:51 UTC.

One asset and one issuer over four months. Other issuers may behave differently. Horizon does not say why an approval was withdrawn. Contract-based tokens and freezes applied through other means are not covered.
