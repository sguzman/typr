use tracing::{debug, trace};

use crate::ast::{Expr, FuncProp, Op, Ty};
use crate::env::{Env, FuncSpec};
use crate::facts::infer_props_from_body;

pub fn validate_nat_body(spec: &FuncSpec, body: &Op) -> Result<(), String> {
    if spec.input != Ty::Nat || spec.output != Ty::Nat {
        return Err("arithmetic bodies require Nat -> Nat".to_string());
    }
    fn nonnegative(op: &Op) -> bool {
        match op {
            Op::Add(k) | Op::Mul(k) => *k >= 0,
            Op::Compose(lhs, rhs) => nonnegative(lhs) && nonnegative(rhs),
            Op::Id | Op::Pow(_) => true,
        }
    }
    if !nonnegative(body) {
        return Err("Nat bodies require nonnegative arithmetic constants".to_string());
    }
    Ok(())
}

// A finite cardinality is exact when representable; None denotes infinite or
// too large to represent. The latter cases must not be compared as exact sizes.
pub fn finite_cardinality(ty: &Ty) -> Option<u64> {
    match ty {
        Ty::Bool => Some(2),
        Ty::Nat | Ty::List(_) => None,
        Ty::Prod(a, b) => finite_cardinality(a)?.checked_mul(finite_cardinality(b)?),
        Ty::Sum(a, b) => finite_cardinality(a)?.checked_add(finite_cardinality(b)?),
        Ty::Arrow(input, output) => {
            let exponent = u32::try_from(finite_cardinality(input)?).ok()?;
            finite_cardinality(output)?.checked_pow(exponent)
        }
    }
}

pub fn cardinality_lower_bound(ty: &Ty) -> u64 {
    match ty {
        Ty::Bool => 2,
        Ty::Nat | Ty::List(_) => u64::MAX,
        Ty::Prod(a, b) => cardinality_lower_bound(a).saturating_mul(cardinality_lower_bound(b)),
        Ty::Sum(a, b) => cardinality_lower_bound(a).saturating_add(cardinality_lower_bound(b)),
        Ty::Arrow(input, output) => {
            let base = cardinality_lower_bound(output);
            let exponent = cardinality_lower_bound(input);
            match u32::try_from(exponent) {
                Ok(n) => base.saturating_pow(n),
                Err(_) => u64::MAX,
            }
        }
    }
}

pub fn validate_spec(spec: &FuncSpec) -> Result<(), String> {
    let even = spec.props.contains(&FuncProp::ProducesEven);
    let odd = spec.props.contains(&FuncProp::ProducesOdd);
    if even && odd {
        return Err("conflicting parity assumptions".to_string());
    }
    if (even || odd) && spec.output != Ty::Nat {
        return Err("parity assumptions require Nat output".to_string());
    }
    if spec.props.contains(&FuncProp::Monotone) && (spec.input != Ty::Nat || spec.output != Ty::Nat)
    {
        return Err("monotonicity currently requires Nat -> Nat".to_string());
    }
    if spec.props.contains(&FuncProp::Injective) {
        if let Some(size) = finite_cardinality(&spec.output) {
            if cardinality_lower_bound(&spec.input) > size {
                return Err(
                    "injectivity impossible: input carrier exceeds output carrier".to_string(),
                );
            }
        }
    }
    if let Some(body) = &spec.body {
        validate_nat_body(spec, body)?;
        let inferred = infer_props_from_body(body);
        for prop in &spec.props {
            if !inferred.contains(prop) {
                return Err(format!("body does not establish assumed property {prop}"));
            }
        }
    }
    Ok(())
}

pub fn require_nat_list(ty: &Ty) -> Result<(), String> {
    if *ty != Ty::List(Box::new(Ty::Nat)) {
        return Err(format!("numeric operation requires (List Nat), got {ty}"));
    }
    Ok(())
}

pub fn type_of_expr(env: &Env, expr: &Expr) -> Result<Ty, String> {
    trace!(?expr, "type_of_expr start");

    let ty = match expr {
        Expr::Range(a, b) => {
            debug!(start = *a, end = *b, "typing range");
            if *a < 0 || *b < 0 {
                return Err("Nat range endpoints must be nonnegative".to_string());
            }
            Ty::List(Box::new(Ty::Nat))
        }
        Expr::Map(name, inner) => {
            debug!(function = name, "typing map");
            let inner_ty = type_of_expr(env, inner)?;
            let path = env.resolve(name)?;
            let func = path.signature();

            match inner_ty {
                Ty::List(elem_ty) => {
                    if *elem_ty != func.input {
                        return Err(format!(
                            "map input mismatch: function '{name}' expects {}, but list element type is {}",
                            func.input, elem_ty
                        ));
                    }
                    Ty::List(Box::new(func.output.clone()))
                }
                other => {
                    return Err(format!(
                        "map expects a list expression as input, got type {other}"
                    ));
                }
            }
        }
        Expr::Sort(inner) => {
            debug!("typing sort");
            let inner_ty = type_of_expr(env, inner)?;
            match inner_ty {
                Ty::List(elem_ty) => {
                    if *elem_ty != Ty::Nat {
                        return Err(format!(
                            "sort currently supports only (List Nat), got (List {elem_ty})"
                        ));
                    }
                    Ty::List(elem_ty)
                }
                other => {
                    return Err(format!("sort expects a list expression, got type {other}"));
                }
            }
        }
        Expr::Unique(inner) | Expr::Canon(inner) => {
            let tag = if matches!(expr, Expr::Unique(_)) {
                "unique"
            } else {
                "canon"
            };
            debug!(constructor = tag, "typing refinement constructor");
            let inner_ty = type_of_expr(env, inner)?;
            match inner_ty {
                Ty::List(elem_ty) => {
                    if matches!(expr, Expr::Canon(_)) && *elem_ty != Ty::Nat {
                        return Err("canon currently supports only (List Nat)".to_string());
                    }
                    Ty::List(elem_ty)
                }
                other => {
                    return Err(format!("{tag} expects a list expression, got type {other}"));
                }
            }
        }
    };

    trace!(?expr, ty = %ty, "type_of_expr done");
    Ok(ty)
}
