use typr::ast::EqMode;
use typr::env::{Env, seed_builtins};
use typr::parser::parse_expr_str;
use typr::query::equivalent;
use typr::repl::handle_command;

fn eq(env: &Env, mode: EqMode, lhs: &str, rhs: &str) -> Option<bool> {
    equivalent(
        env,
        mode,
        &parse_expr_str(lhs).unwrap(),
        &parse_expr_str(rhs).unwrap(),
    )
    .unwrap()
}

#[test]
fn sorting_preserves_multiplicities_but_not_provably_order() {
    let mut env = Env::default();
    handle_command(&mut env, ":fn f Nat Nat").unwrap();
    let lhs = "(map f (range 0 100001))";
    let rhs = "(sort (map f (range 0 100001)))";
    assert_eq!(eq(&env, EqMode::Semantic, lhs, rhs), None);
    for mode in [EqMode::Permutation, EqMode::Set, EqMode::Canonical] {
        assert_eq!(eq(&env, mode, lhs, rhs), Some(true));
    }
}

#[test]
fn deduplication_preserves_support_not_multiplicities() {
    let mut env = Env::default();
    seed_builtins(&mut env);
    handle_command(&mut env, ":fn zero Nat Nat").unwrap();
    handle_command(&mut env, ":body zero (mul 0)").unwrap();
    let lhs = "(map zero (range 0 3))";
    let rhs = "(unique (map zero (range 0 3)))";
    for mode in [EqMode::Semantic, EqMode::Permutation] {
        assert_eq!(eq(&env, mode, lhs, rhs), Some(false));
    }
    for mode in [EqMode::Set, EqMode::Canonical] {
        assert_eq!(eq(&env, mode, lhs, rhs), Some(true));
    }
    let lhs = "(unique (map zero (range 0 100001)))";
    let rhs = "(canon (map zero (range 0 100001)))";
    assert_eq!(eq(&env, EqMode::Permutation, lhs, rhs), Some(true));
}

#[test]
fn weaker_relations_lift_through_opaque_maps() {
    let mut env = Env::default();
    handle_command(&mut env, ":fn f Nat Nat").unwrap();
    handle_command(&mut env, ":fn g Nat Bool").unwrap();
    let lhs = "(map g (map f (range 0 100001)))";
    let sorted = "(map g (sort (map f (range 0 100001))))";
    let unique = "(map g (unique (map f (range 0 100001))))";
    assert_eq!(eq(&env, EqMode::Permutation, lhs, sorted), Some(true));
    assert_eq!(eq(&env, EqMode::Permutation, lhs, unique), None);
    assert_eq!(eq(&env, EqMode::Semantic, lhs, sorted), None);
    for mode in [EqMode::Set, EqMode::Canonical] {
        assert_eq!(eq(&env, mode, lhs, unique), Some(true));
    }
}

#[test]
fn noninjective_maps_do_not_commute_with_unique_as_sequences() {
    let mut env = Env::default();
    handle_command(&mut env, ":fn zero Nat Nat").unwrap();
    handle_command(&mut env, ":body zero (mul 0)").unwrap();
    let lhs = "(unique (map zero (range 0 3)))";
    let rhs = "(map zero (unique (range 0 3)))";
    assert_eq!(eq(&env, EqMode::Semantic, lhs, rhs), Some(false));
    assert_eq!(eq(&env, EqMode::Permutation, lhs, rhs), Some(false));
    assert_eq!(eq(&env, EqMode::Set, lhs, rhs), Some(true));
}
