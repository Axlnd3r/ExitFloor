# ExitFloor · Soroban implementation blueprint

The Rust crate, contract type and recorded testnet evidence retain the original ExitFloor identifiers.

Version 1.0 · 15 December 2026 · target Stellar testnet · normative for this kit

## 1. Contract promise

For a particular, immutable set of three funded bids, find the largest number of **whole** asset units that can be sold at or above a seller's minimum average price after excluding any one buyer. Record the seller's chosen quantity. Later, either exchange that exact quantity for at least the authorized cash amount or commit no trade.

Two separate claims must stay separate in code and documentation.

- **At seal time**, capacity is a conditional statement about bid prices, funded quantities, the eligibility snapshot and the one-exclusion model. It says nothing about an issuer-wide freeze, transfer limits or execution costs.
- **At settlement**, a successful trade must conserve both assets, respect the signed route and meet the price floor. A transaction can fail or require a new signature. A prior reservation is a separate transaction.

The seller may walk away. A maker accepts that option for a bounded interval. No protocol fee, premium or promised spread in v1. Price floor is gross of network costs. Addresses stand in for buyers. Common ownership of several addresses is outside the model.

## 2. Decisions that remove ambiguity

| Decision | Rationale |
| --- | --- |
| A single immutable base SAC and quote SAC per deployment | Both are deployer-verified Stellar assets on the intended network. An order cannot inject an arbitrary token contract. |
| Only quote tokens enter escrow | The contract never needs to hold restricted tBILL. The seller signs direct tBILL transfers at execution. |
| Exactly three named buyers in fixed slots A, B, C | Deterministic ordering, fixed cost and a small authorization tree. No registry or unbounded iteration. |
| A common `expires_at` per order | Every funded offer covers the same time interval. A maker signs the explicit deadline. |
| One indivisible seller execution, partially fillable buyer bids | Order size can change only before sealing. No residual order, token receipt or partial seller settlement. |
| Snapshot then execution | `seal` proves N−1 once. `settle` can use two survivors. Asking for another loss after the first would silently change the promise. |
| Independent refunds | A failed refund never blocks settlement or another buyer's claim. Funds become withdrawable without an automatic loop. |
| No mutable admin, proxy, rescue sweep or upgrade entry point | Testnet scope. Retire an incorrect build by deploying another instance. Do not abandon outstanding claims. |

**Issuer policy for the test fixture.** Use separate non-native SACs with seven decimals. The base issuer enables required and revocable authorization before distribution. The quote fixture has no required authorization, revocation, clawback or transfer fees. Do not use either issuer as seller or buyer. The deployer verifies canonical SAC IDs from asset code, issuer and network, plus issuer flags. A `decimals()` result or a symbol cannot prove canonical identity. Record this trust boundary in deployment evidence. Participant addresses in the initial demo are ordinary G-accounts. Do not enable contract-account or muxed flows in the runner without separate tests.

## 3. Units and limits

All amounts below are integers. The suffix `_atoms` always denotes the smallest unit of the indicated asset. Human decimals never cross the contract boundary.

| Name | Rust type | v1 range or value |
| --- | --- | --- |
| `SCALE` | `i128` | 10,000,000 atoms per whole token |
| `requested`, `cap`, chosen `qty` | `u32` | 1 through 1,000,000 whole units. Each cap may exceed the requested size. |
| `px_atoms`, `floor_atoms` | `i128` | 1 through 100,000,000,000 quote atoms per whole base unit |
| `min_out_atoms` | `i128` | Positive total floor chosen for the current settlement. Must be at least the sealed minimum and at most actual proceeds. |
| `expires_at` | `u64` | Unix seconds. Require `now < expires_at ≤ now + 3,600` at opening. |
| `nonce` | `u64` | Seller-chosen nonzero ID, never reused under that seller. |
| `slot` | `u32` | 0, 1 or 2. A, B and C respectively. |
| `mask` | `u32` | Bit 0 = A, bit 1 = B, bit 2 = C. Valid settlement masks are 7, 6, 5 and 3. |

