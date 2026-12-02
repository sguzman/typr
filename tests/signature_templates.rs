use typr::env::Env;
use typr::parser::parse_ty;
use typr::repl::handle_command;

#[test]
fn explicit_instances_are_ground_and_independent() {
    let mut env = Env::default();
    for command in [
        ":template wrap ($A $B) $A (Prod $A $B)",
        ":instantiate n wrap Nat Bool",
        ":instantiate b wrap Bool (List Nat)",
        ":template endo ($T) $T $T",
        ":instantiate f endo Nat",
        ":instantiate g endo Nat",
        ":body f (mul 2)",
    ] {
        handle_command(&mut env, command).unwrap();
    }
    assert_eq!(env.funcs["n"].output, parse_ty("(Prod Nat Bool)").unwrap());
    assert_eq!(
        env.funcs["b"].output,
        parse_ty("(Prod Bool (List Nat))").unwrap()
    );
    assert!(env.funcs["f"].body.is_some());
    assert!(env.funcs["g"].body.is_none());
    assert!(env.funcs["g"].props.is_empty());
}

#[test]
fn templates_validate_before_mutating_environment() {
    let mut env = Env::default();
    for command in [
        ":template bad ($A $A) $A $A",
        ":template bad ($A) $A $B",
        ":template bad (Nat) Nat Nat",
        ":template bad ($A) ($A Nat) Nat",
        ":template bad ($A) (Prod $A) Nat",
    ] {
        assert!(handle_command(&mut env, command).is_err(), "{command}");
        assert!(!env.templates.contains_key("bad"));
    }
    handle_command(&mut env, ":template endo ($T) $T $T").unwrap();
    for command in [
        ":instantiate bad endo",
        ":instantiate bad endo Nat Bool",
        ":instantiate bad endo $T",
        ":instantiate bad missing Nat",
        ":fn bad $T $T",
    ] {
        assert!(handle_command(&mut env, command).is_err(), "{command}");
        assert!(!env.funcs.contains_key("bad"));
    }
    handle_command(&mut env, ":instantiate f endo Nat").unwrap();
    assert!(handle_command(&mut env, ":instantiate f endo Bool").is_err());
    assert!(handle_command(&mut env, ":template endo ($T) Nat $T").is_err());
    assert_eq!(env.funcs["f"].input, parse_ty("Nat").unwrap());
}
