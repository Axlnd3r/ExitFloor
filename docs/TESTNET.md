# Testnet playbook (M6)

**Status: executed once** on 15 December 2026 by `scripts/testnet-demo.sh`, which automates the steps below. Record: [evidence/testnet-20261215075822.md](../evidence/testnet-20261215075822.md). Run on Stellar **testnet** with disposable identities and synthetic assets. Never mainnet, never real assets.

Record each step in [EVIDENCE.md](../EVIDENCE.md) as one of: *RPC simulation* (no ledger change) or *transaction in ledger* (hash, ledger, explorer link).

## 0. Preconditions

```sh
stellar --version                     # expect 30.0.1
stellar network ls                    # testnet must be listed
stellar contract build --locked       # record the Wasm hash printed here
```

The testnet passphrase must be `Test SDF Network ; September 2015`. Abort if a command resolves to any other network.

## 1. Disposable identities

Secret keys stay in the CLI config directory. Do not print them, paste them into chat or commit `.stellar/`.

```sh
for n in ef-deployer ef-bill-issuer ef-usd-issuer ef-seller ef-buyer-a ef-buyer-b ef-buyer-c; do
  stellar keys generate "$n" --network testnet --fund
done
BILL_ISSUER=$(stellar keys address ef-bill-issuer)
USD_ISSUER=$(stellar keys address ef-usd-issuer)
SELLER=$(stellar keys address ef-seller)
A=$(stellar keys address ef-buyer-a); B=$(stellar keys address ef-buyer-b); C=$(stellar keys address ef-buyer-c)
TBILL="tBILL:$BILL_ISSUER"; TUSD="tUSD:$USD_ISSUER"
```

Neither issuer is ever a seller or buyer.

## 2. Asset policy

tBILL requires and can revoke authorization. Set both flags **before** any trustline exists. tUSD keeps no flags, no clawback and no fees.

```sh
stellar tx new set-options --source-account ef-bill-issuer --network testnet --set-required --set-revocable

for who in ef-seller ef-buyer-a ef-buyer-b ef-buyer-c; do
  stellar tx new change-trust --source-account "$who" --network testnet --line "$TBILL"
  stellar tx new change-trust --source-account "$who" --network testnet --line "$TUSD"
done

for addr in "$SELLER" "$A" "$B" "$C"; do
  stellar tx new set-trustline-flags --source-account ef-bill-issuer --network testnet \
    --trustor "$addr" --asset "$TBILL" --set-authorize
done
```

Issue the fixture balances (amounts in 7-decimal atoms):

```sh
stellar tx new payment --source-account ef-bill-issuer --network testnet --destination "$SELLER" --asset "$TBILL" --amount 10000000000
stellar tx new payment --source-account ef-usd-issuer  --network testnet --destination "$A" --asset "$TUSD" --amount 5940000000
stellar tx new payment --source-account ef-usd-issuer  --network testnet --destination "$B" --asset "$TUSD" --amount 3920000000
stellar tx new payment --source-account ef-usd-issuer  --network testnet --destination "$C" --asset "$TUSD" --amount 5760000000
```

## 3. SACs and the contract

```sh
stellar contract asset deploy --asset "$TBILL" --source-account ef-deployer --network testnet --alias tbill
stellar contract asset deploy --asset "$TUSD"  --source-account ef-deployer --network testnet --alias tusd
BASE=$(stellar contract id asset --asset "$TBILL" --network testnet)
QUOTE=$(stellar contract id asset --asset "$TUSD" --network testnet)

stellar contract deploy --wasm <target-dir>/wasm32v1-none/release/exitfloor.wasm \
  --source-account ef-deployer --network testnet --alias exitfloor \
  -- --base "$BASE" --quote "$QUOTE"
```

The deployer verifies that `BASE` and `QUOTE` are the canonical SAC IDs derived from asset code, issuer and network. `decimals()` or a symbol does not prove identity. Record both IDs and the issuer flags.

## 4. Scenario

Open and every funding call must land within one hour, since the contract allows `expires_at ≤ now + 3600`. Use ledger time, not a local clock, when close to the limit.

```sh
EXP=$(( $(date +%s) + 3000 ))
KEY="{\"seller\":\"$SELLER\",\"nonce\":1}"
inv() { src=$1; shift; stellar contract invoke --id exitfloor --network testnet --source-account "$src" -- "$@"; }

inv ef-seller open --key "$KEY" \
  --terms "{\"buyers\":{\"a\":\"$A\",\"b\":\"$B\",\"c\":\"$C\"},\"requested\":1000,\"floor_atoms\":\"9700000\",\"expires_at\":$EXP}"
inv ef-buyer-a fund --key "$KEY" --slot 0 --cap 600 --px_atoms 9900000 --expires_at "$EXP"
inv ef-buyer-b fund --key "$KEY" --slot 1 --cap 400 --px_atoms 9800000 --expires_at "$EXP"
inv ef-buyer-c fund --key "$KEY" --slot 2 --cap 600 --px_atoms 9600000 --expires_at "$EXP"

inv ef-seller quote --key "$KEY"                 # expect q_max 800, worst 7760000000
inv ef-seller seal --key "$KEY" --qty 801        # expect Error(Contract, #16) UnsafeSize
inv ef-seller seal --key "$KEY" --qty 800
```

These argument names were confirmed by the recorded run.

Revoke A with the real issuer, then show the stale route failing and the fresh route settling:

```sh
stellar tx new set-trustline-flags --source-account ef-bill-issuer --network testnet \
  --trustor "$A" --asset "$TBILL" --clear-authorize

inv ef-seller settle --key "$KEY" --expected_mask 7 --min_out_atoms 7900000000   # expect #18 RouteChanged
inv ef-seller preview --key "$KEY"                                                # expect mask 6, B 400, C 400, 7760000000
inv ef-seller settle --key "$KEY" --expected_mask 6 --min_out_atoms 7760000000

inv ef-deployer claim --key "$KEY" --slot 0     # A receives 594 tUSD while still revoked for tBILL
inv ef-deployer claim --key "$KEY" --slot 2     # C receives 192 tUSD
inv ef-deployer claim --key "$KEY" --slot 1     # expect #20 NoRefund
inv ef-deployer reserves                        # expect owed 0, balance 0
```

A rejected call usually fails in simulation and never reaches the ledger. Record it as an RPC simulation result.

## 5. Evidence to collect

- Network passphrase, CLI version, Wasm hash, contract ID, both SAC IDs, issuer flags.
- Hash and ledger of every included transaction, with `https://stellar.expert/explorer/testnet/tx/<hash>`.
- Final balances: seller 200 tBILL and 776 tUSD, B 400 tBILL, C 400 tBILL, A 594 tUSD, C 192 tUSD.
- The simulation errors for `seal(801)`, the stale mask-7 settle and the B claim.

## 6. Diagnostics

| Symptom | Likely cause |
| --- | --- |
| `Error(Contract, #8)` | Deadline reached. Open a new order with a fresh nonce |
| `Error(Contract, #15)` at quote or seal | A buyer or the seller is not authorized for tBILL |
| `Error(Contract, #18)` | Live route differs from the signed mask. Preview again and re-sign |
| `Error(Contract, #10/#11/#13)` from a transfer | SAC balance, deauthorized or missing trustline. SAC codes share this number space with contract codes |
| Archived entry | Restore with the CLI, then simulate again |
