//! Regression tests for defects identified during the original implementation audit.
use typr::ast::{FuncProp, Op, Ty};
use typr::env::{Env, FuncSpec, seed_builtins};
use typr::facts::{EvalResult, Tri, eval_expr, facts_of_expr};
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
fn s1_negative_ranges_rejected() {
    let env = env();
    for source in ["(range -2 2)", "(range 2 -1)"] {
        let expr = parse_expr_str(source).unwrap();
        assert!(type_of_expr(&env, &expr).is_err());
        assert!(eval_expr(&env, &expr).is_err());
    }
    assert_eq!(
        query(&env, "(is sorted (map square (range 0 2)))").unwrap(),
        Some(true)
    );
}

#[test]
fn s2_conflicting_assumptions_rejected_transactionally() {
    let mut env = env();
    assert!(handle_command(&mut env, ":prop double produces_odd").is_err());
    assert!(!env.funcs["double"].props.contains(&FuncProp::ProducesOdd));
    assert_eq!(
        query(&env, "(all odd (map double (range 1 2)))").unwrap(),
        Some(false)
    );
    handle_command(&mut env, ":fn opaque Nat Nat").unwrap();
    handle_command(&mut env, ":prop opaque produces_even").unwrap();
    assert!(handle_command(&mut env, ":prop opaque produces_odd").is_err());
    assert!(handle_command(&mut env, ":body opaque (add 1)").is_err());
    assert!(env.funcs["opaque"].body.is_none());
    handle_command(&mut env, ":body opaque (mul 2)").unwrap();
    assert!(handle_command(&mut env, ":body opaque (add 1)").is_err());
    assert_eq!(env.funcs["opaque"].body, Some(Op::Mul(2)));
}

#[test]
fn s2_direct_api_cannot_bypass_validation() {
    let mut env = env();
    let spec = env.funcs.get_mut("double").unwrap();
    spec.props.insert(FuncProp::ProducesOdd);
    assert!(query(&env, "(all odd (map double (range 1 2)))").is_err());
    let expr = parse_expr_str("(map double (range 1 2))").unwrap();
    assert!(eval_expr(&env, &expr).is_err());
}

#[test]
fn s2_assumptions_respect_signature_and_body() {
    let mut env = env();
    handle_command(&mut env, ":fn flag Nat Bool").unwrap();
    for prop in ["produces_even", "monotone", "injective"] {
        assert!(handle_command(&mut env, &format!(":prop flag {prop}")).is_err());
    }
    assert!(env.funcs["flag"].props.is_empty());
    handle_command(&mut env, ":fn constant Nat Nat").unwrap();
    handle_command(&mut env, ":body constant (mul 0)").unwrap();
    assert!(handle_command(&mut env, ":prop constant injective").is_err());
    handle_command(&mut env, ":prop constant monotone").unwrap();
}

#[test]
fn s3_opaque_nonnumeric_signatures_remain_typed() {
    let mut env = env();
    handle_command(&mut env, ":fn flag Nat Bool").unwrap();
    assert!(handle_command(&mut env, ":body flag (mul 2)").is_err());
    assert!(env.funcs["flag"].body.is_none());
    let expr = parse_expr_str("(map flag (range 1 2))").unwrap();
    assert_eq!(
        type_of_expr(&env, &expr).unwrap(),
        Ty::List(Box::new(Ty::Bool))
    );
    assert!(query(&env, "(all even (map flag (range 1 2)))").is_err());
    assert!(eval_expr(&env, &expr).is_err());
    env.funcs.get_mut("flag").unwrap().body = Some(Op::Mul(2));
    assert!(type_of_expr(&env, &expr).is_err());
}

#[test]
fn s4_empty_map_and_max_endpoint() {
    let mut env = env();
    env.funcs
        .insert("opaque".into(), FuncSpec::new(Ty::Nat, Ty::Nat));
    assert_eq!(
        eval_expr(&env, &parse_expr_str("(map opaque (range 2 1))").unwrap()).unwrap(),
        EvalResult::Value(vec![])
    );
    let max = parse_expr_str("(range 9223372036854775807 9223372036854775807)").unwrap();
    assert_eq!(
        eval_expr(&env, &max).unwrap(),
        EvalResult::Value(vec![i64::MAX])
    );
    for pred in ["sorted", "unique", "canonical"] {
        let source = format!("(is {pred} (map opaque (range 2 1)))");
        assert_eq!(query(&env, &source).unwrap(), Some(true));
    }
    assert_eq!(
        query(&env, "(all odd (map opaque (range 2 1)))").unwrap(),
        Some(true)
    );
    assert_eq!(
        query(&env, "(any odd (map opaque (range 2 1)))").unwrap(),
        Some(false)
    );
}

