use typr::ast::{FuncProp, ParitySet};
use typr::env::{Env, seed_builtins};
use typr::parser::parse_query_str;
use typr::query::{Reason, answer_query, explain_query};
use typr::repl::handle_command;

#[test]
fn live_refinement_explanations_track_definition_changes() {
    let mut env = Env::default();
    seed_builtins(&mut env);
    for command in [
        ":fn f Nat Nat",
        ":compose h f add1",
        ":identity i Nat",
        ":compose k h i",
    ] {
        handle_command(&mut env, command).unwrap();
    }
    let q = parse_query_str("(all (not even) (map k (range 1 100001)))").unwrap();
    let initial = explain_query(&env, &q).unwrap();
    assert_eq!(initial.answer, None);
    assert_eq!(initial.reason, Reason::MissingBody);

    handle_command(&mut env, ":refine f (and even (not odd))").unwrap();
    let refined = explain_query(&env, &q).unwrap();
    assert_eq!(refined.answer, Some(true));
    assert_eq!(refined.reason, Reason::Structural);
    assert!(refined.dependencies.iter().any(|d| {
        d.name == "f" && d.explicit_properties.contains(&FuncProp::ProducesEven)
    }));
    assert!(handle_command(&mut env, ":refine f odd").is_err());
    assert_eq!(explain_query(&env, &q).unwrap(), refined);
    handle_command(&mut env, ":body f (mul 2)").unwrap();
    let implemented = explain_query(&env, &q).unwrap();
    assert_eq!(implemented.answer, refined.answer);
    assert!(
        implemented
            .dependencies
            .iter()
            .any(|d| d.name == "f" && d.has_body)
    );
    assert_eq!(answer_query(&env, &q).unwrap(), implemented.answer);
    handle_command(&mut env, ":fn f Nat Nat").unwrap();
    assert_eq!(
        explain_query(&env, &q).unwrap().reason,
        Reason::MissingBody
    );
}

#[test]
fn parity_algebra_agrees_with_concrete_quantification() {
    let env = Env::default();
    let predicates = [
        ("even", ParitySet::Even),
        ("odd", ParitySet::Odd),
        ("(not even)", ParitySet::Odd),
        ("(and even odd)", ParitySet::Empty),
        ("(not (and even odd))", ParitySet::Full),
        ("(and (not odd) (not (not even)))", ParitySet::Even),
    ];
    for (source, set) in predicates {
        for a in 0_i64..=5 {
            for b in 0_i64..=5 {
                let matches = |n: i64| match set {
                    ParitySet::Empty => false,
                    ParitySet::Full => true,
                    ParitySet::Even => n % 2 == 0,
                    ParitySet::Odd => n % 2 != 0,
                };
                for (quantifier, expected) in [
                    ("all", (a..=b).all(matches)),
                    ("any", (a..=b).any(matches)),
                ] {
                    let q =
                        parse_query_str(&format!("({quantifier} {source} (range {a} {b}))"))
                            .unwrap();
                    assert_eq!(answer_query(&env, &q).unwrap(), Some(expected));
                }
            }
        }
    }
}
