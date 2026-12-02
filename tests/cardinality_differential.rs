use std::collections::BTreeSet;

use typr::ast::{FuncProp, Ty};
use typr::env::FuncSpec;
use typr::parser::parse_ty;
use typr::typecheck::{cardinality_lower_bound, finite_cardinality, validate_spec};

// Explicit finite carrier enumeration, independent of cardinality arithmetic.
fn carrier(ty: &Ty) -> Vec<String> {
    match ty {
        Ty::Bool => vec!["false".into(), "true".into()],
        Ty::Prod(a, b) => {
            let right = carrier(b);
            carrier(a)
                .iter()
                .flat_map(|x| right.iter().map(move |y| format!("({x},{y})")))
                .collect()
        }
        Ty::Sum(a, b) => carrier(a)
            .into_iter()
            .map(|x| format!("L({x})"))
            .chain(carrier(b).into_iter().map(|y| format!("R({y})")))
            .collect(),
        Ty::Arrow(a, b) => {
            let outputs = carrier(b);
            let mut tables = vec![String::new()];
            for _ in carrier(a) {
                tables = tables
                    .iter()
                    .flat_map(|table| outputs.iter().map(move |v| format!("{table}[{v}]")))
                    .collect();
            }
            tables
        }
        _ => panic!("finite oracle only"),
    }
}

#[test]
fn finite_cardinalities_and_injections_match_enumerated_carriers() {
    let mut types = vec![Ty::Bool];
    let b = Box::new(Ty::Bool);
    types.push(Ty::Prod(b.clone(), b.clone()));
    types.push(Ty::Sum(b.clone(), b.clone()));
    types.push(Ty::Arrow(b.clone(), b));
    let small = types.clone();
    for a in &small {
        for b in &small {
            types.push(Ty::Prod(Box::new(a.clone()), Box::new(b.clone())));
            types.push(Ty::Sum(Box::new(a.clone()), Box::new(b.clone())));
            types.push(Ty::Arrow(Box::new(a.clone()), Box::new(b.clone())));
        }
    }
    let mut cases = Vec::new();
    for ty in types {
        let values = carrier(&ty);
        let distinct: BTreeSet<_> = values.iter().collect();
        assert_eq!(distinct.len(), values.len());
        let size = values.len() as u64;
        assert_eq!(finite_cardinality(&ty), Some(size));
        assert_eq!(cardinality_lower_bound(&ty), size);
        assert_eq!(parse_ty(&ty.to_string()).unwrap(), ty);
        cases.push((ty, size));
    }
    for (input, n) in &cases {
        for (output, m) in &cases {
            let mut spec = FuncSpec::new(input.clone(), output.clone());
            spec.props.insert(FuncProp::Injective);
            assert_eq!(validate_spec(&spec).is_ok(), n <= m);
        }
    }
}

#[test]
fn representational_overflow_never_becomes_small_finite_size() {
    let mut ty = Ty::Bool;
    for _ in 0..5 {
        ty = Ty::Arrow(Box::new(ty), Box::new(Ty::Bool));
    }
    for large in [
        ty.clone(),
        Ty::Prod(Box::new(ty.clone()), Box::new(Ty::Bool)),
        Ty::Sum(Box::new(Ty::Bool), Box::new(ty)),
        Ty::List(Box::new(Ty::Bool)),
    ] {
        assert_eq!(finite_cardinality(&large), None);
        assert_eq!(cardinality_lower_bound(&large), u64::MAX);
        let mut spec = FuncSpec::new(large, Ty::Bool);
        spec.props.insert(FuncProp::Injective);
        assert!(validate_spec(&spec).is_err());
    }
}
