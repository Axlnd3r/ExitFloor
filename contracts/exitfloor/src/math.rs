//! Pure pricing engine (BLUEPRINT §7). No Soroban host calls, no floats and
//! no unchecked money arithmetic. Every amount is an integer in atoms.

/// Atoms per whole token for both seven-decimal assets.
pub const SCALE: i128 = 10_000_000;
/// Largest requested size, bid capacity or sealed quantity in whole units.
pub const MAX_QTY: u32 = 1_000_000;
/// Largest price or floor in quote atoms per whole base unit.
pub const MAX_PX: i128 = 100_000_000_000;
/// All three buyers active.
pub const MASK_ALL: u32 = 0b111;
/// The three single-buyer exclusions: no A, no B, no C.
pub const EXCLUSIONS: [u32; 3] = [0b110, 0b101, 0b011];

/// Checked arithmetic failed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Overflow;

/// One funded bid as seen by the pricing engine, indexed by slot.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Lot {
    pub cap: u32,
    pub px: i128,
}

/// A full fill of an exact quantity: units per slot (A, B, C) and total payment.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Alloc {
    pub fills: [u32; 3],
    pub total: i128,
}

/// Outcomes at the requested size for all-active and each exclusion.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Outcomes {
    pub normal: Option<i128>,
    pub no_a: Option<i128>,
    pub no_b: Option<i128>,
    pub no_c: Option<i128>,
}

/// `qty × px` in quote atoms, or `qty × SCALE` in base atoms.
pub fn cost(qty: u32, px: i128) -> Result<i128, Overflow> {
    i128::from(qty).checked_mul(px).ok_or(Overflow)
}

/// Base atoms for a whole-unit quantity.
pub fn base_atoms(qty: u32) -> Result<i128, Overflow> {
    cost(qty, SCALE)
}

/// Slot indexes by descending price, then ascending slot.
pub fn rank(lots: &[Lot; 3]) -> [usize; 3] {
    let mut order = [0usize, 1, 2];
    // Insertion sort on three elements; stable, so equal prices keep slot order.
    let mut i = 1;
    while i < 3 {
        let mut j = i;
        while j > 0 && lots[order[j]].px > lots[order[j - 1]].px {
            order.swap(j, j - 1);
            j -= 1;
        }
        i += 1;
    }
    order
}

/// `F(M, q)`: greatest total payment for exactly `q` whole units using the
/// buyers in `mask`. `None` when the eligible capacity cannot fill `q`.
/// `q = 0` returns a zero allocation, which is only a search sentinel.
pub fn best_fill(lots: &[Lot; 3], mask: u32, q: u32) -> Result<Option<Alloc>, Overflow> {
    let mut fills = [0u32; 3];
    let mut need = q;
    let mut total: i128 = 0;
    for slot in rank(lots) {
        if need == 0 {
            break;
        }
        if mask & (1u32 << slot) == 0 {
            continue;
        }
        let take = lots[slot].cap.min(need);
        fills[slot] = take;
        total = total
            .checked_add(cost(take, lots[slot].px)?)
            .ok_or(Overflow)?;
        need -= take;
    }
    if need > 0 {
        return Ok(None);
    }
    Ok(Some(Alloc { fills, total }))
}

/// Proceeds under one mask, or `None` when it cannot fill `q`.
pub fn proceeds(lots: &[Lot; 3], mask: u32, q: u32) -> Result<Option<i128>, Overflow> {
    Ok(best_fill(lots, mask, q)?.map(|a| a.total))
}

/// `q` passes when every single exclusion fully fills it at or above `q × floor`.
pub fn passes(lots: &[Lot; 3], q: u32, floor: i128) -> Result<bool, Overflow> {
    let need = cost(q, floor)?;
    for mask in EXCLUSIONS {
        match proceeds(lots, mask, q)? {
            Some(total) if total >= need => {}
            _ => return Ok(false),
        }
    }
    Ok(true)
}

/// Smallest exclusion outcome at `q`; `None` if any exclusion cannot fill `q`.
pub fn worst(lots: &[Lot; 3], q: u32) -> Result<Option<i128>, Overflow> {
    let mut low: Option<i128> = None;
    for mask in EXCLUSIONS {
        let Some(total) = proceeds(lots, mask, q)? else {
            return Ok(None);
        };
        low = Some(match low {
            Some(l) if l <= total => l,
            _ => total,
        });
    }
    Ok(low)
}

