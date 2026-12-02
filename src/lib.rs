pub mod algebra;
pub mod ast;
pub mod env;
pub mod facts;
pub mod parser;
pub mod query;
pub mod repl;
pub mod template;
pub mod typecheck;

#[cfg(test)]
mod tests {
    use crate::ast::{EqMode, Expr, Op, Query, Ty};
    use crate::env::{Env, FuncSpec, seed_builtins};
    use crate::parser::{parse_expr_str, parse_op_str, parse_query_str};
    use crate::query::{answer_query, equivalent};
    use crate::typecheck::type_of_expr;

    #[test]
    fn signature_only_function_is_well_typed_for_map() {
        let mut env = Env::default();
        seed_builtins(&mut env);
        env.funcs
            .insert("mystery".into(), FuncSpec::new(Ty::Nat, Ty::Nat));

        let expr = parse_expr_str("(map mystery (range 1 10))").expect("valid expression");
        let ty = type_of_expr(&env, &expr).expect("typecheck should succeed");

        assert_eq!(ty, Ty::List(Box::new(Ty::Nat)));
    }

    #[test]
    fn signature_only_query_can_be_unknown() {
        let mut env = Env::default();
        seed_builtins(&mut env);
        env.funcs
            .insert("mystery".into(), FuncSpec::new(Ty::Nat, Ty::Nat));

        let query = parse_query_str("(any odd (map mystery (range 1 10)))").expect("valid query");
        let answer = answer_query(&env, &query).expect("query should run");

        assert_eq!(answer, None);
    }

    #[test]
    fn inferred_properties_from_body_drive_queries() {
        let mut env = Env::default();
        seed_builtins(&mut env);

        env.funcs
            .insert("f".into(), FuncSpec::new(Ty::Nat, Ty::Nat));
        let body = parse_op_str("(seq (mul 2) (add 2))").expect("valid op");
        env.funcs.get_mut("f").expect("f exists").body = Some(body);

        let query = Query::All(
            crate::ast::Pred::Even,
            Expr::Map("f".into(), Box::new(Expr::Range(1, 8))),
        );

        let answer = answer_query(&env, &query).expect("query should run");
        assert_eq!(answer, Some(true));
    }

    #[test]
    fn semantic_equivalence_matches_evaluation() {
        let mut env = Env::default();
        seed_builtins(&mut env);

        let lhs = parse_expr_str("(map add1 (range 1 4))").expect("valid expr");
        let rhs = parse_expr_str("(range 2 5)").expect("valid expr");

        let answer = equivalent(&env, EqMode::Semantic, &lhs, &rhs).expect("eq should run");
        assert_eq!(answer, Some(true));
    }

    #[test]
    fn set_equivalence_ignores_duplicates_and_order() {
        let mut env = Env::default();
        seed_builtins(&mut env);

        let mut const_one = FuncSpec::new(Ty::Nat, Ty::Nat);
        const_one.body = Some(Op::Pow(0));
        env.funcs.insert("const_one".into(), const_one);

        let lhs = parse_expr_str("(map const_one (range 1 3))").expect("valid lhs");
        let rhs = parse_expr_str("(range 1 1)").expect("valid rhs");

        let answer = equivalent(&env, EqMode::Set, &lhs, &rhs).expect("eq should run");
        assert_eq!(answer, Some(true));
    }
}
