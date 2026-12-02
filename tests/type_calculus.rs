use typr::ast::Ty;
use typr::env::Env;
use typr::parser::{parse_expr_str, parse_ty};
use typr::repl::handle_command;
use typr::typecheck::{cardinality_lower_bound, finite_cardinality, type_of_expr};

#[test]
fn composite_types_round_trip_and_remain_structural() {
    for source in [
        "Nat",
        "Bool",
        "(List Nat)",
        "(-> Nat Bool)",
        "(Prod Nat Bool)",
        "(Sum Bool Nat)",
        "(List (Prod (Sum Bool Nat) (-> Bool Bool)))",
        "(-> (Prod Bool Bool) (Sum (List Nat) Bool))",
    ] {
        let ty = parse_ty(source).unwrap();
        assert_eq!(parse_ty(&ty.to_string()).unwrap(), ty);
    }
    assert_ne!(
        parse_ty("(Prod Nat Bool)").unwrap(),
        parse_ty("(Prod Bool Nat)").unwrap()
    );
    assert_ne!(
        parse_ty("(Sum Nat Bool)").unwrap(),
        parse_ty("(Prod Nat Bool)").unwrap()
    );
    for source in ["(Prod Nat)", "(Sum Bool Nat Nat)", "(Prod Nat Missing)"] {
        assert!(parse_ty(source).is_err());
    }
}

#[test]
fn checked_cardinality_handles_products_sums_and_arrows() {
    for (source, size) in [
        ("(Prod Bool Bool)", 4),
        ("(Sum Bool Bool)", 4),
        ("(Prod (Sum Bool Bool) Bool)", 8),
        ("(-> (Prod Bool Bool) Bool)", 16),
        ("(-> Bool (Sum Bool Bool))", 16),
    ] {
        let ty = parse_ty(source).unwrap();
        assert_eq!(finite_cardinality(&ty), Some(size));
        assert_eq!(cardinality_lower_bound(&ty), size);
    }
    for source in [
        "(Prod Nat Bool)",
        "(Sum (List Bool) Bool)",
        "(-> (-> (-> (-> Bool Bool) Bool) Bool) Bool)",
    ] {
        let ty = parse_ty(source).unwrap();
        assert_eq!(finite_cardinality(&ty), None);
        assert_eq!(cardinality_lower_bound(&ty), u64::MAX);
    }
}

#[test]
fn composite_signatures_integrate_with_live_paths() {
    let mut env = Env::default();
    for command in [
        ":fn pair Nat (Prod Bool Nat)",
        ":fn tag (Prod Bool Nat) (Sum Bool Nat)",
        ":identity i (Prod Bool Nat)",
        ":compose p pair i",
        ":compose h p tag",
    ] {
        handle_command(&mut env, command).unwrap();
    }
    let expr = parse_expr_str("(map h (range 0 5))").unwrap();
    let expected = Ty::List(Box::new(parse_ty("(Sum Bool Nat)").unwrap()));
    assert_eq!(type_of_expr(&env, &expr).unwrap(), expected);
    assert!(handle_command(&mut env, ":compose bad tag pair").is_err());
    assert!(handle_command(&mut env, ":refine pair even").is_err());
    assert!(handle_command(&mut env, ":body pair (id)").is_err());
}

#[test]
fn impossible_injections_are_transactionally_rejected() {
    let mut env = Env::default();
    for command in [
        ":fn shrink (Prod Bool Bool) Bool",
        ":fn shrink2 (Sum Bool Bool) Bool",
        ":fn fit (Sum Bool Bool) (Prod Bool Bool)",
        ":fn infinite (Sum Nat Bool) (Prod Bool Bool)",
    ] {
        handle_command(&mut env, command).unwrap();
    }
    for name in ["shrink", "shrink2", "infinite"] {
        assert!(handle_command(&mut env, &format!(":prop {name} injective")).is_err());
        assert!(env.funcs[name].props.is_empty());
    }
    handle_command(&mut env, ":prop fit injective").unwrap();
}
