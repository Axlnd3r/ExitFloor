#!/usr/bin/env python3
"""Check every transaction hash in a testnet evidence file against Horizon.

Usage: python3 tools/verify_testnet_evidence.py evidence/testnet-<run>.md
Standard library only. Read-only: it never submits anything.
"""

from __future__ import annotations

import json
import re
import sys
import urllib.error
import urllib.request

HORIZON = "https://horizon-testnet.stellar.org"


def fetch(tx_hash: str) -> dict | None:
    req = urllib.request.Request(
        f"{HORIZON}/transactions/{tx_hash}", headers={"User-Agent": "exitfloor-evidence-check"}
    )
    try:
        with urllib.request.urlopen(req, timeout=20) as resp:
            return json.load(resp)
    except urllib.error.HTTPError as exc:
        if exc.code == 404:
            return None
        raise


def main() -> int:
    if len(sys.argv) != 2:
        print(__doc__)
        return 2
    text = open(sys.argv[1], encoding="utf-8").read()
    hashes = list(dict.fromkeys(re.findall(r"/tx/([0-9a-f]{64})", text)))
    bad = 0
    for h in hashes:
        tx = fetch(h)
        if tx is None:
            print(f"MISSING  {h}")
            bad += 1
        elif not tx.get("successful"):
            print(f"FAILED   {h} ledger {tx.get('ledger')}")
            bad += 1
        else:
            print(f"OK       {h} ledger {tx['ledger']} {tx['created_at']}")
    print(f"{'PASS' if bad == 0 else 'FAIL'}  {len(hashes) - bad}/{len(hashes)} transactions successful in testnet ledgers")
    return 0 if bad == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
