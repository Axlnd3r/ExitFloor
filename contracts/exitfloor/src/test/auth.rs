//! Exact authorization trees (BLUEPRINT §5).
use super::*;
use crate::{Phase, Slot};
use soroban_sdk::{
    testutils::{AuthorizedFunction, AuthorizedInvocation, MockAuth, MockAuthInvoke},
    IntoVal, Symbol, Val, Vec as SorobanVec,
};
use std::vec;

fn transfer(
    w: &World,
    token: &Address,
    from: &Address,
    to: &Address,
    amount: i128,
) -> AuthorizedInvocation {
    AuthorizedInvocation {
        function: AuthorizedFunction::Contract((
            token.clone(),
            Symbol::new(&w.env, "transfer"),
            (from.clone(), to.clone(), amount).into_val(&w.env),
        )),
        sub_invocations: vec![],
    }
}

/// Treasury order sealed at 800 with A revoked, so the live route is B + C.
fn sealed_without_a(w: &World) -> OrderKey {
    let key = w.treasury(1);
    w.ef.seal(&key, &800);
    w.set_base_auth(0, false);
    key
}

#[test]
fn settle_tree_is_seller_root_with_two_exact_base_debits() {
    let w = World::new();
    let key = sealed_without_a(&w);
    w.ef.settle(&key, &800, &6, &7_760_000_000);
    // Only the seller signs. No maker signature at execution. The escrow
    // payout is a direct contract-authorized call and is not in the tree.
    assert_eq!(
        w.env.auths(),
        vec![(
            w.seller.clone(),
            AuthorizedInvocation {
                function: AuthorizedFunction::Contract((
                    w.id.clone(),
                    Symbol::new(&w.env, "settle"),
                    (key.clone(), 800u32, 6u32, 7_760_000_000i128).into_val(&w.env),
                )),
                sub_invocations: vec![
                    transfer(&w, &w.base.id, &w.seller, &w.buyers[1], 4_000_000_000),
                    transfer(&w, &w.base.id, &w.seller, &w.buyers[2], 4_000_000_000),
                ],
            }
        )]
    );
}

#[test]
fn settle_fails_without_either_seller_debit() {
    let w = World::new();
    let key = sealed_without_a(&w);
    let args: SorobanVec<Val> = (key.clone(), 800u32, 6u32, 7_760_000_000i128).into_val(&w.env);
    let to_b = MockAuthInvoke {
        contract: &w.base.id,
        fn_name: "transfer",
        args: (w.seller.clone(), w.buyers[1].clone(), 4_000_000_000i128).into_val(&w.env),
        sub_invokes: &[],
    };
    let to_c = MockAuthInvoke {
        contract: &w.base.id,
        fn_name: "transfer",
        args: (w.seller.clone(), w.buyers[2].clone(), 4_000_000_000i128).into_val(&w.env),
        sub_invokes: &[],
    };
    for partial in [[to_b.clone()], [to_c.clone()]] {
        let r =
            w.ef.mock_auths(&[MockAuth {
                address: &w.seller,
                invoke: &MockAuthInvoke {
                    contract: &w.id,
                    fn_name: "settle",
                    args: args.clone(),
                    sub_invokes: &partial,
                },
            }])
            .try_settle(&key, &800, &6, &7_760_000_000);
        assert!(r.is_err(), "settle must fail with a partial tree");
        assert_eq!(w.ef.order(&key).unwrap().phase, Phase::Sealed);
        assert_eq!(w.base_bal(&w.seller), 1_000 * SCALE);
    }
    let full = [to_b, to_c];
    let r =
        w.ef.mock_auths(&[MockAuth {
            address: &w.seller,
            invoke: &MockAuthInvoke {
                contract: &w.id,
                fn_name: "settle",
                args,
                sub_invokes: &full,
            },
        }])
        .try_settle(&key, &800, &6, &7_760_000_000);
    assert!(r.is_ok(), "exact tree must succeed: {r:?}");
}

