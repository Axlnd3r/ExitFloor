#!/usr/bin/env bash
# M6: run the README story on Stellar TESTNET with disposable identities and
# synthetic assets, and write an evidence summary.
#
#   bash scripts/testnet-demo.sh
#
# Needs Stellar CLI 30.0.1, curl and python3. Creates seven new identities in
# the CLI config directory (secret keys stay there and are never printed).
# Writes evidence/testnet-<run>.md (committable) and evidence/raw/<run>.log
# (raw CLI output, git-ignored). Never targets mainnet.
set -uo pipefail
cd "$(dirname "$0")/.."

NET=testnet
PASSPHRASE="Test SDF Network ; September 2015"
HORIZON=https://horizon-testnet.stellar.org
EXPLORER=https://stellar.expert/explorer/testnet
RUN=${RUN:-$(date -u +%Y%m%d%H%M%S)}
OUT=evidence/testnet-$RUN.md
RAW=evidence/raw/$RUN.log
mkdir -p evidence/raw
: >"$RAW"

die() { echo "ABORT: $*" | tee -a "$OUT" >&2; exit 1; }
row() { echo "| $1 | $2 | $3 | $4 |" >>"$OUT"; }
links() {
  local h s=""
  for h in $1; do s="$s[\`${h:0:12}…\`]($EXPLORER/tx/$h) "; done
  echo "${s:-—}"
}

# step LABEL KIND cmd...   KIND: tx | sim | expect:<code>
step() {
  local label=$1 kind=$2; shift 2
  local err out code hashes result
  err=$(mktemp)
  echo "### $label :: $*" >>"$RAW"
  out=$("$@" 2>"$err"); code=$?
  cat "$err" >>"$RAW"; echo "stdout: $out" >>"$RAW"
  hashes=$(grep -oiE 'transaction(:| hash is)? *[0-9a-f]{64}|/tx/[0-9a-f]{64}' "$err" | grep -oE '[0-9a-f]{64}' | awk '!seen[$0]++' | tr '\n' ' ')
  result=$(echo "$out" | tr '\n' ' ' | sed 's/ *$//' | cut -c1-160)
  case $kind in
    expect:*)
      local want=${kind#expect:}
      if [ $code -ne 0 ] && grep -q "Error(Contract, #$want)" "$err"; then
        row "$label" "RPC simulation, rejected as expected" "\`Error(Contract, #$want)\`" "—"
        rm -f "$err"; LAST=""; return 0
      fi
      rm -f "$err"; die "$label: expected Error(Contract, #$want), got exit $code: $result"
      ;;
  esac
  if [ $code -ne 0 ]; then
    tail -5 "$err" >&2; rm -f "$err"; die "$label failed (exit $code)"
  fi
  rm -f "$err"
  if [ "$kind" = sim ]; then
    row "$label" "RPC simulation (read)" "\`$result\`" "—"
  else
    [ -n "$hashes" ] || die "$label: no transaction hash in CLI output"
    if [ -n "$result" ]; then result="\`$result\`"; else result=ok; fi
    row "$label" "Transaction in ledger" "$result" "$(links "$hashes")"
  fi
  LAST=$out
}

ledger_time() {
  curl -s "$HORIZON/ledgers?order=desc&limit=1" |
    python3 -c 'import sys,json,datetime;r=json.load(sys.stdin)["_embedded"]["records"][0];print(int(datetime.datetime.fromisoformat(r["closed_at"].replace("Z","+00:00")).timestamp()))'
}

# ------------------------------------------------------------------ preflight
command -v stellar >/dev/null || die "stellar CLI not found"
VERSION=$(stellar --version | head -1)
stellar network health --network "$NET" >/dev/null 2>&1 || die "testnet RPC unhealthy"
WASM_DIR=$(cargo metadata --format-version 1 --no-deps | python3 -c 'import json,sys;print(json.load(sys.stdin)["target_directory"])')
stellar contract build --locked >>"$RAW" 2>&1 || die "build failed"
WASM=$WASM_DIR/wasm32v1-none/release/exitfloor.wasm
WASM_HASH=$(sha256sum "$WASM" | cut -d' ' -f1)

