use typr::algebra::TypedPath;
use typr::ast::Ty;

#[test]
fn composition_is_associative_and_ordered() {
    let a = Ty::Nat;
    let b = Ty::Bool;
    let c = Ty::List(Box::new(Ty::Nat));
    let f = TypedPath::primitive("f".into(), a.clone(), b.clone());
    let g = TypedPath::primitive("g".into(), b, c.clone());
    let h = TypedPath::primitive("h".into(), c, a.clone());
    let left = f.clone().then(g.clone()).unwrap().then(h.clone()).unwrap();
    let right = f.then(g.then(h).unwrap()).unwrap();
    assert_eq!(left, right);
    assert_eq!(left.steps(), &["f", "g", "h"]);
    assert_eq!(left.signature().input, a);
    assert_eq!(left.signature().output, Ty::Nat);
}

#[test]
fn typed_identities_are_units() {
    let f = TypedPath::primitive("f".into(), Ty::Nat, Ty::Bool);
    assert_eq!(TypedPath::identity(Ty::Nat).then(f.clone()).unwrap(), f);
    assert_eq!(f.clone().then(TypedPath::identity(Ty::Bool)).unwrap(), f);
    assert!(f.then(TypedPath::identity(Ty::Nat)).is_err());
    assert_ne!(TypedPath::identity(Ty::Nat), TypedPath::identity(Ty::Bool));
}

#[test]
fn equal_signatures_do_not_identify_distinct_primitives() {
    let f = TypedPath::primitive("f".into(), Ty::Nat, Ty::Nat);
    let g = TypedPath::primitive("g".into(), Ty::Nat, Ty::Nat);
    assert_ne!(f, g);
    assert_ne!(f, TypedPath::identity(Ty::Nat));
}
