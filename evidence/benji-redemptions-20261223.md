# How long do BENJI holders wait when they redeem?

Question: who needs a way out other than the issuer, and how often?

Answer: more than one redemption request in four, about once every working day.

![Every BENJI redemption request by weekday and hour in New York](../docs/benji-redemptions.png)

| Measure, 25 August to 23 December 2026 (120 days) | |
| --- | ---: |
| Issuer transactions scanned | 122,204 |
| Redemption requests with a recorded settlement | 359 |
| Days on which at least one request was made | 106 |
| Settled within five minutes | 257 |
| **Had to wait** | **102** |
| Median wait of those | 13.9 hours |
| Waited more than 24 hours | 30 |
| Longest wait | 92.2 hours |
| Made on a weekend, New York time | 33 |
| Weekend requests that settled within five minutes | 0 |

All pairs of times are in [`benji-redemptions-20261223.csv`](benji-redemptions-20261223.csv), in UTC to the minute. An empty second column means that the request settled within five minutes.

## What the fund says

The [prospectus of 1 August 2026](https://www.franklintempleton.com/forms-literature/download-preview/9001-P) sets the frame. Redemptions can be requested at any time but are processed only in normal business hours on business days. After that, money sent by ACH generally arrives within two to three business days. The fund is closed whenever the New York Stock Exchange or the Federal Reserve Bank of New York is.

It also allows the way around this. Shares may move from one approved wallet to another at any hour of any day, and not necessarily at net asset value. The transfer agent does not bring buyers and sellers together. The prospectus warns that a transfer at another price may have legal implications in certain circumstances.

[CryptoSlate described the gap](https://cryptoslate.com/franklin-templetons-benji-fund-has-a-new-distribution-deal-when-can-investors-cash-out/) on 20 December 2026: on Christmas Day, a Friday, holders can move BENJI, but a redemption request waits until Monday.

## The pattern on the ledger

BENJI settles from about midnight to 5 PM New York time on business days. A request made at any other moment waits until 7:31 AM on the next business day. That is our reading of the ledger, and it is more exact than the prospectus. It explains 348 of the 359 cases to within ten minutes. Of the other eleven, nine were made around Columbus Day and settled at 1:37 PM on the Tuesday instead of 7:31 AM. The remaining two were slow for reasons the ledger does not show.

The rule is in [`web/src/hours.mjs`](../web/src/hours.mjs). A test replays all 359 cases against it.

## The four longest waits

| Asked (UTC) | Settled (UTC) | Wait | Transactions |
| --- | --- | ---: | --- |
| 9 October 21:23 | 13 October 17:37 | 92.2 h | [request](https://stellar.expert/explorer/public/tx/b4cfc3ef1802350b859917ff89274958b841a996d9599da4b8d145a9decd882f), [settlement](https://stellar.expert/explorer/public/tx/adab26056e9da25d331d201df2abc54462b8567fc3ebf5be81205e619a87b96c) |
| 9 October 23:35 | 13 October 17:37 | 90.0 h | [request](https://stellar.expert/explorer/public/tx/1139201332006b3c4beabd8e03f0e281c01732633b768e530b0c5e650e54b2c3), [settlement](https://stellar.expert/explorer/public/tx/d31d97112fead96ce15389ab66b50417b9a91c96b9a81b53666d0e5d33cc17da) |
| 4 September 21:32 | 8 September 11:31 | 86.0 h | [request](https://stellar.expert/explorer/public/tx/29aa151e1499163c6d412a3bfb6932940f4bb9368dc622d72cedaec8407aa9e9), [settlement](https://stellar.expert/explorer/public/tx/e07c8d53f7bf779413aeeddde8ad429b2ccf9f019e5c652c0882ce03c8e800d6) |
| 4 September 21:32 | 8 September 11:31 | 86.0 h | [request](https://stellar.expert/explorer/public/tx/b9cb892fbd4ae286b59ceb0a82c47e65f89aa3aff29bfe434d2e0bacb5f509ce), [settlement](https://stellar.expert/explorer/public/tx/76b0736a836c9ee2132158526c7acf3597bb91be1681e5dbf8e165b74c7e7fa7) |

## No other venue

Read from Horizon on 23 December 2026:

| Asset | Issuer must approve holders | Units on Stellar | Pools on Stellar's own exchange | Offers to buy it | Selling at market |
| --- | --- | ---: | ---: | ---: | --- |
| [BENJI](https://horizon.stellar.org/assets?asset_code=BENJI&asset_issuer=GBHNGLLIE3KWGKCHIKMHJ5HVZHYIK7WTBE4QF5PLAKL4CJGSEU7HZIW5) | Yes | 1,045 million | 0 | [0](https://horizon.stellar.org/offers?buying=BENJI%3AGBHNGLLIE3KWGKCHIKMHJ5HVZHYIK7WTBE4QF5PLAKL4CJGSEU7HZIW5) | 1 unit finds no path to USDC or XLM |
| [YLDS](https://horizon.stellar.org/assets?asset_code=YLDS&asset_issuer=GAC7MOPTQLQUM3KC24AW4GHS3RLF72LPEZO54AH7EZ6TSMGRB5SOAVH3) | Yes | 25 million | 0 | [0](https://horizon.stellar.org/offers?buying=YLDS%3AGAC7MOPTQLQUM3KC24AW4GHS3RLF72LPEZO54AH7EZ6TSMGRB5SOAVH3) | Not tried |
| [USDY](https://horizon.stellar.org/assets?asset_code=USDY&asset_issuer=GAJMPX5NBOG6TQFPQGRABJEEB2YE7RFRLUKJDZAZGAD5GFX4J7TADAZ6) | No | 469 million | 46 | Not counted | Quote of 1,150.43 USDC for 1,000 units |

No contract held BENJI on that day either, so it was in no lending pool and in no contract-based exchange.

## Method and limits

The issuer writes both ends of a redemption on the ledger. The request carries the memo `LIQ|BENJI|<id>`, and the settlement, in which the holder's BENJI goes back to the issuer, repeats the id after `NAV 1.00|`. [`tools/redemption_wait.mjs`](../tools/redemption_wait.mjs) pairs them:

```sh
node tools/redemption_wait.mjs 120 redemptions.csv
```

The figures come from the same logic run in a browser console on 23 December 2026, because the build machine could not reach Horizon. The first scanned transaction was at 2026-08-25 05:08:53 UTC and the last at 2026-12-23 03:52:42 UTC. Two requests are left out because no settlement carries their number. One was made less than three hours before the scan.

- One issuer and one fund over four months. Other issuers may keep other hours.
- The ledger shows when the BENJI goes back. It does not show when the dollars reach the holder's bank.
- A request is not proof that the holder was in a hurry.
- In the 30 days to 23 December, 52 wallets sent back 882 million BENJI in 107 payments. One payment alone was 208 million, so we count requests and not dollars.
