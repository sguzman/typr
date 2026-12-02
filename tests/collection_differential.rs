use std::collections::{BTreeMap, BTreeSet};

use typr::ast::{EqMode, Expr};
use typr::env::{Env, seed_builtins};
use typr::facts::{EvalResult, eval_expr};
use typr::parser::{parse_expr_str, parse_query_str};
use typr::query::{answer_query, equivalent, normalize_typed};
use typr::repl::handle_command;

fn values(env: &Env, expr: &Expr) -> Vec<i64> {
    match eval_expr(env, expr).unwrap() {
        EvalResult::Value(v) => v,
        other => panic!("expected concrete evaluation, got {other:?}"),
    }
}

fn multiplicities(xs: &[i64]) -> BTreeMap<i64, usize> {
    let mut counts = BTreeMap::new();
    for x in xs {
        *counts.entry(*x).or_insert(0) += 1;
    }
    counts
}

fn support(xs: &[i64]) -> BTreeSet<i64> {
    xs.iter().copied().collect()
}

#[test]
fn contextual_rewrites_agree_with_concrete_relations_and_facts() {
    let mut env = Env::default();
    seed_builtins(&mut env);
    for command in [
        ":fn zero Nat Nat",
        ":body zero (mul 0)",
        ":compose h double add1",
        ":identity i Nat",
    ] {
        handle_command(&mut env, command).unwrap();
    }
    for base in ["(range 0 3)", "(range 2 1)", "(range 3 3)"] {
        let mut cases = Vec::new();
        for name in ["zero", "double", "h", "i"] {
            let mapped = format!("(map {name} {base})");
            for source in [
                mapped.clone(),
                format!("(sort {mapped})"),
                format!("(unique {mapped})"),
                format!("(canon {mapped})"),
                format!("(map h (unique {mapped}))"),
                format!("(unique (map h {mapped}))"),
                format!("(map zero (sort {mapped}))"),
                format!("(map add1 (map double {mapped}))"),
                format!("(map h {mapped})"),
            ] {
                let expr = parse_expr_str(&source).unwrap();
                let actual = values(&env, &expr);
                let normal = normalize_typed(&env, &expr).unwrap();
                assert_eq!(values(&env, &normal), actual);
                assert_eq!(normalize_typed(&env, &normal).unwrap(), normal);
                let sorted = actual.windows(2).all(|w| w[0] <= w[1]);
                let unique = support(&actual).len() == actual.len();
                for (prefix, expected) in [
                    ("all even", actual.iter().all(|v| v % 2 == 0)),
                    ("all odd", actual.iter().all(|v| v % 2 != 0)),
                    ("any even", actual.iter().any(|v| v % 2 == 0)),
                    ("any odd", actual.iter().any(|v| v % 2 != 0)),
                    ("is sorted", sorted),
                    ("is unique", unique),
                    ("is canonical", sorted && unique),
                ] {
                    let query = parse_query_str(&format!("({prefix} {source})")).unwrap();
                    assert_eq!(answer_query(&env, &query).unwrap(), Some(expected));
                }
                cases.push((expr, actual));
            }
        }
        for (lhs, lv) in &cases {
            for (rhs, rv) in &cases {
                let same_support = support(lv) == support(rv);
                for (mode, expected) in [
                    (EqMode::Syntactic, lhs == rhs),
                    (EqMode::Semantic, lv == rv),
                    (
                        EqMode::Permutation,
                        multiplicities(lv) == multiplicities(rv),
                    ),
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
}

#[test]
fn mathematical_equality_is_distinct_from_bounded_evaluation() {
    let mut env = Env::default();
    seed_builtins(&mut env);
    let large = parse_expr_str("(range 0 100001)").unwrap();
    let sorted = parse_expr_str("(sort (range 0 100001))").unwrap();
    let different = parse_expr_str("(range 1 100002)").unwrap();
    assert!(matches!(
        eval_expr(&env, &large).unwrap(),
        EvalResult::ResourceLimited(_)
    ));
    assert_eq!(
        equivalent(&env, EqMode::Permutation, &large, &sorted).unwrap(),
        Some(true)
    );
    assert_eq!(
        equivalent(&env, EqMode::Semantic, &large, &different).unwrap(),
        None
    );
    let overflow =
        parse_expr_str("(map add1 (range 9223372036854775807 9223372036854775807))").unwrap();
    assert!(eval_expr(&env, &overflow).is_err());
    assert_eq!(
        equivalent(&env, EqMode::Semantic, &overflow, &overflow).unwrap(),
        Some(true)
    );
    let singleton = parse_expr_str("(range 0 0)").unwrap();
    assert!(equivalent(&env, EqMode::Semantic, &overflow, &singleton).is_err());
}
