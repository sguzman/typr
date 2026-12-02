use typr::ast::{FuncProp, Ty};
use typr::env::{Env, seed_builtins};
use typr::facts::{EvalResult, eval_expr, path_props};
use typr::parser::{parse_expr_str, parse_query_str};
use typr::query::answer_query;
use typr::repl::handle_command;
use typr::typecheck::type_of_expr;

fn setup(commands: &[&str]) -> Env {
    let mut env = Env::default();
    seed_builtins(&mut env);
    for command in commands {
        handle_command(&mut env, command).unwrap();
    }
    env
}

fn query(env: &Env, source: &str) -> Option<bool> {
    answer_query(env, &parse_query_str(source).unwrap()).unwrap()
}

#[test]
fn concrete_composition_obeys_pipeline_order() {
    let env = setup(&[":compose h double add1"]);
    let expr = parse_expr_str("(map h (range 1 3))").unwrap();
    assert_eq!(
        eval_expr(&env, &expr).unwrap(),
        EvalResult::Value(vec![3, 5, 7])
    );
    let props = path_props(&env, "h").unwrap();
    assert!(props.contains(&FuncProp::ProducesOdd));
    assert!(props.contains(&FuncProp::Monotone));
    assert!(props.contains(&FuncProp::Injective));
}

#[test]
fn opaque_composition_observes_live_annotations_and_bodies() {
    let mut env = setup(&[":fn f Nat Nat", ":compose h f add1"]);
    let expr = parse_expr_str("(map h (range 1 3))").unwrap();
    assert_eq!(eval_expr(&env, &expr).unwrap(), EvalResult::Unknown);
    assert_eq!(query(&env, "(all odd (map h (range 1 3)))"), None);
    handle_command(&mut env, ":prop f produces_even").unwrap();
    assert_eq!(query(&env, "(all odd (map h (range 1 3)))"), Some(true));
    assert_eq!(eval_expr(&env, &expr).unwrap(), EvalResult::Unknown);
    handle_command(&mut env, ":body f (mul 2)").unwrap();
    assert_eq!(
        eval_expr(&env, &expr).unwrap(),
        EvalResult::Value(vec![3, 5, 7])
    );
}

#[test]
fn heterogeneous_pipeline_and_generic_identity() {
    let env = setup(&[
        ":fn f Nat Bool",
        ":fn g Bool Nat",
        ":prop g produces_even",
        ":identity i Bool",
        ":compose fi f i",
        ":compose h fi g",
        ":identity n Nat",
    ]);
    let expr = parse_expr_str("(map h (range 1 3))").unwrap();
    assert_eq!(
        type_of_expr(&env, &expr).unwrap(),
        Ty::List(Box::new(Ty::Nat))
    );
    assert_eq!(eval_expr(&env, &expr).unwrap(), EvalResult::Unknown);
    assert_eq!(query(&env, "(all even (map h (range 1 3)))"), Some(true));
    let identity = parse_expr_str("(map n (range 1 3))").unwrap();
    assert_eq!(
        eval_expr(&env, &identity).unwrap(),
        EvalResult::Value(vec![1, 2, 3])
    );
    assert!(
        path_props(&env, "i")
            .unwrap()
            .contains(&FuncProp::Injective)
    );
}

#[test]
fn associative_paths_have_equal_observations() {
    let env = setup(&[
        ":compose fg double add1",
        ":compose left fg square",
        ":compose gh add1 square",
        ":compose right double gh",
    ]);
    assert_eq!(env.resolve("left").unwrap(), env.resolve("right").unwrap());
    assert_eq!(
        path_props(&env, "left").unwrap(),
        path_props(&env, "right").unwrap()
    );
    for name in ["left", "right"] {
        let source = format!("(map {name} (range 0 3))");
        let expr = parse_expr_str(&source).unwrap();
        assert_eq!(
            eval_expr(&env, &expr).unwrap(),
            EvalResult::Value(vec![1, 9, 25, 49])
        );
        assert_eq!(query(&env, &format!("(all odd {source})")), Some(true));
    }
}

#[test]
fn identities_preserve_opaque_and_concrete_observations() {
    let mut env = setup(&[
        ":identity n Nat",
        ":fn f Nat Nat",
        ":prop f produces_even",
        ":compose left n f",
        ":compose right f n",
    ]);
    for body in [false, true] {
        if body {
            handle_command(&mut env, ":body f (mul 2)").unwrap();
        }
        let expected = if body {
            EvalResult::Value(vec![2, 4, 6])
        } else {
            EvalResult::Unknown
        };
        for name in ["f", "left", "right"] {
            let source = format!("(map {name} (range 1 3))");
            let expr = parse_expr_str(&source).unwrap();
            assert_eq!(eval_expr(&env, &expr).unwrap(), expected);
            assert_eq!(query(&env, &format!("(all even {source})")), Some(true));
        }
    }
}

#[test]
fn composition_preserves_evaluation_limits() {
    let env = setup(&[":compose h add1 double"]);
    let large = parse_expr_str("(map h (range 0 100001))").unwrap();
    assert!(matches!(
        eval_expr(&env, &large).unwrap(),
        EvalResult::ResourceLimited(_)
    ));
    assert_eq!(
        query(&env, "(all even (map h (range 0 100001)))"),
        Some(true)
    );
    let overflow =
        parse_expr_str("(map h (range 9223372036854775807 9223372036854775807))").unwrap();
    assert!(eval_expr(&env, &overflow).is_err());
}

#[test]
fn direct_mutation_is_checked_at_composed_map_boundary() {
    let mut env = setup(&[":fn f Nat Nat", ":compose h f double"]);
    let expr = parse_expr_str("(map h (range 1 3))").unwrap();
    env.funcs.get_mut("f").unwrap().output = Ty::Bool;
    assert!(type_of_expr(&env, &expr).is_err());
    assert!(eval_expr(&env, &expr).is_err());
}
