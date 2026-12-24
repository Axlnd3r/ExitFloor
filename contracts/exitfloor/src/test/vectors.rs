//! Golden data from spec/vectors.json, unchanged, through both the pure math
//! and the deployed-in-host contract.
use super::*;
use crate::math::{self, Lot};
use crate::{Error, Fills, Plan};
use serde_json::Value;
use std::{string::String, vec::Vec};

const VECTORS: &str = include_str!("../../../../spec/vectors.json");

fn int(v: &Value) -> i128 {
    v.as_str()
        .expect("large integers are strings")
        .parse()
        .expect("integer")
}

fn opt(v: &Value) -> Option<i128> {
    if v.is_null() {
        None
    } else {
        Some(int(v))
    }
}

fn u(v: &Value) -> u32 {
    u32::try_from(v.as_u64().expect("small integer")).expect("u32")
}

struct BookCase {
    name: String,
    requested: u32,
    floor: i128,
    lots: [Lot; 3],
    expect: Value,
}

fn books() -> Vec<BookCase> {
    let root: Value = serde_json::from_str(VECTORS).expect("valid JSON");
    root["books"]
        .as_array()
        .expect("books")
        .iter()
        .map(|b| {
            let bids = b["bids"].as_array().expect("bids");
            assert_eq!(bids.len(), 3);
            BookCase {
                name: b["name"].as_str().unwrap().into(),
                requested: u(&b["requested"]),
                floor: int(&b["floor_atoms"]),
                lots: core::array::from_fn(|i| Lot {
                    cap: u(&bids[i]["cap"]),
                    px: int(&bids[i]["px_atoms"]),
                }),
                expect: b["expect"].clone(),
            }
        })
        .collect()
}

#[test]
fn vectors_match_pure_math() {
    let all = books();
    assert_eq!(all.len(), 7);
    for b in &all {
        let e = &b.expect;
        let o = math::outcomes(&b.lots, b.requested).unwrap();
        let at = &e["at_request"];
        assert_eq!(o.normal, opt(&at["normal"]), "{} normal", b.name);
        assert_eq!(o.no_a, opt(&at["no_a"]), "{} no_a", b.name);
        assert_eq!(o.no_b, opt(&at["no_b"]), "{} no_b", b.name);
        assert_eq!(o.no_c, opt(&at["no_c"]), "{} no_c", b.name);
        let q = math::q_max(&b.lots, b.requested, b.floor).unwrap();
        assert_eq!(q, u(&e["q_max"]), "{} q_max", b.name);
        if q > 0 {
            assert_eq!(math::worst(&b.lots, q).unwrap(), opt(&e["worst_at_max"]));
        }
        if q < b.requested {
            assert_eq!(
                math::passes(&b.lots, q + 1, b.floor),
                Ok(false),
                "{}",
                b.name
            );
        }
        for bnd in e["boundary"].as_array().unwrap() {
            let qty = u(&bnd["qty"]);
            assert_eq!(
                math::passes(&b.lots, qty, b.floor).unwrap(),
                bnd["passes"].as_bool().unwrap()
            );
            let mask = u(&bnd["worst_mask"]);
            assert_eq!(
                math::proceeds(&b.lots, mask, qty).unwrap(),
                opt(&bnd["worst_atoms"])
            );
            assert_eq!(
                math::cost(qty, b.floor).unwrap(),
                int(&bnd["required_atoms"])
            );
        }
        for s in e["settlements"].as_array().unwrap() {
            let a = math::best_fill(&b.lots, u(&s["mask"]), u(&s["qty"]))
                .unwrap()
                .unwrap();
            let fills: Vec<u32> = s["fills"].as_array().unwrap().iter().map(u).collect();
            assert_eq!(a.fills.as_slice(), fills.as_slice(), "{}", b.name);
            assert_eq!(a.total, int(&s["out_atoms"]));
        }
    }
}

#[test]
fn vectors_match_contract_settlements() {
    for b in books() {
        let e = &b.expect;
        let q_max = u(&e["q_max"]);
        // Fresh world per settlement so revocations do not leak across cases.
        let fresh = || {
            let w = World::new();
            if b.requested > 1_000 {
                w.base
                    .admin
                    .mint(&w.seller, &(i128::from(b.requested - 1_000) * SCALE));
            }
            let key = w.open(1, b.requested, b.floor);
            for (slot, lot) in b.lots.iter().enumerate() {
                w.fund(&key, slot as u32, lot.cap, lot.px);
            }
            let s = w.ef.quote(&key);
            assert_eq!(s.q_max, q_max, "{} quote", b.name);
            assert_eq!(s.worst_at_max, opt(&e["worst_at_max"]), "{} worst", b.name);
            assert_eq!(s.at_request.no_a, opt(&e["at_request"]["no_a"]));
            (w, key)
        };

        if q_max == 0 {
            let (w, key) = fresh();
            assert_eq!(w.ef.try_seal(&key, &1), Err(Ok(Error::UnsafeSize)));
            continue;
        }
        if q_max < b.requested {
            let (w, key) = fresh();
            assert_eq!(
                w.ef.try_seal(&key, &(q_max + 1)),
                Err(Ok(Error::UnsafeSize)),
                "{}",
                b.name
            );
        }
        for s in e["settlements"].as_array().unwrap() {
            let (w, key) = fresh();
            let qty = u(&s["qty"]);
            let mask = u(&s["mask"]);
            let out = int(&s["out_atoms"]);
            let seal = w.ef.seal(&key, &qty);
            assert_eq!(seal.floor_total, math::cost(qty, b.floor).unwrap());
            for slot in 0..3 {
                if mask & (1 << slot) == 0 {
                    w.set_base_auth(slot, false);
                }
            }
            let f: Vec<u32> = s["fills"].as_array().unwrap().iter().map(u).collect();
            let plan = Plan {
                mask,
                fills: Fills {
                    a: f[0],
                    b: f[1],
                    c: f[2],
                },
                out_atoms: out,
            };
            assert_eq!(w.ef.preview(&key, &qty, &7), plan, "{} mask {mask}", b.name);
            assert_eq!(w.ef.settle(&key, &qty, &mask, &out).plan, plan);
            assert_eq!(w.quote_bal(&w.seller), out);
            for (buyer, fill) in w.buyers.iter().zip(&f) {
                assert_eq!(w.base_bal(buyer), i128::from(*fill) * SCALE);
            }
            let refunds: Vec<Option<i128>> = s["refunds"]
                .as_array()
                .unwrap()
                .iter()
                .map(|r| Some(int(r)).filter(|v| *v > 0))
                .collect();
            assert_eq!(
                w.try_claim_all(&key).to_vec(),
                refunds,
                "{} refunds",
                b.name
            );
            assert_eq!(w.ef.reserves().owed_atoms, 0);
            assert_eq!(w.ef.reserves().balance_atoms, 0);
        }
    }
}
