use std::collections::{BTreeMap, HashSet};

use tracing::{debug, trace};

use crate::ast::{CollectionPred, EqMode, Expr, FuncProp, ParitySet, Pred, Query, Ty};
use crate::env::Env;
use crate::facts::{EvalResult, Tri, eval_expr, facts_of_expr};
use crate::typecheck::{require_nat_list, type_of_expr};

fn tri_to_option(value: Tri) -> Option<bool> {
    match value {
        Tri::True => Some(true),
        Tri::False => Some(false),
        Tri::Unknown => None,
    }
}

fn any_from_facts(pred: &Pred, nonempty: Tri, all_even: Tri, all_odd: Tri) -> Option<bool> {
    let (all_pred, all_neg) = match pred.parity_set() {
        ParitySet::Empty => return Some(false),
        ParitySet::Full => return tri_to_option(nonempty),
        ParitySet::Even => (all_even, all_odd),
        ParitySet::Odd => (all_odd, all_even),
    };

    if all_neg == Tri::False {
        return Some(true);
    }
    match nonempty {
        Tri::False => Some(false),
        Tri::True => {
            if all_pred == Tri::True {
                Some(true)
            } else if all_neg == Tri::True {
                Some(false)
            } else {
                None
            }
        }
        Tri::Unknown => {
            if all_neg == Tri::True {
                Some(false)
            } else {
                None
            }
        }
    }
}

fn all_from_facts(pred: &Pred, nonempty: Tri, all_even: Tri, all_odd: Tri) -> Option<bool> {
    match pred.parity_set() {
        ParitySet::Empty => tri_to_option(nonempty).map(|value| !value),
        ParitySet::Full => Some(true),
        ParitySet::Even => tri_to_option(all_even),
        ParitySet::Odd => tri_to_option(all_odd),
    }
}

fn is_sorted(values: &[i64]) -> bool {
    values.windows(2).all(|pair| pair[0] <= pair[1])
}

fn is_unique(values: &[i64]) -> bool {
    let mut seen = HashSet::with_capacity(values.len());
    values.iter().all(|value| seen.insert(*value))
}

fn canonicalize(values: &[i64]) -> Vec<i64> {
    let mut out = values.to_vec();
    out.sort_unstable();
    out.dedup();
    out
}

