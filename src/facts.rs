use std::collections::{BTreeSet, HashSet};
use std::fmt;

use tracing::{debug, trace};

use crate::ast::{Expr, FuncProp, Op, Ty};
use crate::env::{Env, FuncSpec};
use crate::typecheck::{require_nat_list, type_of_expr};

const MAX_EVAL_RANGE: i64 = 100_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tri {
    True,
    False,
    Unknown,
}

impl Default for Tri {
    fn default() -> Self {
        Self::Unknown
    }
}

impl fmt::Display for Tri {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Tri::True => write!(f, "true"),
            Tri::False => write!(f, "false"),
            Tri::Unknown => write!(f, "unknown"),
        }
    }
}

impl Tri {
    pub fn from_bool(value: bool) -> Self {
        if value { Self::True } else { Self::False }
    }
}

fn tri_and(lhs: Tri, rhs: Tri) -> Tri {
    match (lhs, rhs) {
        (Tri::False, _) | (_, Tri::False) => Tri::False,
        (Tri::True, Tri::True) => Tri::True,
        _ => Tri::Unknown,
    }
}

fn tri_implies_nonempty_false(value: Tri) -> Tri {
    match value {
        Tri::True => Tri::False,
        Tri::False => Tri::True,
        Tri::Unknown => Tri::Unknown,
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct CollectionFacts {
    pub nonempty: Tri,
    pub all_even: Tri,
    pub all_odd: Tri,
    pub sorted: Tri,
    pub unique: Tri,
}

impl CollectionFacts {
    pub fn canonical(&self) -> Tri {
        tri_and(self.sorted, self.unique)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EvalResult<T> {
    Value(T),
    Unknown,
    ResourceLimited(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Parity {
    Even,
    Odd,
}

#[derive(Clone, Copy, Debug)]
struct ParityMap {
    even_out: Parity,
    odd_out: Parity,
}

impl ParityMap {
    fn identity() -> Self {
        Self {
            even_out: Parity::Even,
            odd_out: Parity::Odd,
        }
    }

    fn apply(self, input: Parity) -> Parity {
        match input {
            Parity::Even => self.even_out,
            Parity::Odd => self.odd_out,
        }
    }

    // Composition in pipeline order: first self, then next.
    fn then(self, next: Self) -> Self {
        Self {
            even_out: next.apply(self.even_out),
            odd_out: next.apply(self.odd_out),
        }
    }
}

fn parity_map(op: &Op) -> ParityMap {
    match op {
        Op::Id => ParityMap::identity(),
        Op::Add(k) => {
            if k.rem_euclid(2) == 0 {
                ParityMap::identity()
            } else {
                ParityMap {
                    even_out: Parity::Odd,
                    odd_out: Parity::Even,
                }
            }
        }
        Op::Mul(k) => {
            if k.rem_euclid(2) == 0 {
                ParityMap {
                    even_out: Parity::Even,
                    odd_out: Parity::Even,
                }
            } else {
                ParityMap::identity()
            }
        }
        Op::Pow(power) => {
            if *power == 0 {
                ParityMap {
                    even_out: Parity::Odd,
                    odd_out: Parity::Odd,
                }
            } else {
                ParityMap::identity()
            }
        }
        Op::Compose(lhs, rhs) => parity_map(lhs).then(parity_map(rhs)),
    }
}

fn infer_monotone(op: &Op) -> bool {
    match op {
        Op::Id => true,
        Op::Add(_) => true,
        Op::Mul(k) => *k >= 0,
        Op::Pow(_) => true,
        Op::Compose(lhs, rhs) => infer_monotone(lhs) && infer_monotone(rhs),
    }
}

fn infer_injective(op: &Op) -> bool {
    match op {
        Op::Id => true,
        Op::Add(_) => true,
        Op::Mul(k) => *k != 0,
        Op::Pow(power) => *power > 0,
        Op::Compose(lhs, rhs) => infer_injective(lhs) && infer_injective(rhs),
    }
}

pub fn infer_props_from_body(op: &Op) -> BTreeSet<FuncProp> {
    let mut out = BTreeSet::new();

    let pmap = parity_map(op);
    if pmap.even_out == Parity::Even && pmap.odd_out == Parity::Even {
        out.insert(FuncProp::ProducesEven);
    }
    if pmap.even_out == Parity::Odd && pmap.odd_out == Parity::Odd {
        out.insert(FuncProp::ProducesOdd);
    }

    if infer_monotone(op) {
        out.insert(FuncProp::Monotone);
    }
    if infer_injective(op) {
        out.insert(FuncProp::Injective);
    }

    out
}

pub fn effective_props(spec: &FuncSpec) -> BTreeSet<FuncProp> {
    let mut props = spec.props.clone();
    if let Some(body) = &spec.body {
        props.extend(infer_props_from_body(body));
    }
    props
}

fn checked_add(lhs: i64, rhs: i64) -> Result<i64, String> {
    lhs.checked_add(rhs)
        .ok_or_else(|| format!("integer overflow in addition: {lhs} + {rhs}"))
}

fn checked_mul(lhs: i64, rhs: i64) -> Result<i64, String> {
    lhs.checked_mul(rhs)
        .ok_or_else(|| format!("integer overflow in multiplication: {lhs} * {rhs}"))
}

fn eval_op(op: &Op, input: i64) -> Result<i64, String> {
    match op {
        Op::Id => Ok(input),
        Op::Add(k) => checked_add(input, *k),
        Op::Mul(k) => checked_mul(input, *k),
        Op::Pow(power) => input
            .checked_pow(*power)
            .ok_or_else(|| format!("integer overflow in exponentiation: {input}^{power}")),
        Op::Compose(lhs, rhs) => {
            let mid = eval_op(lhs, input)?;
            eval_op(rhs, mid)
        }
    }
}

fn dedup_preserve_order(values: &[i64]) -> Vec<i64> {
    let mut out = Vec::with_capacity(values.len());
    let mut seen = HashSet::new();
    for value in values {
        if seen.insert(*value) {
            out.push(*value);
        }
    }
    out
}

fn canonicalize(values: &[i64]) -> Vec<i64> {
    let mut out = values.to_vec();
    out.sort_unstable();
    out.dedup();
    out
}

pub fn eval_expr(env: &Env, expr: &Expr) -> Result<EvalResult<Vec<i64>>, String> {
    trace!(?expr, "eval_expr start");

    let ty = type_of_expr(env, expr)?;
    require_nat_list(&ty)?;
    if facts_of_expr(env, expr)?.nonempty == Tri::False {
        return Ok(EvalResult::Value(Vec::new()));
    }

    let value = match expr {
        Expr::Range(start, end) => {
            if start > end {
                EvalResult::Value(Vec::new())
            } else {
                let len = i128::from(*end) - i128::from(*start) + 1;
                if len > i128::from(MAX_EVAL_RANGE) {
                    return Ok(EvalResult::ResourceLimited(format!(
                        "range [{start}, {end}] is too large to evaluate (max {MAX_EVAL_RANGE} elements)"
                    )));
                }
                EvalResult::Value((*start..=*end).collect())
            }
        }
        Expr::Map(function, inner) => {
            let path = env.resolve(function)?;
            let mut bodies = Vec::new();
            for name in path.steps() {
                let Some(body) = &env.funcs[name].body else {
                    debug!(
                        function,
                        name, "map evaluation is unknown because body is missing"
                    );
                    return Ok(EvalResult::Unknown);
                };
                bodies.push(body);
            }

            let inner_values = match eval_expr(env, inner)? {
                EvalResult::Value(v) => v,
                EvalResult::Unknown => return Ok(EvalResult::Unknown),
                EvalResult::ResourceLimited(reason) => {
                    return Ok(EvalResult::ResourceLimited(reason));
                }
            };
            let mut out = Vec::with_capacity(inner_values.len());
            for input in inner_values {
                let mut value = input;
                for body in &bodies {
                    value = eval_op(body, value)?;
                }
                out.push(value);
            }
            EvalResult::Value(out)
        }
        Expr::Sort(inner) => match eval_expr(env, inner)? {
            EvalResult::Value(mut values) => {
                values.sort_unstable();
                EvalResult::Value(values)
            }
            EvalResult::Unknown => EvalResult::Unknown,
            EvalResult::ResourceLimited(reason) => EvalResult::ResourceLimited(reason),
        },
        Expr::Unique(inner) => match eval_expr(env, inner)? {
            EvalResult::Value(values) => EvalResult::Value(dedup_preserve_order(&values)),
            EvalResult::Unknown => EvalResult::Unknown,
            EvalResult::ResourceLimited(reason) => EvalResult::ResourceLimited(reason),
        },
        Expr::Canon(inner) => match eval_expr(env, inner)? {
            EvalResult::Value(values) => EvalResult::Value(canonicalize(&values)),
            EvalResult::Unknown => EvalResult::Unknown,
            EvalResult::ResourceLimited(reason) => EvalResult::ResourceLimited(reason),
        },
    };

    trace!(?value, "eval_expr done");
    Ok(value)
}

fn range_facts(start: i64, end: i64) -> CollectionFacts {
    if start > end {
        return CollectionFacts {
            nonempty: Tri::False,
            all_even: Tri::True,
            all_odd: Tri::True,
            sorted: Tri::True,
            unique: Tri::True,
        };
    }

    let len = (i128::from(end) - i128::from(start)) + 1;
    let (all_even, all_odd) = if len == 1 {
        if start.rem_euclid(2) == 0 {
            (Tri::True, Tri::False)
        } else {
            (Tri::False, Tri::True)
        }
    } else {
        (Tri::False, Tri::False)
    };

    CollectionFacts {
        nonempty: Tri::True,
        all_even,
        all_odd,
        sorted: Tri::True,
        unique: Tri::True,
    }
}

/// Transfer facts across one validated primitive in pipeline order.
fn transfer_map_facts(base: CollectionFacts, spec: &FuncSpec) -> CollectionFacts {
    let props = effective_props(spec);

    let mut facts = CollectionFacts {
        nonempty: base.nonempty,
        all_even: Tri::Unknown,
        all_odd: Tri::Unknown,
        sorted: Tri::Unknown,
        unique: Tri::Unknown,
    };

    let produces_even = props.contains(&FuncProp::ProducesEven);
    let produces_odd = props.contains(&FuncProp::ProducesOdd);

    if facts.nonempty == Tri::False {
        facts.all_even = Tri::True;
        facts.all_odd = Tri::True;
        facts.sorted = Tri::True;
        facts.unique = Tri::True;
    } else {
        if produces_even {
            facts.all_even = Tri::True;
            facts.all_odd = tri_implies_nonempty_false(facts.nonempty);
        }
        if produces_odd {
            facts.all_odd = Tri::True;
            facts.all_even = tri_implies_nonempty_false(facts.nonempty);
        }
    }

    if props.contains(&FuncProp::Monotone) && base.sorted == Tri::True {
        facts.sorted = Tri::True;
    }
    if props.contains(&FuncProp::Injective) && base.unique == Tri::True {
        facts.unique = Tri::True;
    }

    if base.nonempty != Tri::False {
        if let Some(body) = &spec.body {
            let mapping = parity_map(body);
            let (even, odd) = match (mapping.even_out, mapping.odd_out) {
                (Parity::Even, Parity::Odd) => (base.all_even, base.all_odd),
                (Parity::Odd, Parity::Even) => (base.all_odd, base.all_even),
                (Parity::Even, Parity::Even) => {
                    (Tri::True, tri_implies_nonempty_false(base.nonempty))
                }
                (Parity::Odd, Parity::Odd) => {
                    (tri_implies_nonempty_false(base.nonempty), Tri::True)
                }
            };
            facts.all_even = even;
            facts.all_odd = odd;
        }
    }
    if spec.output != Ty::Nat {
        facts.all_even = Tri::Unknown;
        facts.all_odd = Tri::Unknown;
        facts.sorted = Tri::Unknown;
    }
    facts
}

/// Guaranteed whole-path properties, not independent assumptions.
pub fn path_props(env: &Env, name: &str) -> Result<BTreeSet<FuncProp>, String> {
    let path = env.resolve(name)?;
    let sig = path.signature();
    let numeric = sig.input == Ty::Nat;
    let mut facts = CollectionFacts {
        nonempty: Tri::True,
        sorted: if numeric { Tri::True } else { Tri::Unknown },
        unique: Tri::True,
        ..CollectionFacts::default()
    };
    for name in path.steps() {
        facts = transfer_map_facts(facts, &env.funcs[name]);
    }
    let mut props = BTreeSet::new();
    if facts.all_even == Tri::True {
        props.insert(FuncProp::ProducesEven);
    }
    if facts.all_odd == Tri::True {
        props.insert(FuncProp::ProducesOdd);
    }
    if numeric && sig.output == Ty::Nat && facts.sorted == Tri::True {
        props.insert(FuncProp::Monotone);
    }
    if facts.unique == Tri::True {
        props.insert(FuncProp::Injective);
    }
    Ok(props)
}

pub fn facts_of_expr(env: &Env, expr: &Expr) -> Result<CollectionFacts, String> {
    trace!(?expr, "facts_of_expr start");

    let ty = type_of_expr(env, expr)?;

    let mut facts = match expr {
        Expr::Range(start, end) => range_facts(*start, *end),
        Expr::Map(function, inner) => {
            let base = facts_of_expr(env, inner)?;
            let path = env.resolve(function)?;
            let mut facts = base;
            for name in path.steps() {
                facts = transfer_map_facts(facts, &env.funcs[name]);
            }

            facts
        }
        Expr::Sort(inner) => {
            let base = facts_of_expr(env, inner)?;
            CollectionFacts {
                nonempty: base.nonempty,
                all_even: base.all_even,
                all_odd: base.all_odd,
                sorted: Tri::True,
                unique: base.unique,
            }
        }
        Expr::Unique(inner) => {
            let base = facts_of_expr(env, inner)?;
            CollectionFacts {
                nonempty: base.nonempty,
                all_even: base.all_even,
                all_odd: base.all_odd,
                sorted: base.sorted,
                unique: Tri::True,
            }
        }
        Expr::Canon(inner) => {
            let base = facts_of_expr(env, inner)?;
            CollectionFacts {
                nonempty: base.nonempty,
                all_even: base.all_even,
                all_odd: base.all_odd,
                sorted: Tri::True,
                unique: Tri::True,
            }
        }
    };

    if ty != Ty::List(Box::new(Ty::Nat)) {
        facts.all_even = Tri::Unknown;
        facts.all_odd = Tri::Unknown;
        facts.sorted = Tri::Unknown;
    }

    debug!(?facts, "facts_of_expr done");
    Ok(facts)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::Ty;
    use crate::env::{Env, FuncSpec, seed_builtins};

    #[test]
    fn infer_even_from_mul_two() {
        let props = infer_props_from_body(&Op::Mul(2));
        assert!(props.contains(&FuncProp::ProducesEven));
        assert!(props.contains(&FuncProp::Monotone));
        assert!(props.contains(&FuncProp::Injective));
    }

    #[test]
    fn eval_unknown_when_function_body_missing() {
        let mut env = Env::default();
        seed_builtins(&mut env);
        env.funcs
            .insert("mystery".into(), FuncSpec::new(Ty::Nat, Ty::Nat));

        let expr = Expr::Map("mystery".into(), Box::new(Expr::Range(1, 3)));
        let result = eval_expr(&env, &expr).expect("evaluation should not type-error");
        assert_eq!(result, EvalResult::Unknown);
    }

    #[test]
    fn range_facts_capture_parity_for_singleton() {
        let facts = range_facts(4, 4);
        assert_eq!(facts.nonempty, Tri::True);
        assert_eq!(facts.all_even, Tri::True);
        assert_eq!(facts.all_odd, Tri::False);
    }
}
