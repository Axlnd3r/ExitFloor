#!/usr/bin/env bash
# Build the contracts and the local ledger, then run the browser's sale and its Blend
# liquidation against them.
# Usage: scripts/e2e.sh   (needs Rust, Stellar CLI 30.0.1 and `npm ci` in web/)
set -euo pipefail
cd "$(dirname "$0")/.."

target() { cargo metadata --format-version 1 --no-deps "$@" | python3 -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])'; }

if [ -z "${EXITFLOOR_WASM_DIR:-}" ]; then
  stellar contract build --locked
  EXITFLOOR_WASM_DIR="$(target)/wasm32v1-none/release"
fi
cargo build --locked --manifest-path tools/localnet/Cargo.toml
EXITFLOOR_LOCALNET_BIN="$(target --manifest-path tools/localnet/Cargo.toml)/debug/exitfloor-localnet"
export EXITFLOOR_WASM_DIR EXITFLOOR_LOCALNET_BIN
cd web && node --test e2e/live-sale.mjs e2e/liquidation.mjs
