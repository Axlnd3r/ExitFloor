#!/usr/bin/env python3
"""Offline arithmetic reference for ExitFloor.

Standard library only, Python 3.10+. The contract never calls this file.
It checks spec/vectors.json with methods that do not reuse the contract's
greedy matcher or binary search:

* optimal proceeds come from enumerating LP vertices (each active bid is
  empty, full, or the single partial bid), and for small sizes also from
  enumerating every integer allocation;
* q_max comes from a linear scan of sizes, and the scan also proves the
  passing sizes form a prefix;
* the canonical route (descending price, then ascending slot) is checked to be
  optimal, and refunds, payout and deposits must reconcile exactly.

It also runs an exhaustive sweep over small books that compares the spec's
binary search with the linear scan.

This is a model check. It does not call Stellar or prove on-chain execution.
"""

from __future__ import annotations

import itertools
import json
import pathlib
import sys
from dataclasses import dataclass

SLOTS = ("A", "B", "C")
ALL = 0b111
EXCLUSIONS = (0b110, 0b101, 0b011)
SCENARIO_MASKS = (("normal", 0b111), ("no_a", 0b110), ("no_b", 0b101), ("no_c", 0b011))
MAX_QTY = 1_000_000
MAX_PX = 100_000_000_000
SCAN_LIMIT = 5_000
ENUM_LIMIT = 60


@dataclass(frozen=True)
class Bid:
    cap: int
    px: int


class Counter:
    allocation_checks = 0


def fail(book: str, msg: str) -> None:
    raise AssertionError(f"{book}: {msg}")


def opt_int(v):
    return None if v is None else int(v)


# ---------------------------------------------------------------- optimum


def optimum_vertex(bids: list[Bid], mask: int, q: int) -> int | None:
    """Best total payment for exactly q units, by LP vertex enumeration."""
    active = [i for i in range(3) if mask >> i & 1]
    best = None
    for states in itertools.product((0, 1, 2), repeat=len(active)):
        if states.count(2) > 1:
            continue
        total = 0
        used = 0
        partial = None
        for i, s in zip(active, states):
            if s == 1:
                used += bids[i].cap
                total += bids[i].cap * bids[i].px
            elif s == 2:
                partial = i
        rest = q - used
        if partial is None:
            if rest != 0:
                continue
        else:
            if rest < 0 or rest > bids[partial].cap:
                continue
            total += rest * bids[partial].px
        Counter.allocation_checks += 1
        if best is None or total > best:
            best = total
    return best


def optimum_enumerate(bids: list[Bid], mask: int, q: int) -> int | None:
    """Best total payment by enumerating every integer allocation."""
    caps = [bids[i].cap if mask >> i & 1 else 0 for i in range(3)]
    best = None
    for fa in range(min(caps[0], q) + 1):
        for fb in range(min(caps[1], q - fa) + 1):
            fc = q - fa - fb
            if fc > caps[2]:
                continue
            Counter.allocation_checks += 1
            total = fa * bids[0].px + fb * bids[1].px + fc * bids[2].px
            if best is None or total > best:
                best = total
    return best


def canonical_route(bids: list[Bid], mask: int, q: int):
    """Routing rule from the blueprint: descending price, then ascending slot."""
    order = sorted((i for i in range(3) if mask >> i & 1), key=lambda i: (-bids[i].px, i))
    fills = [0, 0, 0]
    need = q
    total = 0
    for i in order:
        take = min(bids[i].cap, need)
        fills[i] = take
        total += take * bids[i].px
        need -= take
    if need > 0:
        return None
    return fills, total


def best(bids: list[Bid], mask: int, q: int, book: str) -> int | None:
    v = optimum_vertex(bids, mask, q)
    if q <= ENUM_LIMIT:
        e = optimum_enumerate(bids, mask, q)
        if e != v:
            fail(book, f"vertex {v} != enumeration {e} at mask {mask} q {q}")
    route = canonical_route(bids, mask, q)
    got = None if route is None else route[1]
    if got != v:
        fail(book, f"canonical route total {got} != optimum {v} at mask {mask} q {q}")
    return v