#[test]
fn s5_symbolic_uncertainty_survives_resource_limit() {
    let mut env = env();
    env.funcs
        .insert("opaque".into(), FuncSpec::new(Ty::Nat, Ty::Nat));
    assert_eq!(
        query(&env, "(any even (map opaque (range 1 100001)))").unwrap(),
        None
    );
    let huge = parse_expr_str("(range 0 9223372036854775807)").unwrap();
    assert!(matches!(
        eval_expr(&env, &huge).unwrap(),
        EvalResult::ResourceLimited(_)
    ));
    let wrapped = parse_expr_str("(canon (range 1 100001))").unwrap();
    assert!(matches!(
        eval_expr(&env, &wrapped).unwrap(),
        EvalResult::ResourceLimited(_)
    ));
    assert_eq!(
        query(&env, "(all even (map double (range 1 100001)))").unwrap(),
        Some(true)
    );
    let overflow =
        parse_expr_str("(map add1 (range 9223372036854775807 9223372036854775807))").unwrap();
    assert!(eval_expr(&env, &overflow).is_err());
}

#[test]
fn s7_compound_signatures_parse_transactionally() {
    let mut env = env();
    handle_command(&mut env, ":fn f (List Nat) (-> Nat Bool)").unwrap();
    assert_eq!(env.funcs["f"].input, Ty::List(Box::new(Ty::Nat)));
    assert_eq!(
        env.funcs["f"].output,
        Ty::Arrow(Box::new(Ty::Nat), Box::new(Ty::Bool))
    );
    for invalid in [
        ":fn f (List Nat) (List)",
        ":fn f Nat Nat extra",
        ":fn (f) Nat Nat",
        ":fn f (List Nat Nat) Bool",
        ":fn f (List Nat Bool",
    ] {
        assert!(handle_command(&mut env, invalid).is_err());
        assert_eq!(env.funcs["f"].input, Ty::List(Box::new(Ty::Nat)));
    }
}

#[test]
fn s3_nested_opaque_numeric_result_stays_unknown() {
    let mut env = env();
    handle_command(&mut env, ":fn flag Nat Bool").unwrap();
    handle_command(&mut env, ":fn encode Bool Nat").unwrap();
    let expr = parse_expr_str("(map encode (map flag (range 1 2)))").unwrap();
    assert_eq!(eval_expr(&env, &expr).unwrap(), EvalResult::Unknown);
    assert_eq!(
        query(&env, "(any even (map encode (map flag (range 1 2))))").unwrap(),
        None
    );
    assert_eq!(
        query(&env, "(is unique (map flag (range 1 2)))").unwrap(),
        None
    );
    assert_eq!(
        query(&env, "(is unique (unique (map flag (range 1 2))))").unwrap(),
        Some(true)
    );
    assert_eq!(
        query(&env, "(is unique (map flag (range 2 1)))").unwrap(),
        Some(true)
    );
    assert!(query(&env, "(is sorted (map flag (range 1 2)))").is_err());
}

#[test]
fn s1_negative_arithmetic_body_is_rejected() {
    let mut env = env();
    handle_command(&mut env, ":fn pred Nat Nat").unwrap();
    assert!(handle_command(&mut env, ":body pred (add -1)").is_err());
    assert!(env.funcs["pred"].body.is_none());
    env.funcs.get_mut("pred").unwrap().body = Some(Op::Add(-1));
    let expr = parse_expr_str("(map pred (range 0 0))").unwrap();
    assert!(type_of_expr(&env, &expr).is_err());
    assert!(eval_expr(&env, &expr).is_err());
}

#[test]
fn s2_composite_carrier_cardinality_checks() {
    let mut env = env();
    for (name, input, output) in [
        ("list_flag", "(List Bool)", "Bool"),
        ("higher_flag", "(-> Bool Bool)", "Bool"),
        ("nat_higher", "Nat", "(-> Bool Bool)"),
    ] {
        handle_command(&mut env, &format!(":fn {name} {input} {output}")).unwrap();
        assert!(handle_command(&mut env, &format!(":prop {name} injective")).is_err());
    }
    handle_command(&mut env, ":fn lift Bool (-> Bool Bool)").unwrap();
    handle_command(&mut env, ":prop lift injective").unwrap();
}

#[test]
fn s3_generic_facts_do_not_claim_numeric_predicates() {
    let mut env = env();
    handle_command(&mut env, ":fn flag Nat Bool").unwrap();
    let expr = parse_expr_str("(map flag (range 2 1))").unwrap();
    let facts = facts_of_expr(&env, &expr).unwrap();
    assert_eq!(facts.nonempty, Tri::False);
    assert_eq!(facts.unique, Tri::True);
    assert_eq!(facts.all_even, Tri::Unknown);
    assert_eq!(facts.all_odd, Tri::Unknown);
    assert_eq!(facts.sorted, Tri::Unknown);
    assert!(handle_command(&mut env, ":normalize (range -1 2)").is_err());
}

#[test]
fn s5_symbolic_parity_and_resource_propagation() {
    let mut env = env();
    handle_command(&mut env, ":fn opaque Nat Nat").unwrap();
    let opaque = parse_expr_str("(map opaque (range 0 100001))").unwrap();
    assert_eq!(eval_expr(&env, &opaque).unwrap(), EvalResult::Unknown);
    let concrete = parse_expr_str("(map add1 (range 0 100001))").unwrap();
    assert!(matches!(
        eval_expr(&env, &concrete).unwrap(),
        EvalResult::ResourceLimited(_)
    ));
    for parity in ["even", "odd"] {
        let source = format!("(any {parity} (range 0 100001))");
        assert_eq!(query(&env, &source).unwrap(), Some(true));
    }
}
