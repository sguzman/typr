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
    assert!(path_props(&env, "i").unwrap().contains(&FuncProp::Injective));
}
