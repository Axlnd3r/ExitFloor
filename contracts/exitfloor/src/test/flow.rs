//! The README treasury story end to end, plus settlement routes and isolation.
use super::*;
use crate::events::SettledEvent;
use crate::{Error, Fills, Phase, Plan, Reserves, Scenarios, Seal};
use soroban_sdk::{testutils::Events as _, Event as _};
use std::println;

#[test]
fn quote_bounds_the_treasury_at_800() {
    let w = World::new();
    let key = w.treasury(1);
    let s = w.ef.quote(&key);
    assert_eq!(
        s.at_request,
        Scenarios {
            normal: Some(9_860_000_000),
            no_a: Some(9_680_000_000),
            no_b: Some(9_780_000_000),
            no_c: Some(9_860_000_000),
        }
    );
    assert_eq!(s.q_max, 800);
    assert_eq!(s.worst_at_max, Some(7_760_000_000));
}

#[test]
fn seal_rejects_801_and_accepts_800() {
    let w = World::new();
    let key = w.treasury(1);
    assert_eq!(w.ef.try_seal(&key, &801), Err(Ok(Error::UnsafeSize)));
    assert_eq!(w.ef.order(&key).unwrap().phase, Phase::Funding);
    let seal = w.ef.seal(&key, &800);
    assert_eq!(
        seal,
        Seal {
            qty: 800,
            q_max: 800,
            floor_total: 7_760_000_000,
            worst_atoms: 7_760_000_000,
            sealed_at: T0,
        }
    );
    let order = w.ef.order(&key).unwrap();
    assert_eq!(order.phase, Phase::Sealed);
    assert_eq!(order.seal(), Some(&seal));
    assert_eq!(order.receipt(), None);
    // The seller keeps the asset; nothing is escrowed on the base side.
    assert_eq!(w.base_bal(&w.seller), 1_000 * SCALE);
    assert_eq!(w.base_bal(&w.id), 0);
}

#[test]
fn revoked_a_rejects_stale_route_then_b_and_c_settle() {
    let w = World::new();
    let key = w.treasury(1);
    w.ef.seal(&key, &800);
    let stale = w.ef.preview(&key, &800, &7);
    assert_eq!(
        stale,
        Plan {
            mask: 7,
            fills: Fills {
                a: 600,
                b: 200,
                c: 0
            },
            out_atoms: 7_900_000_000,
        }
    );

    w.set_base_auth(0, false);
    assert_eq!(
        w.ef.try_settle(&key, &800, &7, &7_900_000_000),
        Err(Ok(Error::RouteChanged))
    );
    let fresh = w.ef.preview(&key, &800, &7);
    assert_eq!(
        fresh,
        Plan {
            mask: 6,
            fills: Fills {
                a: 0,
                b: 400,
                c: 400
            },
            out_atoms: 7_760_000_000,
        }
    );
    let receipt = w.ef.settle(&key, &800, &6, &7_760_000_000);
    assert_eq!(receipt.plan, fresh);
    assert_eq!(receipt.settled_at, T0);
    let last = w.env.events().all().filter_by_contract(&w.id);
    assert_eq!(
        last.events().last(),
        Some(
            &SettledEvent {
                seller: w.seller.clone(),
                nonce: 1,
                mask: 6,
                fills: fresh.fills.clone(),
                out_atoms: 7_760_000_000,
                left: 0,
                settled_at: T0,
            }
            .to_xdr(&w.env, &w.id)
        )
    );

    assert_eq!(w.base_bal(&w.seller), 200 * SCALE);
    assert_eq!(w.base_bal(&w.buyers[0]), 0);
    assert_eq!(w.base_bal(&w.buyers[1]), 400 * SCALE);
    assert_eq!(w.base_bal(&w.buyers[2]), 400 * SCALE);
    assert_eq!(w.quote_bal(&w.seller), 7_760_000_000);
    assert_eq!(
        w.ef.reserves(),
        Reserves {
            owed_atoms: 7_860_000_000,
            balance_atoms: 7_860_000_000,
        }
    );

    // A is still revoked for tBILL but recovers its tUSD.
    assert_eq!(w.ef.claim(&key, &0), 5_940_000_000);
    assert_eq!(w.ef.try_claim(&key, &1), Err(Ok(Error::NoRefund)));
    assert_eq!(w.ef.claim(&key, &2), 1_920_000_000);
    assert_eq!(w.quote_bal(&w.buyers[0]), 5_940_000_000);
    assert_eq!(w.quote_bal(&w.buyers[1]), 0);
    assert_eq!(w.quote_bal(&w.buyers[2]), 1_920_000_000);
    assert_eq!(
        w.ef.reserves(),
        Reserves {
            owed_atoms: 0,
            balance_atoms: 0,
        }
    );
}

