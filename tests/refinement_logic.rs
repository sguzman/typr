use typr::ast::ParitySet;
use typr::env::{Env, seed_builtins};
use typr::parser::{parse_pred, parse_query_str, parse_sexp};
use typr::query::answer_query;
use typr::repl::handle_command;

fn query(env: &Env, source: &str) -> Option<bool> {
    answer_query(env, &parse_query_str(source).unwrap()).unwrap()
}

#[test]
fn recursive_predicates_have_exact_parity_denotations() {
    for (source, expected) in [
        ("(not even)", ParitySet::Odd),
        ("(and even odd)", ParitySet::Empty),
        ("(not (and even odd))", ParitySet::Full),
        ("(and even (not odd))", ParitySet::Even),
        ("(not (not odd))", ParitySet::Odd),
    ] {
        let pred = parse_pred(&parse_sexp(source).unwrap()).unwrap();
        assert_eq!(pred.parity_set(), expected);
        assert_eq!(
            parse_pred(&parse_sexp(&pred.to_string()).unwrap()).unwrap(),
            pred
        );
    }
}

#[test]
fn contradictions_and_tautologies_need_no_body_or_materialization() {
    let mut env = Env::default();
    handle_command(&mut env, ":fn opaque Nat Nat").unwrap();
    for (range, nonempty) in [("(range 0 100001)", true), ("(range 2 1)", false)] {
        let expr = format!("(map opaque {range})");
        for (quantifier, pred, expected) in [
            ("all", "(not (and even odd))", true),
            ("any", "(not (and even odd))", nonempty),
            ("all", "(and even odd)", !nonempty),
            ("any", "(and even odd)", false),
        ] {
            let source = format!("({quantifier} {pred} {expr})");
            assert_eq!(query(&env, &source), Some(expected));
        }
    }
    assert_eq!(
        query(&env, "(all (not even) (map opaque (range 0 100001)))"),
        None
    );
}

#[test]
fn compound_predicates_preserve_correlation_and_typing() {
    let mut env = Env::default();
    seed_builtins(&mut env);
    assert_eq!(query(&env, "(any (and even odd) (range 0 3))"), Some(false));
    assert_eq!(
        query(
            &env,
            "(all (and odd (not even)) (map add1 (map double (range 0 3))))"
        ),
        Some(true)
    );
    handle_command(&mut env, ":fn flag Nat Bool").unwrap();
    let invalid = parse_query_str("(all (and even odd) (map flag (range 1 2)))").unwrap();
    assert!(answer_query(&env, &invalid).is_err());
    for pred in [
        "(not)",
        "(and even)",
        "(and even missing)",
        "(not even odd)",
    ] {
        assert!(parse_pred(&parse_sexp(pred).unwrap()).is_err());
    }
}

#[test]
fn refinement_is_transactional_and_visible_through_live_composition() {
    let mut env = Env::default();
    seed_builtins(&mut env);
    handle_command(&mut env, ":fn f Nat Nat").unwrap();
    handle_command(&mut env, ":compose h f add1").unwrap();
    let source = "(all odd (map h (range 1 100001)))";
    assert_eq!(query(&env, source), None);
    handle_command(&mut env, ":refine f (and even (not odd))").unwrap();
    assert_eq!(query(&env, source), Some(true));
    let original = env.funcs["f"].props.clone();
    for command in [
        ":refine f odd",
        ":refine f (and even odd)",
        ":refine f (and even missing)",
        ":refine h even",
        ":body f (add 1)",
    ] {
        assert!(handle_command(&mut env, command).is_err());
        assert_eq!(env.funcs["f"].props, original);
    }
    handle_command(&mut env, ":refine f (not (and even odd))").unwrap();
    assert_eq!(env.funcs["f"].props, original);
    handle_command(&mut env, ":body f (mul 2)").unwrap();
    assert_eq!(query(&env, source), Some(true));
}

#[test]
fn refinement_checks_output_type_and_concrete_body() {
    let mut env = Env::default();
    seed_builtins(&mut env);
    handle_command(&mut env, ":fn flag Nat Bool").unwrap();
    assert!(handle_command(&mut env, ":refine flag even").is_err());
    assert!(handle_command(&mut env, ":refine double odd").is_err());
    assert!(handle_command(&mut env, ":refine add1 even").is_err());
    handle_command(&mut env, ":fn encode Bool Nat").unwrap();
    handle_command(&mut env, ":refine encode (not even)").unwrap();
    assert_eq!(env.funcs["encode"].props.len(), 1);
}
