use typr::ast::EqMode;
use typr::env::Env;
use typr::parser::parse_expr_str;
use typr::query::{equivalent, normalize_typed};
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
fn opaque_paths_and_identities_preserve_sequences() {
    let mut env = Env::default();
    for command in [
        ":fn f Nat Bool",
        ":fn g Bool Nat",
        ":fn other Nat Nat",
        ":compose h f g",
        ":identity i Bool",
        ":compose fi f i",
        ":compose k fi g",
    ] {
        handle_command(&mut env, command).unwrap();
    }
    let lhs = "(map h (range 0 100001))";
    let rhs = "(map g (map i (map f (range 0 100001))))";
    for mode in [
        EqMode::Semantic,
        EqMode::Permutation,
        EqMode::Set,
        EqMode::Canonical,
    ] {
        assert_eq!(eq(&env, mode, lhs, rhs), Some(true));
        assert_eq!(eq(&env, mode, lhs, "(map k (range 0 100001))"), Some(true));
        assert_eq!(eq(&env, mode, lhs, "(map other (range 0 100001))"), None);
    }
    assert_eq!(eq(&env, EqMode::Syntactic, lhs, rhs), Some(false));
}

#[test]
fn constructor_laws_and_empty_collections_are_symbolic() {
    let mut env = Env::default();
    handle_command(&mut env, ":fn f Nat Nat").unwrap();
    handle_command(&mut env, ":fn flag Nat Bool").unwrap();
    handle_command(&mut env, ":fn other Nat Bool").unwrap();
    let a = "(sort (unique (map f (range 0 100001))))";
    let b = "(canon (map f (range 0 100001)))";
    assert_eq!(eq(&env, EqMode::Semantic, a, b), Some(true));
    let empty = "(map flag (range 2 1))";
    let other = "(map other (range 4 3))";
    assert_eq!(eq(&env, EqMode::Semantic, empty, other), Some(true));
    assert_eq!(
        eq(&env, EqMode::Semantic, empty, "(map other (range 0 1))"),
        Some(false)
    );
    let invalid = parse_expr_str("(sort (map flag (range 0 1)))").unwrap();
    assert!(normalize_typed(&env, &invalid).is_err());
}
