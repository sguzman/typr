use typr::ast::{FuncProp, ParitySet};
use typr::env::{Env, seed_builtins};
use typr::parser::parse_query_str;
use typr::query::{Explanation, Reason, explain_query};
use typr::repl::handle_command;

fn explain(env: &Env, source: &str) -> Explanation {
    explain_query(env, &parse_query_str(source).unwrap()).unwrap()
}

#[test]
fn provenance_distinguishes_symbolic_and_logical_answers() {
    let mut env = Env::default();
    seed_builtins(&mut env);
    handle_command(&mut env, ":fn f Nat Nat").unwrap();
    handle_command(&mut env, ":refine f even").unwrap();
    handle_command(&mut env, ":compose h f add1").unwrap();
    let result = explain(&env, "(all odd (map h (range 1 100001)))");
    assert_eq!(result.answer, Some(true));
    assert_eq!(result.reason, Reason::Structural);
    assert!(result.dependencies.iter().any(|dep| {
        dep.name == "f"
            && !dep.has_body
            && dep.explicit_properties.contains(&FuncProp::ProducesEven)
    }));
    let result = explain(&env, "(any (and even odd) (map h (range 1 2)))");
    assert_eq!(result.answer, Some(false));
    assert_eq!(result.reason, Reason::Logical(ParitySet::Empty));
}

#[test]
fn provenance_distinguishes_concrete_and_unknown_causes() {
    let mut env = Env::default();
    seed_builtins(&mut env);
    handle_command(&mut env, ":fn constant Nat Nat").unwrap();
    handle_command(&mut env, ":body constant (mul 0)").unwrap();
    let concrete = explain(&env, "(is unique (map constant (range 1 2)))");
    assert_eq!(concrete.answer, Some(false));
    assert_eq!(concrete.reason, Reason::Concrete { elements: 2 });
    let capped = explain(&env, "(is unique (map constant (range 1 100001)))");
    assert_eq!(capped.answer, None);
    assert!(matches!(capped.reason, Reason::ResourceLimited(_)));
    handle_command(&mut env, ":fn opaque Nat Nat").unwrap();
    let opaque = explain(&env, "(all even (map opaque (range 1 2)))");
    assert_eq!(opaque.reason, Reason::MissingBody);
    assert_eq!(opaque.answer, None);
    handle_command(&mut env, ":fn flag Nat Bool").unwrap();
    let generic = explain(&env, "(is unique (map flag (range 1 2)))");
    assert_eq!(generic.reason, Reason::UnsupportedCarrier);
    assert_eq!(generic.answer, None);
    let invalid = parse_query_str("(all even (map flag (range 1 2)))").unwrap();
    assert!(explain_query(&env, &invalid).is_err());
}