Use `env.ledger().timestamp()` in seconds. The deadline is exclusive. At equality the trade is closed and expiry is available. Storage TTL is in ledgers and has a different purpose.

- Base transfer atoms = `i128::from(fill_qty) × SCALE`.
- Quote deposit = `i128::from(cap) × px_atoms`. Quote cost and floor use the same rule. No second division or multiplication by SCALE.
- For example 400 × 9,800,000 = 3,920,000,000 quote atoms and 400 × 10,000,000 = 4,000,000,000 base atoms.
- A single bid is at most 10^17 quote atoms, and one order at most 3 × 10^17. Global liabilities span multiple orders. Check every addition, subtraction and multiplication. Reject before transfer on overflow or an impossible negative value. Use checked casts and scope bit shifts to validated slots.
- Keep token amounts as `i128`. Use strings for large integers in JSON and `BigInt` in any future JS client. Validate the bounds again on-chain. No floats, truncating casts, unchecked, wrapping or saturating money arithmetic.

These caps are design choices for bounded testnet execution. They are unrelated to network maximums.

## 4. Storage and public types

Use `#![no_std]`, `#[contract]`, `#[contractimpl]`, `#[contracttype]`, `#[contracterror]` and typed `#[contractevent]` events. The notation below specifies fields and types. It is a schema, not source to paste into Rust.

```text
Pair        { base: Address, quote: Address }
OrderKey    { seller: Address, nonce: u64 }
Buyers      { a: Address, b: Address, c: Address }
Terms       { buyers: Buyers, requested: u32, floor_atoms: i128, expires_at: u64 }
Bid         { cap: u32, px_atoms: i128, remaining_atoms: i128 }
Book        { a: Option<Bid>, b: Option<Bid>, c: Option<Bid> }
Fills       { a: u32, b: u32, c: u32 }
Scenarios   { normal: Option<i128>, no_a: Option<i128>,
              no_b: Option<i128>, no_c: Option<i128> }
Stress      { at_request: Scenarios, q_max: u32, worst_at_max: Option<i128> }
Seal        { qty: u32, q_max: u32, floor_total: i128, worst_atoms: i128,
              sealed_at: u64 }
Plan        { mask: u32, fills: Fills, out_atoms: i128 }
Receipt     { plan: Plan, settled_at: u64 }
Phase       Funding | Sealed | Settled | Cancelled | Expired
Order       { terms: Terms, phase: Phase, book: Book,
              seal: Option<Seal>, receipt: Option<Receipt> }
Reserves    { owed_atoms: i128, balance_atoms: i128 }
```

- Instance storage holds `Pair` and aggregate `Owed` initialized to zero. Keep a separate persistent `Order(OrderKey)` entry for each order. Its value is the whole bounded order. Never store a growing vector of keys. Use events to discover keys.
- The key carries the seller. The slot determines the buyer. Derive refund addresses from stored terms. The key and immutable terms are never overwritten by a second `open`.
- A funded slot remains `Some(Bid)` even if its remainder becomes zero. Original deposit is always derivable. No claim flag or duplicate free balance is necessary.
- Keep terminal records as permanent logical tombstones for v1, subject to archival and restoration. Reusing a key after claims is forbidden. No garbage collection in the MVP.
- Use instance and persistent TTL extension policies. For the demo set target to the lesser of 120,960 ledgers and the runtime maximum. Set threshold to the lesser of 17,280 ledgers and the target. Extend on creation and successful mutations, after the entries exist. Do not extend on views or rely on expiry of storage to unlock funds. Test restoration with a fresh simulation. When the RPC needs a restore step, complete it and simulate again.
- `Owed` is a shared write on funding, settlement and positive claims. This deliberately serializes cash accounting for the MVP. Expect contention and re-simulation. Never scan other orders to recompute it in production.

### Shape invariants