cat >"$OUT" <<EOF
# Testnet run $RUN

- Network: \`$NET\`, passphrase \`$PASSPHRASE\`
- CLI: \`$VERSION\`
- Wasm SHA-256: \`$WASM_HASH\`
- Script: \`scripts/testnet-demo.sh\`. Identities and assets are disposable and synthetic.

"Transaction in ledger" rows carry explorer links. "RPC simulation" rows changed nothing on chain.

| Step | Kind | Result | Transactions |
| --- | --- | --- | --- |
EOF

# ---------------------------------------------------------------- identities
P=ef-$RUN
for n in deployer bill-issuer usd-issuer seller buyer-a buyer-b buyer-c; do
  stellar keys generate "$P-$n" --network "$NET" --fund >>"$RAW" 2>&1 || die "could not create or fund $n"
done
addr() { stellar keys address "$P-$1"; }
BILL_ISSUER=$(addr bill-issuer); USD_ISSUER=$(addr usd-issuer)
SELLER=$(addr seller); A=$(addr buyer-a); B=$(addr buyer-b); C=$(addr buyer-c)
TBILL="tBILL:$BILL_ISSUER"; TUSD="tUSD:$USD_ISSUER"
row "Create and fund 7 identities via friendbot" "Testnet faucet" "seller \`$SELLER\`" "—"

# -------------------------------------------------------------- asset policy
step "tBILL issuer sets auth required + revocable" tx \
  stellar tx new set-options --source-account "$P-bill-issuer" --network "$NET" --set-required --set-revocable
for who in seller buyer-a buyer-b buyer-c; do
  step "$who trusts tBILL" tx stellar tx new change-trust --source-account "$P-$who" --network "$NET" --line "$TBILL"
  step "$who trusts tUSD" tx stellar tx new change-trust --source-account "$P-$who" --network "$NET" --line "$TUSD"
done
for who in seller buyer-a buyer-b buyer-c; do
  step "Issuer authorizes $who for tBILL" tx stellar tx new set-trustline-flags --source-account "$P-bill-issuer" \
    --network "$NET" --trustor "$(addr "$who")" --asset "$TBILL" --set-authorize
done
step "Issue 1,000 tBILL to seller" tx stellar tx new payment --source-account "$P-bill-issuer" --network "$NET" \
  --destination "$SELLER" --asset "$TBILL" --amount 10000000000
step "Issue 594 tUSD to A" tx stellar tx new payment --source-account "$P-usd-issuer" --network "$NET" \
  --destination "$A" --asset "$TUSD" --amount 5940000000
step "Issue 392 tUSD to B" tx stellar tx new payment --source-account "$P-usd-issuer" --network "$NET" \
  --destination "$B" --asset "$TUSD" --amount 3920000000
step "Issue 576 tUSD to C" tx stellar tx new payment --source-account "$P-usd-issuer" --network "$NET" \
  --destination "$C" --asset "$TUSD" --amount 5760000000

# ------------------------------------------------------- SACs and contract
step "Deploy tBILL SAC" tx stellar contract asset deploy --asset "$TBILL" --source-account "$P-deployer" --network "$NET"
BASE=$(stellar contract id asset --asset "$TBILL" --network "$NET")
[ "$LAST" = "$BASE" ] || die "tBILL SAC id mismatch: deployed $LAST, canonical $BASE"
step "Deploy tUSD SAC" tx stellar contract asset deploy --asset "$TUSD" --source-account "$P-deployer" --network "$NET"
QUOTE=$(stellar contract id asset --asset "$TUSD" --network "$NET")
[ "$LAST" = "$QUOTE" ] || die "tUSD SAC id mismatch: deployed $LAST, canonical $QUOTE"
step "Upload and deploy Outro" tx stellar contract deploy --wasm "$WASM" --source-account "$P-deployer" \
  --network "$NET" -- --base "$BASE" --quote "$QUOTE"
CID=$LAST
[[ $CID == C* ]] || die "unexpected contract id: $CID"

inv() { local src=$1; shift; stellar contract invoke --id "$CID" --network "$NET" --source-account "$P-$src" -- "$@"; }
sac() { local id=$1; shift; stellar contract invoke --id "$id" --network "$NET" --source-account "$P-deployer" --send no -- "$@"; }

# ------------------------------------------------------------------ scenario
NOW=$(ledger_time) || die "could not read ledger time"
EXP=$((NOW + 2700))
KEY="{\"seller\":\"$SELLER\",\"nonce\":1}"
TERMS="{\"buyers\":{\"a\":\"$A\",\"b\":\"$B\",\"c\":\"$C\"},\"requested\":1000,\"floor_atoms\":\"9700000\",\"expires_at\":$EXP}"

step "Seller opens order (1,000 units, floor 0.97, deadline $EXP)" tx inv seller open --key "$KEY" --terms "$TERMS"
step "A funds 600 @ 0.99" tx inv buyer-a fund --key "$KEY" --slot 0 --cap 600 --px_atoms 9900000 --expires_at "$EXP"
step "B funds 400 @ 0.98" tx inv buyer-b fund --key "$KEY" --slot 1 --cap 400 --px_atoms 9800000 --expires_at "$EXP"
step "C funds 600 @ 0.96" tx inv buyer-c fund --key "$KEY" --slot 2 --cap 600 --px_atoms 9600000 --expires_at "$EXP"
step "quote" sim inv seller quote --key "$KEY"
step "seal(801)" expect:16 inv seller seal --key "$KEY" --qty 801
step "seal(800)" tx inv seller seal --key "$KEY" --qty 800
step "preview while A is authorized" sim inv seller preview --key "$KEY" --qty 800 --mask 7
step "tBILL issuer revokes A" tx stellar tx new set-trustline-flags --source-account "$P-bill-issuer" \
  --network "$NET" --trustor "$A" --asset "$TBILL" --clear-authorize
step "settle with stale mask 7" expect:18 inv seller settle --key "$KEY" --qty 800 --expected_mask 7 --min_out_atoms 7900000000
step "preview after revocation" sim inv seller preview --key "$KEY" --qty 800 --mask 7
step "settle mask 6, minimum 776 tUSD" tx inv seller settle --key "$KEY" --qty 800 --expected_mask 6 --min_out_atoms 7760000000
step "claim A (still revoked for tBILL)" tx inv deployer claim --key "$KEY" --slot 0
step "claim C" tx inv deployer claim --key "$KEY" --slot 2
step "claim B" expect:20 inv deployer claim --key "$KEY" --slot 1
step "reserves" sim inv deployer reserves

# ------------------------------------------------------------ final balances
for pair in "seller tBILL $BASE $SELLER" "seller tUSD $QUOTE $SELLER" "A tBILL $BASE $A" "A tUSD $QUOTE $A" \
            "B tBILL $BASE $B" "B tUSD $QUOTE $B" "C tBILL $BASE $C" "C tUSD $QUOTE $C" "escrow tUSD $QUOTE $CID"; do
  set -- $pair
  step "Balance $1 $2 (atoms)" sim sac "$3" balance --id "$4"
done

cat >>"$OUT" <<EOF

## Identifiers

| Item | Value |
| --- | --- |
| Outro contract | [\`$CID\`]($EXPLORER/contract/$CID) |
| tBILL SAC (base) | [\`$BASE\`]($EXPLORER/contract/$BASE) |
| tUSD SAC (quote) | [\`$QUOTE\`]($EXPLORER/contract/$QUOTE) |
| tBILL issuer | \`$BILL_ISSUER\` |
| tUSD issuer | \`$USD_ISSUER\` |
| Seller | \`$SELLER\` |
| Buyers A, B, C | \`$A\`, \`$B\`, \`$C\` |
EOF
python3 tools/verify_testnet_evidence.py "$OUT" || die "Horizon does not confirm every transaction"
echo "DONE  $OUT"
echo "CONTRACT $CID"
