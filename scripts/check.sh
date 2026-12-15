#!/usr/bin/env bash
# Run every local verification gate from AGENTS.md and stop at the first failure.
# Usage: scripts/check.sh
set -euo pipefail
cd "$(dirname "$0")/.."

step() { printf '\n==> %s\n' "$*"; }

step "offline arithmetic reference"
python3 tools/check_vectors.py

step "cargo fmt --check"
cargo fmt --all -- --check

step "cargo clippy (deny warnings)"
cargo clippy --workspace --all-targets --locked -- -D warnings

step "cargo test"
cargo test --workspace --locked

step "stellar contract build"
if command -v stellar >/dev/null 2>&1; then
  stellar contract build --locked
  wasm="$(cargo metadata --format-version 1 --no-deps | python3 -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')/wasm32v1-none/release/exitfloor.wasm"
  ls -l "$wasm"
  sha256sum "$wasm"
else
  echo "BLOCKED: stellar CLI not found; Wasm build not checked" >&2
  exit 2
fi

printf '\nAll gates passed.\n'
