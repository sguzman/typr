//! Characterization tests for the original implementation.
//! These deliberately assert legacy defects, not desired semantics.
//! Replace each with a positive regression when repairing the relevant issue.
use typr::ast::{FuncProp, Op, Ty};
use typr::env::{Env, FuncSpec, seed_builtins};
use typr::facts::{EvalResult, eval_expr};
use typr::parser::{parse_expr_str, parse_query_str};
use typr::query::answer_query;
use typr::repl::handle_command;
use typr::typecheck::type_of_expr;

fn env() -> Env {
    let mut env = Env::default();
    seed_builtins(&mut env);
    env
}

fn query(env: &Env, text: &str) -> Result<Option<bool>, String> {
    answer_query(env, &parse_query_str(text).unwrap())
}

#[test]
fn s1_signed_values_mislabeled_as_nat() {
    let env = env();
    let expr = parse_expr_str("(range -2 2)").unwrap();
    assert_eq!(
        type_of_expr(&env, &expr).unwrap(),
        Ty::List(Box::new(Ty::Nat))
    );
    assert_eq!(
        query(&env, "(is sorted (map square (range -2 2)))").unwrap(),
        Some(true)
    );
    assert_eq!(
        eval_expr(&env, &parse_expr_str("(map square (range -2 2))").unwrap()).unwrap(),
        EvalResult::Value(vec![4, 1, 0, 1, 4])
    );
}

#[test]
fn s2_conflicting_assumptions_accepted() {
    let mut env = env();
    handle_command(&mut env, ":prop double produces_odd").unwrap();
    assert!(env.funcs["double"].props.contains(&FuncProp::ProducesOdd));
    assert_eq!(
        query(&env, "(all odd (map double (range 1 2)))").unwrap(),
        Some(true)
    );
}

#[test]
fn s3_nonnumeric_signature_can_have_arithmetic_body() {
    let mut env = env();
    handle_command(&mut env, ":fn flag Nat Bool").unwrap();
    handle_command(&mut env, ":body flag (mul 2)").unwrap();
    assert_eq!(
        query(&env, "(all even (map flag (range 1 2)))").unwrap(),
        Some(true)
    );
    assert_eq!(
        eval_expr(&env, &parse_expr_str("(map flag (range 1 2))").unwrap()).unwrap(),
        EvalResult::Value(vec![2, 4])
    );
}

#[test]
fn s4_empty_map_and_max_endpoint() {
    let mut env = env();
    env.funcs
        .insert("opaque".into(), FuncSpec::new(Ty::Nat, Ty::Nat));
    assert_eq!(
        eval_expr(&env, &parse_expr_str("(map opaque (range 2 1))").unwrap()).unwrap(),
        EvalResult::Unknown
    );
    let max = parse_expr_str("(range 9223372036854775807 9223372036854775807)").unwrap();
    assert!(eval_expr(&env, &max).is_err());
}

#[test]
fn s5_symbolic_uncertainty_becomes_resource_error() {
    let mut env = env();
    env.funcs.insert("opaque".into(), FuncSpec::new(Ty::Nat, Ty::Nat));
    assert!(query(&env, "(any even (map opaque (range 1 100001)))").is_err());
}

#[test]
fn s7_compound_signature_parser_rejects_valid_types() {
    let mut env = env();
    assert!(handle_command(&mut env, ":fn f (List Nat) (List Nat)").is_err());
}

#[test]
fn s1_negative_arithmetic_body_is_accepted() {
    let mut env = env();
    let mut spec = FuncSpec::new(Ty::Nat, Ty::Nat);
    spec.body = Some(Op::Add(-1));
    env.funcs.insert("pred".into(), spec);
    assert_eq!(
        eval_expr(&env, &parse_expr_str("(map pred (range 0 0))").unwrap()).unwrap(),
        EvalResult::Value(vec![-1])
    );
}