def passes(bids: list[Bid], q: int, floor: int, book: str) -> bool:
    need = q * floor
    ok = True
    for m in EXCLUSIONS:
        v = best(bids, m, q, book)
        if v is None or v < need:
            ok = False
    return ok


def worst(bids: list[Bid], q: int, book: str):
    """Smallest exclusion outcome; None counts as the worst. Ties keep 6, 5, 3 order."""
    worst_mask, worst_val = None, None
    for m in EXCLUSIONS:
        v = best(bids, m, q, book)
        if worst_mask is None:
            worst_mask, worst_val = m, v
            continue
        if worst_val is None:
            continue
        if v is None or v < worst_val:
            worst_mask, worst_val = m, v
    return worst_mask, worst_val


def binary_search_q_max(bids: list[Bid], requested: int, floor: int, book: str) -> int:
    lo, hi = 0, requested
    iterations = 0
    while lo < hi:
        iterations += 1
        mid = lo + (hi - lo + 1) // 2
        if passes(bids, mid, floor, book):
            lo = mid
        else:
            hi = mid - 1
    if iterations > 20:
        fail(book, f"binary search used {iterations} iterations")
    return lo


def scan_q_max(bids: list[Bid], requested: int, floor: int, book: str) -> int:
    results = [passes(bids, q, floor, book) for q in range(1, requested + 1)]
    q_max = 0
    for ok in results:
        if not ok:
            break
        q_max += 1
    if any(results[q_max:]):
        fail(book, "passing sizes are not a prefix")
    return q_max


# ---------------------------------------------------------------- vectors