#[test]
fn all_active_route_fills_a_then_b_and_min_out_is_a_bound() {
    let w = World::new();
    let key = w.treasury(1);
    w.ef.seal(&key, &800);
    // A lower signed minimum inside [floor_total, out] is allowed; the payout
    // is still the full plan amount.
    let r = w.ef.settle(&key, &800, &7, &7_800_000_000);
    assert_eq!(
        r.plan.fills,
        Fills {
            a: 600,
            b: 200,
            c: 0
        }
    );
    assert_eq!(r.plan.out_atoms, 7_900_000_000);
    assert_eq!(w.quote_bal(&w.seller), 7_900_000_000);
    assert_eq!(w.base_bal(&w.buyers[0]), 600 * SCALE);
    assert_eq!(w.base_bal(&w.buyers[1]), 200 * SCALE);
    assert_eq!(
        w.try_claim_all(&key),
        [None, Some(1_960_000_000), Some(5_760_000_000)]
    );
    assert_eq!(w.ef.reserves().owed_atoms, 0);
}

#[test]
fn signed_minimum_must_sit_between_floor_and_plan() {
    let w = World::new();
    let key = w.treasury(1);
    w.ef.seal(&key, &800);
    w.set_base_auth(0, false);
    assert_eq!(
        w.ef.try_settle(&key, &800, &6, &7_759_999_999),
        Err(Ok(Error::BadMinimum))
    );
    assert_eq!(
        w.ef.try_settle(&key, &800, &6, &7_760_000_001),
        Err(Ok(Error::BadMinimum))
    );
    w.ef.settle(&key, &800, &6, &7_760_000_000);
}

#[test]
fn two_missing_permissions_have_no_coverage() {
    let w = World::new();
    let key = w.treasury(1);
    w.ef.seal(&key, &800);
    w.set_base_auth(0, false);
    w.set_base_auth(1, false);
    assert_eq!(w.ef.try_preview(&key, &800, &7), Err(Ok(Error::NoCoverage)));
    assert_eq!(
        w.ef.try_settle(&key, &800, &4, &7_760_000_000),
        Err(Ok(Error::NoCoverage))
    );
    // Restoring one permission restores a one-exclusion route.
    w.set_base_auth(1, true);
    assert_eq!(w.ef.preview(&key, &800, &7).mask, 6);
}

#[test]
fn seller_losing_eligibility_or_inventory_blocks_settlement() {
    let w = World::new();
    let key = w.treasury(1);
    w.ef.seal(&key, &800);
    w.base.admin.set_authorized(&w.seller, &false);
    assert_eq!(w.ef.try_preview(&key, &800, &7), Err(Ok(Error::Ineligible)));
    w.base.admin.set_authorized(&w.seller, &true);
    w.base.token.burn(&w.seller, &(201 * SCALE));
    assert_eq!(
        w.ef.try_preview(&key, &800, &7),
        Err(Ok(Error::ShortInventory))
    );
}

#[test]
fn two_simultaneous_orders_keep_cash_isolated() {
    let w = World::new();
    let k1 = w.treasury(1);
    let k2 = w.open(2, 100, 9_000_000);
    w.fund(&k2, 0, 100, 10_000_000);
    w.fund(&k2, 1, 100, 9_500_000);
    w.fund(&k2, 2, 100, 9_200_000);
    assert_eq!(w.ef.reserves().owed_atoms, 15_620_000_000 + 2_870_000_000);

    w.ef.seal(&k1, &800);
    w.ef.seal(&k2, &100);
    let r2 = w.ef.settle(&k2, &100, &7, &1_000_000_000);
    assert_eq!(r2.plan.fills, Fills { a: 100, b: 0, c: 0 });
    // Order 1 is untouched by order 2's settlement.
    assert_eq!(w.ef.order(&k1).unwrap().phase, Phase::Sealed);
    let r1 = w.ef.settle(&k1, &800, &7, &7_900_000_000);
    assert_eq!(
        r1.plan.fills,
        Fills {
            a: 600,
            b: 200,
            c: 0
        }
    );
    assert_eq!(w.base_bal(&w.seller), 100 * SCALE);

    // Owed equals the sum of every slot remainder across both orders.
    let owed = w.remaining(&k1) + w.remaining(&k2);
    assert_eq!(
        w.ef.reserves(),
        Reserves {
            owed_atoms: owed,
            balance_atoms: owed,
        }
    );
    assert_eq!(w.ef.claim(&k2, &1), 950_000_000);
    assert_eq!(w.remaining(&k1), 1_960_000_000 + 5_760_000_000);
    w.try_claim_all(&k1);
    w.try_claim_all(&k2);
    assert_eq!(
        w.ef.reserves(),
        Reserves {
            owed_atoms: 0,
            balance_atoms: 0,
        }
    );
}

