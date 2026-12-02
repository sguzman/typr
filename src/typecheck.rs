use tracing::{debug, trace};

use crate::ast::{Expr, Op, Ty};
use crate::env::{Env, FuncSpec};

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
            let func = env
                .funcs
                .get(name)
                .ok_or_else(|| format!("unknown function '{name}'"))?;

            if let Some(body) = &func.body {
                validate_nat_body(func, body)?;
            }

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