- Funding has no seal or receipt. Sealed has a seal and no receipt. Settled has both. Cancelled and Expired retain a seal if one existed, but have no receipt.
- No slot mutates its price or cap after funding. Only settlement and a successful refund can lower remaining cash.
- Unsolicited quote transfers do not create orders, bids or refund rights. The reserve check is `balance ≥ owed`, never equality. A surplus is unallocated and cannot be withdrawn through v1.

## 5. Public ABI and authorization

All function signatures here omit the first Rust `Env` argument. Nonconstructor methods are `Result<T, Error>` on the Rust side, except plain read-only getters as indicated. Choose short identifiers exactly as specified. Export the compiled specification to check that the generated clients match. Do not add public test helpers.

| Entry point | Success value | Who authorizes |
| --- | --- | --- |
| `__constructor(base, quote)` | `()` | Deployment. Only initialize during deployment. |
| `pair()` | `Pair`, plain | Public read |
| `order(key)` | `Option<Order>`, plain | Public read, stored phase |
| `reserves()` | `Reserves`, plain | Public read, actual SAC balance and aggregate owed |
| `open(key, terms)` | `()` | `key.seller` |
| `fund(key, slot, cap, px_atoms, expires_at)` | `i128` deposited | Stored buyer in slot, including nested quote transfer |
| `quote(key)` | `Stress` | Public read during Funding |
| `seal(key, qty)` | `Seal` | Seller, with exact quantity |
| `preview(key)` | `Plan` | Public read during Sealed |
| `settle(key, expected_mask, min_out_atoms)` | `Receipt` | Seller, including exact base transfer subcalls |
| `cancel(key)` | `()` | Seller before deadline |
| `expire(key)` | `()` | Anyone once the deadline is reached |
| `claim(key, slot)` | `i128` returned | Anyone may trigger. Recipient is always the original stored buyer. |

`key: OrderKey`, `terms: Terms`, `base: Address`, `quote: Address`. Mask, slot, cap and quantity are `u32`. Prices and cash are `i128`. The deadline is `u64`.

### Authentication is distinct from asset eligibility

Use `Address::require_auth()` for the entire current invocation on every actor-gated mutation. Bind every economic argument. Do not use a caller-supplied signer in place of the stored participant. Do not suppress parts of the signed argument list.

| Root | Required nested calls for that signer |
| --- | --- |
| Seller `open`, `seal` or `cancel` | No nested token debit |
| Maker `fund` | Quote SAC transfer from that maker to this contract for exactly the computed deposit |
| Seller `settle` | Base SAC transfer from seller to each positive-fill buyer, in A/B/C slot order, with the exact base atom amount |

For contract-held quote cash use direct SAC transfers from `env.current_contract_address()` to the stored seller or buyer. No blanket allowance, standing approval, delegated wallet, private-key service or new buyer signature at execution. Use the SDK's typed transfer client and its destination conversion for ordinary addresses. No muxed destinations in v1. A fee payer does not become a participant.

Use `StellarAssetClient::authorized` to read actual base eligibility for the seller and each funded address. Treat a returned `false` for a buyer as a missing bit. If a lookup itself fails, propagate the host or SAC failure. Never convert an unknown result into a valid permission. A positive flag is insufficient to establish trustline headroom, available balance or legal eligibility. SAC transfer remains authoritative.

### Implementation review example

A seller authorizing 800 units with A unavailable should see root `settle(key, 6, 7760000000)`. Under that approval the only seller debits are base transfers to B and C, each for 4,000,000,000 atoms. The escrow's 7,760,000,000-atom payment is a direct contract-authorized call. Reject an authorization tree missing either seller debit. No maker signature is requested here.

## 6. State machine and transaction boundaries

```mermaid
stateDiagram-v2
    [*] --> Funding: open
    Funding --> Funding: fund one unused slot
    Funding --> Sealed: seal accepted size
    Funding --> Cancelled: cancel
    Sealed --> Cancelled: cancel
    Funding --> Expired: expire
    Sealed --> Expired: expire
    Sealed --> Settled: settle full size
```