fn eval_query_on_values(query: &Query, values: &[i64]) -> bool {
    match query {
        Query::Any(pred, _) => values
            .iter()
            .any(|value| pred.matches_parity(value.rem_euclid(2) == 0)),
        Query::All(pred, _) => values
            .iter()
            .all(|value| pred.matches_parity(value.rem_euclid(2) == 0)),
        Query::Is(pred, _) => match pred {
            CollectionPred::Sorted => is_sorted(values),
            CollectionPred::Unique => is_unique(values),
            CollectionPred::Canonical => is_sorted(values) && is_unique(values),
        },
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reason {
    Logical(ParitySet),
    Structural,
    Concrete { elements: usize },
    MissingBody,
    UnsupportedCarrier,
    ResourceLimited(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dependency {
    pub name: String,
    pub explicit_properties: Vec<FuncProp>,
    pub has_body: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Explanation {
    pub answer: Option<bool>,
    pub reason: Reason,
    /// Conservative inventory, not a minimal proof or exact premise trace.
    pub dependencies: Vec<Dependency>,
}

fn dependencies(env: &Env, expr: &Expr) -> Result<Vec<Dependency>, String> {
    fn collect(
        env: &Env,
        expr: &Expr,
        names: &mut BTreeMap<String, Dependency>,
    ) -> Result<(), String> {
        match expr {
            Expr::Range(_, _) => {}
            Expr::Map(name, inner) => {
                collect(env, inner, names)?;
                for step in env.resolve(name)?.steps() {
                    let spec = &env.funcs[step];
                    names.insert(
                        step.clone(),
                        Dependency {
                            name: step.clone(),
                            explicit_properties: spec.props.iter().cloned().collect(),
                            has_body: spec.body.is_some(),
                        },
                    );
                }
            }
            Expr::Sort(inner) | Expr::Unique(inner) | Expr::Canon(inner) => {
                collect(env, inner, names)?;
            }
        }
        Ok(())
    }
    let mut names = BTreeMap::new();
    collect(env, expr, &mut names)?;
    Ok(names.into_values().collect())
}

pub fn answer_query(env: &Env, query: &Query) -> Result<Option<bool>, String> {
    Ok(explain_query(env, query)?.answer)
}

pub fn explain_query(env: &Env, query: &Query) -> Result<Explanation, String> {
    trace!(?query, "answer_query start");

    let expr = match query {
        Query::Any(_, expr) | Query::All(_, expr) | Query::Is(_, expr) => expr,
    };

    let ty = type_of_expr(env, expr)?;
    let generic_unique = matches!(query, Query::Is(CollectionPred::Unique, _));
    if !generic_unique {
        require_nat_list(&ty)?;
    }
    let facts = facts_of_expr(env, expr)?;
    let dependencies = dependencies(env, expr)?;

    let structural = match query {
        Query::Any(pred, _) => any_from_facts(pred, facts.nonempty, facts.all_even, facts.all_odd),
        Query::All(pred, _) => all_from_facts(pred, facts.nonempty, facts.all_even, facts.all_odd),
        Query::Is(pred, _) => match pred {
            CollectionPred::Sorted => tri_to_option(facts.sorted),
            CollectionPred::Unique => tri_to_option(facts.unique),
            CollectionPred::Canonical => tri_to_option(facts.canonical()),
        },
    };

    if structural.is_some() {
        debug!(
            ?query,
            ?structural,
            "answer_query resolved from structural facts"
        );
        let reason = match query {
            Query::Any(pred, _) | Query::All(pred, _) => match pred.parity_set() {
                set @ (ParitySet::Empty | ParitySet::Full) => Reason::Logical(set),
                _ => Reason::Structural,
            },
            Query::Is(_, _) => Reason::Structural,
        };
        return Ok(Explanation {
            answer: structural,
            reason,
            dependencies,
        });
    }

    if ty != Ty::List(Box::new(Ty::Nat)) {
        return Ok(Explanation {
            answer: None,
            reason: Reason::UnsupportedCarrier,
            dependencies,
        });
    }

    let (answer, reason) = match eval_expr(env, expr)? {
        EvalResult::Value(values) => (
            Some(eval_query_on_values(query, &values)),
            Reason::Concrete {
                elements: values.len(),
            },
        ),
        EvalResult::Unknown => (None, Reason::MissingBody),
        EvalResult::ResourceLimited(reason) => (None, Reason::ResourceLimited(reason)),
    };

    debug!(?query, ?answer, ?reason, "answer_query fallback result");
    Ok(Explanation {
        answer,
        reason,
        dependencies,
    })
}

fn bag(values: &[i64]) -> BTreeMap<i64, usize> {
    let mut out = BTreeMap::new();
    for value in values {
        *out.entry(*value).or_insert(0) += 1;
    }
    out
}

fn eval_equivalence_on_values(mode: EqMode, lhs: &[i64], rhs: &[i64]) -> bool {
    match mode {
        EqMode::Syntactic | EqMode::Semantic => lhs == rhs,
        EqMode::Permutation => bag(lhs) == bag(rhs),
        EqMode::Set | EqMode::Canonical => canonicalize(lhs) == canonicalize(rhs),
    }
}

fn normalize_sort(inner: Expr) -> Expr {
    match inner {
        Expr::Sort(inner2) => Expr::Sort(inner2),
        Expr::Unique(inner2) => Expr::Canon(inner2),
        Expr::Canon(inner2) => Expr::Canon(inner2),
        other => Expr::Sort(Box::new(other)),
    }
}

fn normalize_unique(inner: Expr) -> Expr {
    match inner {
        Expr::Unique(inner2) => Expr::Unique(inner2),
        Expr::Sort(inner2) => Expr::Canon(inner2),
        Expr::Canon(inner2) => Expr::Canon(inner2),
        other => Expr::Unique(Box::new(other)),
    }
}

fn normalize_canon(inner: Expr) -> Expr {
    match inner {
        Expr::Canon(inner2) => Expr::Canon(inner2),
        Expr::Sort(inner2) => Expr::Canon(inner2),
        Expr::Unique(inner2) => Expr::Canon(inner2),
        other => Expr::Canon(Box::new(other)),
    }
}

pub fn normalize_expr(expr: &Expr) -> Expr {
    match expr {
        Expr::Range(a, b) => Expr::Range(*a, *b),
        Expr::Map(function, inner) => {
            Expr::Map(function.clone(), Box::new(normalize_expr(inner.as_ref())))
        }
        Expr::Sort(inner) => normalize_sort(normalize_expr(inner.as_ref())),
        Expr::Unique(inner) => normalize_unique(normalize_expr(inner.as_ref())),
        Expr::Canon(inner) => normalize_canon(normalize_expr(inner.as_ref())),
    }
}

/// Normalize sequence-preserving laws after validating the original expression.
pub fn normalize_typed(env: &Env, expr: &Expr) -> Result<Expr, String> {
    fn expand(env: &Env, expr: &Expr) -> Result<Expr, String> {
        Ok(match expr {
            Expr::Range(a, b) => Expr::Range(*a, *b),
            Expr::Map(name, inner) => {
                let mut result = expand(env, inner)?;
                for step in env.resolve(name)?.steps() {
                    result = Expr::Map(step.clone(), Box::new(result));
                }
                result
            }
            Expr::Sort(inner) => normalize_sort(expand(env, inner)?),
            Expr::Unique(inner) => normalize_unique(expand(env, inner)?),
            Expr::Canon(inner) => normalize_canon(expand(env, inner)?),
        })
    }
    let ty = type_of_expr(env, expr)?;
    let normalized = expand(env, expr)?;
    if type_of_expr(env, &normalized)? != ty {
        return Err("normalization changed expression type".to_string());
    }
    Ok(normalized)
}

/// A relation-specific comparison key, not a sequence rewrite.
fn relation_key(mode: EqMode, expr: &Expr) -> Expr {
    match expr {
        Expr::Range(a, b) => Expr::Range(*a, *b),
        Expr::Map(name, inner) => Expr::Map(name.clone(), Box::new(relation_key(mode, inner))),
        Expr::Sort(inner) => relation_key(mode, inner),
        Expr::Unique(inner) | Expr::Canon(inner) => {
            if matches!(mode, EqMode::Set | EqMode::Canonical) {
                relation_key(mode, inner)
            } else {
                // Deduplication maps equal supports to equal multiplicities,
                // but does not preserve the original multiplicities.
                Expr::Unique(Box::new(relation_key(EqMode::Set, inner)))
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EqualityReason {
    TypeMismatch,
    Syntax,
    SequenceNormalForm,
    RelationKey,
    Emptiness,
    Concrete { left: usize, right: usize },
    UnsupportedCarrier,
    MissingBody,
    ResourceLimited(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EqualityExplanation {
    pub answer: Option<bool>,
    pub reason: EqualityReason,
}

pub fn equivalent(env: &Env, mode: EqMode, lhs: &Expr, rhs: &Expr) -> Result<Option<bool>, String> {
    Ok(explain_equivalence(env, mode, lhs, rhs)?.answer)
}

pub fn explain_equivalence(
    env: &Env,
    mode: EqMode,
    lhs: &Expr,
    rhs: &Expr,
) -> Result<EqualityExplanation, String> {
    trace!(?mode, ?lhs, ?rhs, "equivalent start");
    let result = |answer, reason| Ok(EqualityExplanation { answer, reason });
    let lhs_ty = type_of_expr(env, lhs)?;
    let rhs_ty = type_of_expr(env, rhs)?;
    if lhs_ty != rhs_ty {
        return result(Some(false), EqualityReason::TypeMismatch);
    }
    if mode == EqMode::Syntactic {
        return result(Some(lhs == rhs), EqualityReason::Syntax);
    }
    let lhs_normal = normalize_typed(env, lhs)?;
    let rhs_normal = normalize_typed(env, rhs)?;
    if lhs_normal == rhs_normal {
        return result(Some(true), EqualityReason::SequenceNormalForm);
    }
    if matches!(mode, EqMode::Permutation | EqMode::Set | EqMode::Canonical)
        && relation_key(mode, &lhs_normal) == relation_key(mode, &rhs_normal)
    {
        return result(Some(true), EqualityReason::RelationKey);
    }
    let lhs_nonempty = facts_of_expr(env, lhs)?.nonempty;
    let rhs_nonempty = facts_of_expr(env, rhs)?.nonempty;
    match (lhs_nonempty, rhs_nonempty) {
        (Tri::False, Tri::False) => return result(Some(true), EqualityReason::Emptiness),
        (Tri::True, Tri::False) | (Tri::False, Tri::True) => {
            return result(Some(false), EqualityReason::Emptiness);
        }
        _ => {}
    }
    if lhs_ty != Ty::List(Box::new(Ty::Nat)) {
        return result(None, EqualityReason::UnsupportedCarrier);
    }
    let lhs_values = eval_expr(env, lhs)?;
    let rhs_values = eval_expr(env, rhs)?;
    match (lhs_values, rhs_values) {
        (EvalResult::Value(lhs), EvalResult::Value(rhs)) => result(
            Some(eval_equivalence_on_values(mode, &lhs, &rhs)),
            EqualityReason::Concrete {
                left: lhs.len(),
                right: rhs.len(),
            },
        ),
        (EvalResult::ResourceLimited(reason), _) | (_, EvalResult::ResourceLimited(reason)) => {
            result(None, EqualityReason::ResourceLimited(reason))
        }
        _ => result(None, EqualityReason::MissingBody),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::env::{Env, seed_builtins};
    use crate::parser::{parse_expr_str, parse_query_str};

    #[test]
    fn canonical_normalizer_merges_sort_unique_orderings() {
        let a = parse_expr_str("(unique (sort (range 1 5)))").expect("valid expr");
        let b = parse_expr_str("(sort (unique (range 1 5)))").expect("valid expr");
        assert_eq!(normalize_expr(&a), normalize_expr(&b));
    }

    #[test]
    fn any_odd_over_double_range_is_false() {
        let mut env = Env::default();
        seed_builtins(&mut env);
        let query = parse_query_str("(any odd (map double (range 1 10)))").expect("valid query");
        let ans = answer_query(&env, &query).expect("query should succeed");
        assert_eq!(ans, Some(false));
    }

    #[test]
    fn canonical_equivalence_handles_sort_unique_commutation() {
        let mut env = Env::default();
        seed_builtins(&mut env);

        let lhs = parse_expr_str("(unique (sort (range 1 10)))").expect("valid lhs");
        let rhs = parse_expr_str("(sort (unique (range 1 10)))").expect("valid rhs");

        let ans = equivalent(&env, EqMode::Canonical, &lhs, &rhs).expect("eq should succeed");
        assert_eq!(ans, Some(true));
    }
}
