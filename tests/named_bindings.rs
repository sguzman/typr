use typr::algebra::Definition;
use typr::ast::{Op, Ty};
use typr::env::{Env, seed_builtins};
use typr::repl::handle_command;

#[test]
fn bodyless_composition_and_identities_resolve() {
    let mut env = Env::default();
    for command in [
        ":fn f Nat Bool",
        ":fn g Bool (List Nat)",
        ":compose h f g",
        ":identity i (List Nat)",
        ":compose k h i",
        ":signature k",
    ] {
        handle_command(&mut env, command).unwrap();
    }
    let h = env.resolve("h").unwrap();
    assert_eq!(h.signature().input, Ty::Nat);
    assert_eq!(h.signature().output, Ty::List(Box::new(Ty::Nat)));
    assert_eq!(h, env.resolve("k").unwrap());
    assert_eq!(h.steps(), &["f", "g"]);
}

#[test]
fn binding_updates_preserve_valid_paths() {
    let mut env = Env::default();
    seed_builtins(&mut env);
    handle_command(&mut env, ":fn f Nat Nat").unwrap();
    handle_command(&mut env, ":compose h f double").unwrap();
    let original = env.resolve("h").unwrap();
    handle_command(&mut env, ":body f (add 2)").unwrap();
    assert_eq!(env.funcs["f"].body, Some(Op::Add(2)));
    assert_eq!(env.resolve("h").unwrap(), original);
    assert!(handle_command(&mut env, ":fn f Bool Nat").is_err());
    assert!(handle_command(&mut env, ":fn f Nat Bool").is_err());
    assert!(handle_command(&mut env, ":fn h Nat Nat").is_err());
    assert!(handle_command(&mut env, ":body h (id)").is_err());
    assert!(handle_command(&mut env, ":prop h injective").is_err());
    assert_eq!(env.resolve("h").unwrap(), original);
}

#[test]
fn invalid_definitions_are_transactional() {
    let mut env = Env::default();
    handle_command(&mut env, ":fn f Nat Bool").unwrap();
    for command in [
        ":compose bad f f",
        ":compose bad f missing",
        ":compose bad bad f",
    ] {
        assert!(handle_command(&mut env, command).is_err());
        assert!(!env.definitions.contains_key("bad"));
    }
    env.definitions.insert(
        "cycle".into(),
        Definition::Compose("cycle".into(), "f".into()),
    );
    assert!(env.resolve("cycle").is_err());
}
