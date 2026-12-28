# Running Outro on testnet

Everything here uses Stellar **testnet**, throwaway accounts and test assets. Never mainnet, never real assets. A new recorded run needs the owner's approval, see [AGENTS.md](../AGENTS.md).

## An order that waits, and the liquidation that uses it

| Part | In `web/`, after `npm ci` | What it does |
| --- | --- | --- |
| Lock | `node record.mjs lock ../order.json 2026-12-28T04:00Z` | Issues a gated asset, opens a private Blend pool, locks an order, caps the pool at its size and makes a loan. The price feed lowers the price at the given time by itself. Takes about three minutes |
| Check | `node check-order.mjs <keeper> <order number>` | Reads the ledger and says whether everything in the pool can be sold right now. Signs nothing |
| Liquidate | `node record.mjs liquidate ../order.json ../done` | Days later, with new accounts: starts the auction, waits until most of the collateral is on offer, tries the direct way and then the way through Outro. Takes about 20 minutes |

The second part gets only the file of the first one, and that holds nothing but public facts. Keys exist in memory while a part runs and are never written down. Both parts write a `.json` and a `.md` file and stop at the first step that does not go as intended.

The workflow [Record Outro on testnet](../.github/workflows/record.yml) runs the same commands on GitHub, so that the log and the record come from a machine that nobody edits. It liquidates with an order that is published in `evidence/`, and asks for the name of its files.

A transaction that is meant to fail is really sent and recorded as failed. To send it, the script simulates a call that passes and differs only in its arguments.

## The order book alone

`scripts/testnet-demo.sh` runs a plain sale with the Stellar CLI and writes `evidence/testnet-<run>.md`. It was last run on 15 December 2026 with version 1 of the order book: [record](../evidence/testnet-20261215075822.md). `python3 tools/verify_testnet_evidence.py <record>` checks every hash in such a record on Horizon.

## When a call is refused

A refused call usually fails in simulation and never reaches the ledger. Error numbers of different contracts overlap, so look at the contract first.

| Contract | Code | Likely cause |
| --- | --- | --- |
| Order book | 8 | The deadline has passed. Anyone can now call `expire` and `claim` |
| Order book | 11 | More than what is left of the locked size |
| Order book | 15 | The seller, or a buyer before the size is locked, is not approved |
| Order book | 17 | The approved buyers cannot take that size at the floor |
| Order book | 18 | A buyer lost or regained its approval. Preview again |
| Keeper | 1 · 2 | The order is used up or cancelled · less than that size is left, or nothing is locked yet |
| Keeper | 3 | The auction also holds another asset |
| Keeper | 4 | Too early in the auction, or the gain is below `min_gain` |
| Keeper | 7 | A locked order cannot be withdrawn |
| Asset | 10 · 11 · 13 | Balance too low or no room · not approved · no trustline |
| Blend | 1206 · 1207 · 1220 | The pool is on ice or frozen · a flash loan of all it holds · above the supply cap |