/// One-command local demo (`scripts/demo.sh`). Prints the README story.
#[test]
fn demo_treasury_story() {
    let w = World::new();
    let tusd = |atoms: i128| std::format!("{}.{:07}", atoms / SCALE, atoms % SCALE);
    println!("\n== ExitFloor local demo (Soroban host test, not a network run) ==");
    println!("Seller holds 1000 tBILL, floor 0.97 tUSD average, request 1000.");
    let key = w.treasury(1);
    println!(
        "Funded A 600 @ 0.99, B 400 @ 0.98, C 600 @ 0.96 -> escrow {} tUSD",
        tusd(w.ef.reserves().balance_atoms)
    );
    let s = w.ef.quote(&key);
    println!(
        "quote: q_max = {} units, worst one-exclusion proceeds = {} tUSD",
        s.q_max,
        tusd(s.worst_at_max.unwrap())
    );
    println!(
        "seal(801) -> {:?}",
        w.ef.try_seal(&key, &801).unwrap_err().unwrap()
    );
    let seal = w.ef.seal(&key, &800);
    println!("seal(800) -> floor_total {} tUSD", tusd(seal.floor_total));
    w.set_base_auth(0, false);
    println!("Issuer revokes A's tBILL authorization.");
    println!(
        "settle(mask 7, old plan) -> {:?}",
        w.ef.try_settle(&key, &800, &7, &7_900_000_000)
            .unwrap_err()
            .unwrap()
    );
    let plan = w.ef.preview(&key, &800, &7);
    println!(
        "preview -> mask {} fills A {} B {} C {} out {} tUSD",
        plan.mask,
        plan.fills.a,
        plan.fills.b,
        plan.fills.c,
        tusd(plan.out_atoms)
    );
    w.ef.settle(&key, &800, &plan.mask, &plan.out_atoms);
    println!(
        "settled: seller tUSD {}, seller tBILL left {}, B tBILL {}, C tBILL {}",
        tusd(w.quote_bal(&w.seller)),
        w.base_bal(&w.seller) / SCALE,
        w.base_bal(&w.buyers[1]) / SCALE,
        w.base_bal(&w.buyers[2]) / SCALE
    );
    let claims = w.try_claim_all(&key);
    println!(
        "claims: A {} tUSD, B {:?}, C {} tUSD",
        tusd(claims[0].unwrap()),
        claims[1],
        tusd(claims[2].unwrap())
    );
    let r = w.ef.reserves();
    println!(
        "reserves after claims: owed {} balance {}",
        r.owed_atoms, r.balance_atoms
    );
    assert_eq!(r.owed_atoms, 0);
    assert_eq!(claims, [Some(5_940_000_000), None, Some(1_920_000_000)]);
}

impl World<'_> {
    /// Claim every slot; `None` where nothing is owed.
    pub fn try_claim_all(&self, key: &OrderKey) -> [Option<i128>; 3] {
        core::array::from_fn(|slot| match self.ef.try_claim(key, &(slot as u32)) {
            Ok(Ok(v)) => Some(v),
            Err(Ok(Error::NoRefund)) => None,
            other => panic!("unexpected claim result {other:?}"),
        })
    }

    /// Sum of slot remainders of one order.
    pub fn remaining(&self, key: &OrderKey) -> i128 {
        let book = self.ef.order(key).unwrap().book;
        [book.a, book.b, book.c]
            .iter()
            .map(|s| s.bid().map_or(0, |b| b.remaining_atoms))
            .sum()
    }
}