#[test]
fn settle_signature_binds_mask_and_minimum() {
    let w = World::new();
    let key = w.treasury(1);
    w.ef.seal(&key, &800);
    let sub = [
        MockAuthInvoke {
            contract: &w.base.id,
            fn_name: "transfer",
            args: (w.seller.clone(), w.buyers[0].clone(), 6_000_000_000i128).into_val(&w.env),
            sub_invokes: &[],
        },
        MockAuthInvoke {
            contract: &w.base.id,
            fn_name: "transfer",
            args: (w.seller.clone(), w.buyers[1].clone(), 2_000_000_000i128).into_val(&w.env),
            sub_invokes: &[],
        },
    ];
    // Seller signed min 7.9e9; a relayer submits min 7.8e9.
    let r =
        w.ef.mock_auths(&[MockAuth {
            address: &w.seller,
            invoke: &MockAuthInvoke {
                contract: &w.id,
                fn_name: "settle",
                args: (key.clone(), 800u32, 7u32, 7_900_000_000i128).into_val(&w.env),
                sub_invokes: &sub,
            },
        }])
        .try_settle(&key, &800, &7, &7_800_000_000);
    assert!(r.is_err());
    assert_eq!(w.ef.order(&key).unwrap().phase, Phase::Sealed);
}

#[test]
fn fund_tree_is_buyer_root_with_exact_quote_deposit() {
    let w = World::new();
    let key = w.open(1, 1_000, FLOOR);
    w.quote.admin.mint(&w.buyers[1], &3_920_000_000);
    w.ef.fund(&key, &1, &400, &9_800_000, &DEADLINE);
    assert_eq!(
        w.env.auths(),
        vec![(
            w.buyers[1].clone(),
            AuthorizedInvocation {
                function: AuthorizedFunction::Contract((
                    w.id.clone(),
                    Symbol::new(&w.env, "fund"),
                    (key.clone(), 1u32, 400u32, 9_800_000i128, DEADLINE).into_val(&w.env),
                )),
                sub_invocations: vec![transfer(
                    &w,
                    &w.quote.id,
                    &w.buyers[1],
                    &w.id,
                    3_920_000_000
                )],
            }
        )]
    );
}

#[test]
fn fund_requires_the_stored_buyer() {
    let w = World::new();
    let key = w.open(1, 1_000, FLOOR);
    w.quote.admin.mint(&w.buyers[0], &5_940_000_000);
    // B tries to fund A's slot with A's money.
    let r =
        w.ef.mock_auths(&[MockAuth {
            address: &w.buyers[1],
            invoke: &MockAuthInvoke {
                contract: &w.id,
                fn_name: "fund",
                args: (key.clone(), 0u32, 600u32, 9_900_000i128, DEADLINE).into_val(&w.env),
                sub_invokes: &[],
            },
        }])
        .try_fund(&key, &0, &600, &9_900_000, &DEADLINE);
    assert!(r.is_err());
    assert_eq!(w.ef.order(&key).unwrap().book.a, Slot::Empty);
}

#[test]
fn buyers_cannot_seal_or_cancel() {
    let w = World::new();
    let key = w.treasury(1);
    let r =
        w.ef.mock_auths(&[MockAuth {
            address: &w.buyers[0],
            invoke: &MockAuthInvoke {
                contract: &w.id,
                fn_name: "cancel",
                args: (key.clone(),).into_val(&w.env),
                sub_invokes: &[],
            },
        }])
        .try_cancel(&key);
    assert!(r.is_err());
    let r =
        w.ef.mock_auths(&[MockAuth {
            address: &w.buyers[0],
            invoke: &MockAuthInvoke {
                contract: &w.id,
                fn_name: "seal",
                args: (key.clone(), 800u32).into_val(&w.env),
                sub_invokes: &[],
            },
        }])
        .try_seal(&key, &800);
    assert!(r.is_err());
    assert_eq!(w.ef.order(&key).unwrap().phase, Phase::Funding);
}

#[test]
fn seal_signature_binds_quantity() {
    let w = World::new();
    let key = w.treasury(1);
    let r =
        w.ef.mock_auths(&[MockAuth {
            address: &w.seller,
            invoke: &MockAuthInvoke {
                contract: &w.id,
                fn_name: "seal",
                args: (key.clone(), 700u32).into_val(&w.env),
                sub_invokes: &[],
            },
        }])
        .try_seal(&key, &800);
    assert!(r.is_err());
}

#[test]
fn expire_and_claim_need_no_signature() {
    let w = World::new();
    let key = w.treasury(1);
    w.env.set_auths(&[]);
    w.set_time(DEADLINE);
    w.ef.expire(&key);
    assert_eq!(w.ef.claim(&key, &0), 5_940_000_000);
    assert_eq!(w.quote_bal(&w.buyers[0]), 5_940_000_000);
}
