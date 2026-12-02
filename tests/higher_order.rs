use typr::ast::{EqMode, FuncProp};
use typr::env::Env;
use typr::facts::{EvalResult, eval_expr, path_props};
use typr::parser::{parse_expr_str, parse_query_str, parse_ty};
use typr::query::{Reason, equivalent, explain_query};
use typr::repl::handle_command;
use typr::typecheck::type_of_expr;

#[test]
fn higher_order_pipeline_is_symbolic_and_live() {
    let mut env = Env::default();
    for command in [
        ":template lift ($A $B) $A (-> $A $B)",
        ":instantiate lift_nat lift Nat Bool",
        ":fn tag (-> Nat Bool) (Sum Bool (-> Nat Bool))",
        ":identity i (-> Nat Bool)",
        ":compose first lift_nat i",
        ":compose h first tag",
        ":prop lift_nat injective",
        ":prop tag injective",
    ] {
        handle_command(&mut env, command).unwrap();
    }
    let lhs = parse_expr_str("(map h (range 0 100001))").unwrap();
    let rhs = parse_expr_str("(map tag (map lift_nat (range 0 100001)))").unwrap();
    assert_eq!(
        type_of_expr(&env, &lhs).unwrap(),
        parse_ty("(List (Sum Bool (-> Nat Bool)))").unwrap()
    );
    assert_eq!(
        equivalent(&env, EqMode::Semantic, &lhs, &rhs).unwrap(),
        Some(true)
    );
    assert!(
        path_props(&env, "h")
            .unwrap()
            .contains(&FuncProp::Injective)
    );
    let query = parse_query_str("(is unique (map h (range 0 100001)))").unwrap();
    let explanation = explain_query(&env, &query).unwrap();
    assert_eq!(explanation.answer, Some(true));
    assert_eq!(explanation.reason, Reason::Structural);
    assert_eq!(explanation.dependencies.len(), 2);
    assert!(explanation.dependencies.iter().all(|dep| !dep.has_body));

    handle_command(&mut env, ":fn tag (-> Nat Bool) (Sum Bool (-> Nat Bool))").unwrap();
    let explanation = explain_query(&env, &query).unwrap();
    assert_eq!(explanation.answer, None);
    assert_eq!(explanation.reason, Reason::UnsupportedCarrier);
    assert!(
        !path_props(&env, "h")
            .unwrap()
            .contains(&FuncProp::Injective)
    );
}

#[test]
fn higher_order_boundaries_and_numeric_return() {
    let mut env = Env::default();
    for command in [
        ":fn lift Nat (-> Nat Bool)",
        ":fn inspect (-> Nat Bool) Nat",
        ":compose h lift inspect",
        ":refine inspect even",
        ":fn narrow (-> Bool Bool) Bool",
        ":fn fit (-> Bool Bool) (Prod Bool Bool)",
        ":prop fit injective",
    ] {
        handle_command(&mut env, command).unwrap();
    }
    assert!(handle_command(&mut env, ":prop narrow injective").is_err());
    assert!(handle_command(&mut env, ":refine lift even").is_err());
    assert!(handle_command(&mut env, ":body lift (id)").is_err());
    assert!(handle_command(&mut env, ":compose bad inspect inspect").is_err());

    let generic = parse_expr_str("(map lift (range 0 3))").unwrap();
    assert!(eval_expr(&env, &generic).is_err());
    let query = parse_query_str("(all even (map lift (range 0 3)))").unwrap();
    assert!(explain_query(&env, &query).is_err());

    let numeric = parse_expr_str("(map h (range 0 3))").unwrap();
    assert_eq!(eval_expr(&env, &numeric).unwrap(), EvalResult::Unknown);
    let query = parse_query_str("(all even (map h (range 0 3)))").unwrap();
    assert_eq!(explain_query(&env, &query).unwrap().answer, Some(true));

    let empty = parse_expr_str("(map h (range 2 1))").unwrap();
    assert_eq!(eval_expr(&env, &empty).unwrap(), EvalResult::Value(vec![]));
}
