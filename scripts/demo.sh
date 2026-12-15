#!/usr/bin/env bash
# One-command local demo: the offline model check, then the README story run
# against the real contract inside the Soroban host test environment.
# No network, no keys. Usage: scripts/demo.sh
set -euo pipefail
cd "$(dirname "$0")/.."
python3 tools/check_vectors.py
cargo test --locked -p exitfloor --lib demo_treasury_story -- --nocapture --test-threads=1