A terminal phase never changes. A claim only reduces residual escrow. The passage of time disables live operations immediately, even if nobody has yet called `expire`. The UI must derive “deadline passed” from ledger time and show the public expiry action.

### 6.1 Deploy and open

- Reject equal base and quote IDs, self-references and either token reporting decimals other than seven. Validate the deployer-side SAC identities separately. Set the pair and owed once. Use a constructor trap with a stable contract error on invalid input.
- Authenticate the seller. Reject zero nonce, existing key, out-of-bounds quantity or floor and invalid deadline. Reject duplicate participants and participant roles equal to this contract or either token contract. The three buyer identities must be distinct from the seller.
- Store Funding with three empty slots. No funds move. An open record does not certify authorization or inventory.

### 6.2 Fund one slot

- Require Funding, live deadline, valid empty slot, matching signed `expires_at`, valid cap and price. Read the stored buyer and require that buyer's authorization. Check that buyer is authorized to receive base.
- Check reserves before moving funds. Compute the checked deposit and next global owed. Place the bid and update owed within the invocation. Transfer quote from buyer into escrow. Check the observed increase in quote balance equals the deposit and the post-balance covers the new owed.
- Publish the event only on success. Propagate any failure so all writes and transfers of this invocation roll back. Repeat for each buyer in independent transactions. A payment sent directly to the contract is never a bid.

### 6.3 Quote and seal

- Both actions require live Funding, three funded slots with their full deposits, quote solvency, seller base authorization and mask 7. There is no early fallback if a buyer was already excluded before sealing. Cancel or let the order expire and open a fresh order.
- `quote` calculates the requested outcomes and `q_max` per section 7. If no positive quantity passes, return zero and `None` for worst proceeds. Do not represent insufficient capacity as zero proceeds.
- `seal` authenticates the seller and computes the same result from current state. Reject zero, quantities above the request, or above `q_max`. Confirm the seller has enough base for the chosen quantity at this point. This check does not reserve inventory.
- Calculate the worst proceeds for the **chosen** quantity and its minimum payment. Persist them with the timestamp, quantity and `q_max`. Set Sealed. Do not execute a trade or approve a future recipient implicitly.

### 6.4 Preview and settle

1. Both actions require Sealed, an unexpired order, the stored seal, sufficient aggregate reserves, funded bid remainders, live seller eligibility and seller inventory. Build the current mask from all three registered bidders.
2. Accept only 7, 6, 5, 3. Reject two missing permissions even if a lone maker could pay. Compute the best full fill under the current mask. Never run a second N−1 test over the survivors. Require `out_atoms ≥ seal.floor_total`.
3. `preview` returns the concrete plan. It reserves nothing. The seller reviews buyer addresses, mask, amount, total and deadline. The client simulates the exact final call to derive footprint and auth data.
4. `settle` requires seller auth and reuses the preview resolver in the live invocation. Require `expected_mask == plan.mask` and `seal.floor_total ≤ min_out_atoms ≤ plan.out_atoms`. A normal client pins `min_out_atoms` to the displayed amount. A user may explicitly choose a lower bound within the interval. Never accept a client-supplied allocation.
5. Write the receipt, decrement each used buyer's remainder by its cost and subtract the total from `Owed`. Transition to Settled. Transfer base directly from the seller to positive fills in A/B/C order. Transfer one aggregated quote payment from escrow to the seller **last**. Verify the observed quote debit and reserve coverage. Only then publish the event and return.
6. If any nested call, accounting check or resource check fails, propagate the failure. No successful partial trade, automatic downgrade, skipped token transfer, success event or persistent Failed phase. A previously committed Sealed state remains available until expiry or cancellation.

**Changing a route.** If A loses authorization between simulation and execution, a plan signed for mask 7 cannot silently become mask 6. Depending on the failure point, the old call can fail during simulation, authorization, resource checks or contract validation. Fetch a new preview, show B+C, re-simulate, obtain fresh approval and submit before the deadline. When status is unknown, read the receipt and transaction status before retrying.

