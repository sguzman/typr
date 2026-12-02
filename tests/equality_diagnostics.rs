use typr::ast::EqMode;
use typr::env::{Env, seed_builtins};
use typr::parser::parse_expr_str;
use typr::query::{EqualityReason, explain_equivalence};
use typr::repl::handle_command;

#[test]
fn equality_reports_the_deciding_rule() {
    let mut env = Env::default();
    seed_builtins(&mut env);
    for command in [
        ":fn f Nat Nat",
        ":fn g Nat Nat",
        ":fn flag Nat Bool",
        ":fn flag2 Nat Bool",
        ":identity i Nat",
    ] {
        handle_command(&mut env, command).unwrap();
    }
    let check = |mode, lhs: &str, rhs: &str, answer, reason| {
        let lhs = parse_expr_str(lhs).unwrap();
        let rhs = parse_expr_str(rhs).unwrap();
        let explanation = explain_equivalence(&env, mode, &lhs, &rhs).unwrap();
        assert_eq!(explanation.answer, answer);
        assert_eq!(explanation.reason, reason);
    };
    check(
        EqMode::Semantic,
        "(range 0 3)",
        "(map i (range 0 3))",
        Some(true),
        EqualityReason::SequenceNormalForm,
    );
    check(
        EqMode::Permutation,
        "(map f (range 0 3))",
        "(sort (map f (range 0 3)))",
        Some(true),
        EqualityReason::RelationKey,
    );
    check(
        EqMode::Semantic,
        "(range 2 1)",
        "(range 0 3)",
        Some(false),
        EqualityReason::Emptiness,
    );
    check(
        EqMode::Semantic,
        "(map f (range 0 3))",
        "(map g (range 0 3))",
        None,
        EqualityReason::MissingBody,
    );
    check(
        EqMode::Semantic,
        "(map flag (range 0 3))",
        "(map flag2 (range 0 3))",
        None,
        EqualityReason::UnsupportedCarrier,
    );
    check(
        EqMode::Semantic,
        "(map flag (range 0 3))",
        "(range 0 3)",
        Some(false),
        EqualityReason::TypeMismatch,
    );
    check(
        EqMode::Semantic,
        "(map add1 (range 0 2))",
        "(range 1 3)",
        Some(true),
        EqualityReason::Concrete { left: 3, right: 3 },
    );
    check(
        EqMode::Syntactic,
        "(range 0 3)",
        "(map i (range 0 3))",
        Some(false),
        EqualityReason::Syntax,
    );
    let lhs = parse_expr_str("(range 0 100001)").unwrap();
    let rhs = parse_expr_str("(range 1 100002)").unwrap();
    let result = explain_equivalence(&env, EqMode::Semantic, &lhs, &rhs).unwrap();
    assert_eq!(result.answer, None);
    assert!(matches!(result.reason, EqualityReason::ResourceLimited(_)));
}

#[test]
fn excessive_identity_expansion_is_rejected_transactionally() {
    let mut env = Env::default();
    handle_command(&mut env, ":identity p0 Nat").unwrap();
    for n in 1..=9 {
        let previous = n - 1;
        let cmd = format!(":compose p{n} p{previous} p{previous}");
        handle_command(&mut env, &cmd).unwrap();
    }
    let error = handle_command(&mut env, ":compose p10 p9 p9").unwrap_err();
    assert!(error.contains("path expansion limit"));
    assert!(!env.definitions.contains_key("p10"));
    assert!(env.resolve("p9").unwrap().steps().is_empty());
}
