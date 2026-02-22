use tracing::{debug, trace};

use crate::ast::{Expr, Ty};
use crate::env::Env;

pub fn type_of_expr(env: &Env, expr: &Expr) -> Result<Ty, String> {
    trace!(?expr, "type_of_expr start");

    let ty = match expr {
        Expr::Range(a, b) => {
            debug!(start = *a, end = *b, "typing range");
            Ty::List(Box::new(Ty::Nat))
        }
        Expr::Map(name, inner) => {
            debug!(function = name, "typing map");
            let inner_ty = type_of_expr(env, inner)?;
            let func = env
                .funcs
                .get(name)
                .ok_or_else(|| format!("unknown function '{name}'"))?;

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
                Ty::List(elem_ty) => Ty::List(elem_ty),
                other => {
                    return Err(format!("{tag} expects a list expression, got type {other}"));
                }
            }
        }
    };

    trace!(?expr, ty = %ty, "type_of_expr done");
    Ok(ty)
}