/// Largest `q ≤ requested` that passes every exclusion (0 if none).
/// The passing sizes form a prefix (BLUEPRINT §7), so a binary search is exact.
/// For `requested ≤ 1_000_000` the loop runs at most 20 times.
pub fn q_max(lots: &[Lot; 3], requested: u32, floor: i128) -> Result<u32, Overflow> {
    let mut lo: u32 = 0;
    let mut hi: u32 = requested;
    while lo < hi {
        let mid = lo + (hi - lo).div_ceil(2);
        if passes(lots, mid, floor)? {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    Ok(lo)
}

/// Outcomes at a given size for all-active and each exclusion.
pub fn outcomes(lots: &[Lot; 3], q: u32) -> Result<Outcomes, Overflow> {
    Ok(Outcomes {
        normal: proceeds(lots, MASK_ALL, q)?,
        no_a: proceeds(lots, EXCLUSIONS[0], q)?,
        no_b: proceeds(lots, EXCLUSIONS[1], q)?,
        no_c: proceeds(lots, EXCLUSIONS[2], q)?,
    })
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use std::vec::Vec;

    fn treasury() -> [Lot; 3] {
        [
            Lot {
                cap: 600,
                px: 9_900_000,
            },
            Lot {
                cap: 400,
                px: 9_800_000,
            },
            Lot {
                cap: 600,
                px: 9_600_000,
            },
        ]
    }

    #[test]
    fn boundary_800_passes_801_fails() {
        let lots = treasury();
        let floor = 9_700_000;
        assert_eq!(q_max(&lots, 1_000, floor), Ok(800));
        assert_eq!(passes(&lots, 800, floor), Ok(true));
        assert_eq!(passes(&lots, 801, floor), Ok(false));
        assert_eq!(proceeds(&lots, 0b110, 800), Ok(Some(7_760_000_000)));
        assert_eq!(proceeds(&lots, 0b110, 801), Ok(Some(7_769_600_000)));
        assert_eq!(cost(801, floor), Ok(7_769_700_000));
        assert_eq!(worst(&lots, 800), Ok(Some(7_760_000_000)));
    }

    /// The worst case is to lose the buyer who pays the most, whatever its slot is.
    #[test]
    fn the_worst_case_is_found_in_every_slot() {
        let [a, b, c] = treasury();
        for lots in [[a, b, c], [b, a, c], [c, b, a]] {
            assert_eq!(worst(&lots, 800), Ok(Some(7_760_000_000)));
        }
    }

    #[test]
    fn ties_follow_slot_order_and_execution_is_by_slot() {
        let lots = [
            Lot { cap: 100, px: 5 },
            Lot { cap: 100, px: 7 },
            Lot { cap: 100, px: 7 },
        ];
        assert_eq!(rank(&lots), [1, 2, 0]);
        let a = best_fill(&lots, MASK_ALL, 150).unwrap().unwrap();
        assert_eq!(a.fills, [0, 100, 50]);
    }

    #[test]
    fn absence_is_not_zero() {
        let lots = [Lot { cap: 1, px: 1 }; 3];
        assert_eq!(best_fill(&lots, 0b110, 3), Ok(None));
        assert_eq!(worst(&lots, 3), Ok(None));
        assert_eq!(best_fill(&lots, 0b110, 0).unwrap().unwrap().total, 0);
    }

    #[test]
    fn upper_bounds_do_not_overflow() {
        let lots = [Lot {
            cap: MAX_QTY,
            px: MAX_PX,
        }; 3];
        assert_eq!(q_max(&lots, MAX_QTY, MAX_PX), Ok(MAX_QTY));
        assert_eq!(worst(&lots, MAX_QTY), Ok(Some(100_000_000_000_000_000)));
        assert_eq!(base_atoms(MAX_QTY), Ok(10_000_000_000_000));
    }

    #[test]
    fn overflow_is_reported_not_wrapped() {
        assert_eq!(cost(u32::MAX, i128::MAX), Err(Overflow));
    }

    /// Independent optimum: try every integer allocation.
    fn brute(lots: &[Lot; 3], mask: u32, q: u32) -> Option<i128> {
        let cap = |s: usize| if mask & (1 << s) != 0 { lots[s].cap } else { 0 };
        let mut best: Option<i128> = None;
        for fa in 0..=cap(0).min(q) {
            for fb in 0..=cap(1).min(q - fa) {
                let fc = q - fa - fb;
                if fc > cap(2) {
                    continue;
                }
                let t = i128::from(fa) * lots[0].px
                    + i128::from(fb) * lots[1].px
                    + i128::from(fc) * lots[2].px;
                best = Some(best.map_or(t, |b| b.max(t)));
            }
        }
        best
    }

    /// However a safe size is split into sales, and whichever single buyer is missing at each
    /// of them, every sale can be filled and all sales together meet the floor. That holds even
    /// if sales to one lone buyer come in between, as long as those meet the floor themselves.
    #[test]
    fn exhaustive_sale_sequences_never_miss_the_floor() {
        let mut sales = 0u64;
        for book in 0..1_728u32 {
            let digit = |place: u32, base: u32| book / place % base + 1;
            let caps = [digit(1, 3), digit(3, 3), digit(9, 3)];
            let px = [digit(27, 4), digit(108, 4), digit(432, 4)].map(i128::from);
            let lots: [Lot; 3] = core::array::from_fn(|i| Lot {
                cap: caps[i],
                px: px[i],
            });
            for floor in 1..=4i128 {
                let size = q_max(&lots, caps.iter().sum(), floor).unwrap();
                // Walk through every reachable state, given as the units sold to each buyer.
                let mut seen = [false; 64];
                let mut open = std::vec![[0u32; 3]];
                while let Some(sold) = open.pop() {
                    let id = (sold[0] + 4 * sold[1] + 16 * sold[2]) as usize;
                    if core::mem::replace(&mut seen[id], true) {
                        continue;
                    }
                    let done: u32 = sold.iter().sum();
                    let paid: i128 = (0..3).map(|i| i128::from(sold[i]) * px[i]).sum();
                    let left: [Lot; 3] = core::array::from_fn(|i| Lot {
                        cap: caps[i] - sold[i],
                        px: px[i],
                    });
                    for qty in 1..=size - done {
                        for mask in 1..=MASK_ALL {
                            let fill = best_fill(&left, mask, qty).unwrap();
                            let least = i128::from(done + qty) * floor - paid;
                            let meets = fill.is_some_and(|fill| fill.total >= least);
                            if mask.count_ones() > 1 {
                                assert!(meets, "{lots:?} {floor} {sold:?} {qty} {mask}");
                                sales += 1;
                            }
                            if let Some(Alloc { fills, .. }) = fill.filter(|_| meets) {
                                open.push(core::array::from_fn(|i| sold[i] + fills[i]));
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(sales, 320_224);
    }

    #[test]
    fn exhaustive_small_books_match_brute_force() {
        let mut cases = 0u32;
        for caps in 0..64u32 {
            let c = [caps % 4 + 1, caps / 4 % 4 + 1, caps / 16 % 4 + 1];
            for pxs in 0..64u32 {
                let p = [pxs % 4 + 1, pxs / 4 % 4 + 1, pxs / 16 % 4 + 1];
                let lots: [Lot; 3] = core::array::from_fn(|i| Lot {
                    cap: c[i],
                    px: i128::from(p[i]),
                });
                for q in 0..=13u32 {
                    for mask in [7u32, 6, 5, 3, 4, 2, 1] {
                        assert_eq!(proceeds(&lots, mask, q).unwrap(), brute(&lots, mask, q));
                    }
                }
                for floor in 1..=4i128 {
                    for requested in 1..=13u32 {
                        let scan: Vec<bool> = (1..=requested)
                            .map(|q| {
                                EXCLUSIONS.iter().all(|&m| {
                                    brute(&lots, m, q).is_some_and(|t| t >= i128::from(q) * floor)
                                })
                            })
                            .collect();
                        let k = scan.iter().take_while(|ok| **ok).count() as u32;
                        assert!(scan[k as usize..].iter().all(|ok| !ok), "not a prefix");
                        let got = q_max(&lots, requested, floor).unwrap();
                        assert_eq!(got, k, "lots {lots:?} floor {floor} req {requested}");
                        if got < requested {
                            assert_eq!(passes(&lots, got + 1, floor), Ok(false));
                        }
                        cases += 1;
                    }
                }
            }
        }
        assert_eq!(cases, 64 * 64 * 4 * 13);
    }
}
