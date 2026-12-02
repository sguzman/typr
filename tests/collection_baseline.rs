use std::collections::{BTreeMap, BTreeSet};

use typr::ast::{EqMode, Expr};
use typr::env::{Env, seed_builtins};
use typr::facts::{EvalResult, eval_expr};
use typr::parser::parse_expr_str;
use typr::query::{equivalent, normalize_expr};
use typr::repl::handle_command;
use typr::typecheck::type_of_expr;

fn concrete(env: &Env, expr: &Expr) -> Vec<i64> {
    match eval_expr(env, expr).unwrap() {
        EvalResult::Value(values) => values,
        other => panic!("expected concrete values, got {other:?}"),
    }
}

fn counts(values: &[i64]) -> BTreeMap<i64, usize> {
    let keys: BTreeSet<_> = values.iter().copied().collect();
    keys.into_iter()
        .map(|key| (key, values.iter().filter(|&&v| v == key).count()))
        .collect()
}

fn support(values: &[i64]) -> BTreeSet<i64> {
    values.iter().copied().collect()
}

#[test]
fn baseline_equality_matches_independent_oracles() {
    let mut env = Env::default();
    seed_builtins(&mut env);
    handle_command(&mut env, ":fn zero Nat Nat").unwrap();
    handle_command(&mut env, ":body zero (mul 0)").unwrap();
    let mut cases = Vec::new();
    for a in 0..=3 {
        for b in 0..=3 {
            let range = format!("(range {a} {b})");
            for source in [
                range.clone(),
                format!("(map double {range})"),
                format!("(map zero {range})"),
                format!("(unique (map zero {range}))"),
                format!("(canon (map add1 {range}))"),
            ] {
                let expr = parse_expr_str(&source).unwrap();
                let values = concrete(&env, &expr);
                cases.push((expr, values));
            }
        }
    }
    for (lhs, lv) in &cases {
        for (rhs, rv) in &cases {
            let same_support = support(lv) == support(rv);
            for (mode, expected) in [
                (EqMode::Syntactic, lhs == rhs),
                (EqMode::Semantic, lv == rv),
                (EqMode::Permutation, counts(lv) == counts(rv)),
                (EqMode::Set, same_support),
                (EqMode::Canonical, same_support),
            ] {
                assert_eq!(
                    equivalent(&env, mode, lhs, rhs).unwrap(),
                    Some(expected),
                    "{mode:?}: {lhs} vs {rhs}"
                );
            }
        }
    }
}

#[test]
fn baseline_constructor_normalization_preserves_sequence_and_type() {
    let mut env = Env::default();
    seed_builtins(&mut env);
    handle_command(&mut env, ":fn zero Nat Nat").unwrap();
    handle_command(&mut env, ":body zero (mul 0)").unwrap();
    for base in [
        "(range 0 4)",
        "(range 2 1)",
        "(map zero (range 0 4))",
        "(map double (range 0 4))",
    ] {
        for a in ["sort", "unique", "canon"] {
            for b in ["sort", "unique", "canon"] {
                for c in ["sort", "unique", "canon"] {
                    let expr = parse_expr_str(&format!("({a} ({b} ({c} {base})))")).unwrap();
                    let normal = normalize_expr(&expr);
                    assert_eq!(normalize_expr(&normal), normal);
                    assert_eq!(
                        type_of_expr(&env, &expr).unwrap(),
                        type_of_expr(&env, &normal).unwrap()
                    );
                    assert_eq!(concrete(&env, &expr), concrete(&env, &normal));
                }
            }
        }
    }
}

#[test]
fn baseline_symbolic_and_type_boundaries() {
    let mut env = Env::default();
    handle_command(&mut env, ":fn opaque Nat Nat").unwrap();
    handle_command(&mut env, ":fn flag Nat Bool").unwrap();
    let opaque = parse_expr_str("(map opaque (range 0 4))").unwrap();
    let large = parse_expr_str("(range 0 100001)").unwrap();
    for expr in [&opaque, &large] {
        assert_eq!(
            equivalent(&env, EqMode::Semantic, expr, expr).unwrap(),
            Some(true)
        );
        assert_eq!(
            equivalent(&env, EqMode::Canonical, expr, expr).unwrap(),
            Some(true)
        );
    }
    let generic = parse_expr_str("(map flag (range 0 4))").unwrap();
    assert_eq!(
        equivalent(&env, EqMode::Set, &generic, &opaque).unwrap(),
        Some(false)
    );
    let invalid = parse_expr_str("(sort (map flag (range 0 4)))").unwrap();
    assert!(equivalent(&env, EqMode::Canonical, &invalid, &invalid).is_err());
    let lhs = parse_expr_str("(unique (unique (map flag (range 0 4))))").unwrap();
    let rhs = parse_expr_str("(unique (map flag (range 0 4)))").unwrap();
    assert_eq!(
        equivalent(&env, EqMode::Canonical, &lhs, &rhs).unwrap(),
        Some(true)
    );
}