### 6.5 Cancel, expire and claim

- `cancel` requires seller auth in Funding or Sealed strictly before expiry. It releases commitments into the claimable state without sending tokens. Buyers cannot cancel their own bids.
- `expire` accepts Funding or Sealed at `now ≥ expires_at`, with any caller. There is no dependency on the seller, a keeper, base eligibility or quote balance for these two terminal transitions.
- `claim` accepts Settled, Cancelled or Expired only. Check a funded slot with positive remainder. Derive destination from the original terms. Check reserves, zero that remainder, reduce `Owed` and transfer exactly the previous remainder to that buyer. Verify quote debit and reserve coverage. No base-authorization check on a refund. A revoked A must still be able to recover payment tokens.
- Repeat claims and zero remainder claims fail. If the receiving trustline cannot take cash, roll the single claim back. The buyer can correct the receiving condition and retry. Other solvent claims remain independent. If aggregate quote reserves are deficient, block all money-moving paths, expose reserve state and investigate. No preferred claimant, silent write-down or socialized loss rule.

## 7. Pricing algorithm

Build a small, pure Rust math module. Use a fixed array of three local value records and a slot index. No Soroban host calls inside pricing loops. Sort once by descending price, then ascending slot. Write the resulting quantities back by slot index. Execution order is A/B/C, independent of the price order.

Let `F(M,q)` be the greatest total payment in quote atoms for exactly q whole units using mask M. For each eligible bid take the smaller of its capacity and the units still needed. If the final remainder is positive, return absence. Otherwise return the total and fills. Zero is allowed internally as a search sentinel only.

A quantity passes if each mask in `[6,5,3]` has a full fill with `F(M,q) ≥ q × floor_atoms`. The all-active outcome is useful for display but is never a substitute for the three exclusions.

```text
lo = 0
hi = requested
while lo < hi
    mid = lo + (hi - lo + 1) / 2       integer division
    if every exclusion passes at mid
        lo = mid
    else
        hi = mid - 1
return lo
```

The search is capped at 20 iterations for 1,000,000 units. Use a bounded loop or a demonstrably shrinking interval. For a positive result, recompute its worst total. When below request, the next quantity must fail at least one exclusion.

**Why this is correct.** With linear fixed prices and divisible buyer capacities in whole lots, replacing any lower-paying unit by an available higher-paying unit never lowers proceeds. The sorted marginal prices cannot rise, so average proceeds per unit cannot rise as size grows. The feasible quantities for each mask therefore form a prefix. Their intersection is also a prefix. Fixed fees, minimum fill sizes, tiered pricing or fractional rounding would require a new proof before reusing this search.

**Transfer bound.** For any sealed quantity the two highest-ranked bids must have enough combined capacity, since the scenario without the third-ranked buyer passed. With three available buyers the normal route uses at most two positive base transfers. With one loss only two bids survive. The pure matcher may nevertheless fill all three on a larger, unsealed quote.

**Worked boundary.** With A excluded and q between 400 and 1,000, proceeds are `3_920_000_000 + (q − 400) × 9_600_000` quote atoms. At 800, proceeds = 7,760,000,000. At 801, proceeds = 7,769,600,000 versus 7,769,700,000 required. The deficit is 100,000 atoms, exactly 0.01 tUSD.

## 8. Conservation and safety checks

| ID | Must hold after every successful call |
| --- | --- |
| I1 | Each funded bid's deposit equals cash spent plus cash already refunded plus remaining cash. No negative component. |
| I2 | Global `Owed` equals the sum of all slot remainders across all orders. The quote SAC balance covers `Owed`. Unsolicited transfers change only surplus. |
| I3 | For a successful sale, positive fills belong to active buyers, sum to exactly the sealed size and never exceed their individual caps. |
| I4 | Seller base debit equals buyer base credits. Quote payout equals summed bid costs, escrow debit and reduction in `Owed`. |
| I5 | Receipt proceeds meet both the sealed floor and the signed minimum. No more than one receipt per key. |
| I6 | An escrow slot may fund once. A claim can return only an existing positive remainder to its original buyer. |
| I7 | No trade, cancellation or funding after deadline. Expiry cannot occur before it. A claim never depends on seller cooperation. |
| I8 | Every failed invocation leaves contract business state and trade-token balances unchanged. Prior transactions, fees, sequence numbers and diagnostic traces are outside this claim. |