def check_book(raw: dict) -> None:
    name = raw["name"]
    requested = raw["requested"]
    floor = int(raw["floor_atoms"])
    if not (1 <= requested <= MAX_QTY and 1 <= floor <= MAX_PX):
        fail(name, "request or floor out of v1 bounds")
    if [b["slot"] for b in raw["bids"]] != list(SLOTS):
        fail(name, "bids must be listed A, B, C")
    bids = []
    for b in raw["bids"]:
        bid = Bid(b["cap"], int(b["px_atoms"]))
        if not (1 <= bid.cap <= MAX_QTY and 1 <= bid.px <= MAX_PX):
            fail(name, f"bid {b['slot']} out of v1 bounds")
        if bid.cap * bid.px != int(b["deposit_atoms"]):
            fail(name, f"deposit for {b['slot']} is not cap x px")
        bids.append(bid)
    exp = raw["expect"]

    for label, mask in SCENARIO_MASKS:
        got = best(bids, mask, requested, name)
        if got != opt_int(exp["at_request"][label]):
            fail(name, f"at_request.{label}: got {got}, expected {exp['at_request'][label]}")
    if requested * floor != int(exp["required_at_request"]):
        fail(name, "required_at_request mismatch")

    if requested <= SCAN_LIMIT:
        q_max = scan_q_max(bids, requested, floor, name)
    else:
        q_max = exp["q_max"]
        breakpoints = {1, q_max, requested}
        for r in range(1, 4):
            for combo in itertools.combinations(bids, r):
                s = sum(b.cap for b in combo)
                breakpoints.update({s - 1, s, s + 1})
        for q in sorted(b for b in breakpoints if 1 <= b <= q_max):
            if not passes(bids, q, floor, name):
                fail(name, f"size {q} at or below q_max fails")
        if q_max < requested and passes(bids, q_max + 1, floor, name):
            fail(name, "q_max + 1 passes")
    bs = binary_search_q_max(bids, requested, floor, name)
    if q_max != exp["q_max"] or bs != q_max:
        fail(name, f"q_max scan {q_max}, binary {bs}, expected {exp['q_max']}")

    if q_max == 0:
        if exp["worst_at_max"] is not None or exp["floor_total_at_max"] is not None:
            fail(name, "q_max is zero, so worst and floor total must be null")
    else:
        _, w = worst(bids, q_max, name)
        if w != opt_int(exp["worst_at_max"]):
            fail(name, f"worst_at_max {w} != {exp['worst_at_max']}")
        if q_max * floor != int(exp["floor_total_at_max"]):
            fail(name, "floor_total_at_max mismatch")
        if w < q_max * floor:
            fail(name, "worst proceeds below floor at q_max")

    for bnd in exp["boundary"]:
        q = bnd["qty"]
        if passes(bids, q, floor, name) != bnd["passes"]:
            fail(name, f"boundary {q}: pass flag mismatch")
        m, v = worst(bids, q, name)
        if m != bnd["worst_mask"] or v != opt_int(bnd["worst_atoms"]):
            fail(name, f"boundary {q}: worst ({m}, {v}) mismatch")
        if q * floor != int(bnd["required_atoms"]):
            fail(name, f"boundary {q}: required mismatch")

    deposits = [b.cap * b.px for b in bids]
    for s in exp["settlements"]:
        q, mask, fills = s["qty"], s["mask"], s["fills"]
        if mask not in (7, 6, 5, 3):
            fail(name, f"settlement mask {mask} is not a valid live mask")
        if not (1 <= q <= q_max):
            fail(name, f"settlement size {q} was never sealable")
        route = canonical_route(bids, mask, q)
        if route is None or route[0] != fills:
            fail(name, f"settlement mask {mask}: route {route} != expected fills {fills}")
        if sum(fills) != q:
            fail(name, "fills do not sum to the sealed size")
        for i in range(3):
            if fills[i] > bids[i].cap or (fills[i] > 0 and not mask >> i & 1):
                fail(name, f"fill for {SLOTS[i]} exceeds cap or uses an excluded buyer")
        out = sum(fills[i] * bids[i].px for i in range(3))
        if out != int(s["out_atoms"]) or out != best(bids, mask, q, name):
            fail(name, f"settlement mask {mask}: out {out} mismatch or not optimal")
        if out < q * floor:
            fail(name, f"settlement mask {mask}: proceeds below sealed floor")
        refunds = [deposits[i] - fills[i] * bids[i].px for i in range(3)]
        if refunds != [int(r) for r in s["refunds"]] or min(refunds) < 0:
            fail(name, f"settlement mask {mask}: refunds {refunds} mismatch")
        if sum(deposits) != out + sum(refunds):
            fail(name, "conservation failed: deposits != payout + refunds")


def exhaustive_small_books() -> int:
    """Binary search must equal the linear scan on every small book."""
    cases = 0
    for caps in itertools.product(range(1, 4), repeat=3):
        for pxs in itertools.product(range(1, 4), repeat=3):
            bids = [Bid(c, p) for c, p in zip(caps, pxs)]
            for floor in range(1, 4):
                for requested in range(1, 8):
                    tag = f"small caps={caps} px={pxs} floor={floor} req={requested}"
                    if scan_q_max(bids, requested, floor, tag) != binary_search_q_max(
                        bids, requested, floor, tag
                    ):
                        fail(tag, "binary search disagrees with linear scan")
                    cases += 1
    return cases


def main() -> int:
    if sys.version_info < (3, 10):
        print("FAIL  Python 3.10 or newer is required", file=sys.stderr)
        return 2
    path = pathlib.Path(__file__).resolve().parent.parent / "spec" / "vectors.json"
    data = json.loads(path.read_text(encoding="utf-8"))
    books = data["books"]
    try:
        for raw in books:
            check_book(raw)
        book_checks = Counter.allocation_checks
        small = exhaustive_small_books()
    except AssertionError as exc:
        print(f"FAIL  {exc}", file=sys.stderr)
        return 1
    print(f"PASS  {len(books)} books / {book_checks} allocation checks")
    print(f"PASS  {small} small books: binary search equals linear scan")
    return 0


if __name__ == "__main__":
    sys.exit(main())