Use typed SAC calls against the pinned pair only. Make changes and interactions within one top-level invocation. Never catch a failed transfer and return success. Avoid public callbacks, arbitrary targets or a user-selected destination. Use a host test with a failing final transfer to demonstrate rollback. No oracle, NAV or USD parity assumption enters the math.

## 9. Errors and events

Use `#[contracterror]` with explicit `#[repr(u32)]` discriminants. Keep numeric values stable. Distinguish native Soroban auth, SAC and host errors from application errors. Missing signatures can fail at the host before a contract error is returned.

| Stable code | Meaning |
| --- | --- |
| 1 BadPair · 2 BadParty · 3 BadKey | Unsupported pair, conflicting participants or zero nonce |
| 4 AlreadyExists · 5 NotFound · 6 WrongPhase | Key and lifecycle errors |
| 7 BadDeadline · 8 DeadlinePassed · 9 TooEarly | Invalid or mismatched signed expiry, late action or premature expiry |
| 10 BadSlot · 11 BadQty · 12 BadPrice | Slot, amount or price outside defined bounds |
| 13 SlotFunded · 14 Incomplete · 15 Ineligible | Duplicate funding, missing bids or failed eligibility when all are required |
| 16 UnsafeSize · 17 NoCoverage · 18 RouteChanged | Exceeds computed capacity, invalid live survivor set or fill, signed mask mismatch |
| 19 BadMinimum · 20 NoRefund · 21 ShortInventory | Invalid total minimum, missing or zero claim, insufficient seller balance |
| 22 Arithmetic · 23 Insolvent · 24 BadDelta | Checked arithmetic failure, broken reserves, unexpected observed quote movement |

Use lower snake case topics through typed events. Use the event name, seller address and nonce as separate topics. Add the slot as the fourth topic for funding and claims. Avoid dumping an entire order. Event payloads below exclude the indexed key and optional indexed slot.

| Topic | Payload |
| --- | --- |
| `opened` | requested, floor_atoms, expires_at |
| `funded` | buyer, cap, px_atoms, deposited_atoms, with slot |
| `sealed` | qty, q_max, floor_total, worst_atoms |
| `settled` | mask, fills, out_atoms, settled_at |
| `cancelled` · `expired` | ledger timestamp |
| `claimed` | buyer, refund_atoms, with slot |

An RPC simulation failure is not an on-chain event. Use the persisted order as the status authority. Keep a client-side mapping for typed errors and unclassified host failures without inventing receipts.

## 10. Implementation references

- [Network versions](https://developers.stellar.org/docs/networks/software-versions) and [Rust SDK 30 crate](https://docs.rs/soroban-sdk/30.0.0/soroban_sdk/) for builds and supported targets.
- [Asset controls](https://developers.stellar.org/docs/tokens/control-asset-access), [SAC](https://developers.stellar.org/docs/tokens/stellar-asset-contract) and [authorization example](https://developers.stellar.org/docs/build/smart-contracts/example-contracts/auth).
- [Atomic swap example](https://developers.stellar.org/docs/build/smart-contracts/example-contracts/atomic-swap) and [simulation and footprints](https://developers.stellar.org/docs/learn/fundamentals/contract-development/contract-interactions/transaction-simulation).
- [State archival and restoration](https://developers.stellar.org/docs/learn/fundamentals/contract-development/storage/state-archival) and [testing guidance](https://developers.stellar.org/docs/build/guides/testing/fuzzing).

Before release, reconcile compiled ABI, errors, event decoding and fixture deltas against this specification and [the acceptance suite](docs/ACCEPTANCE.md).
