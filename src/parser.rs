use tracing::{debug, trace};

use crate::ast::{CollectionPred, Expr, Op, Pred, Query, Sexp, Ty};

pub fn tokenize(input: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();

    for ch in input.chars() {
        match ch {
            '(' | ')' => {
                if !cur.trim().is_empty() {
                    out.push(cur.trim().to_string());
                }
                cur.clear();
                out.push(ch.to_string());
            }
            ' ' | '\t' | '\n' | '\r' => {
                if !cur.trim().is_empty() {
                    out.push(cur.trim().to_string());
                }
                cur.clear();
            }
            _ => cur.push(ch),
        }
    }

    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }

    out
}

fn parse_sexp_tokens(tokens: &[String], pos: &mut usize) -> Result<Sexp, String> {
    if *pos >= tokens.len() {
        return Err("unexpected end of input".to_string());
    }

    let tok = &tokens[*pos];
    if tok == "(" {
        *pos += 1;
        let mut items = Vec::new();
        while *pos < tokens.len() && tokens[*pos] != ")" {
            items.push(parse_sexp_tokens(tokens, pos)?);
        }
        if *pos >= tokens.len() || tokens[*pos] != ")" {
            return Err("missing ')'".to_string());
        }
        *pos += 1;
        Ok(Sexp::List(items))
    } else if tok == ")" {
        Err("unexpected ')'".to_string())
    } else {
        *pos += 1;
        Ok(Sexp::Atom(tok.clone()))
    }
}

pub fn parse_sexp(input: &str) -> Result<Sexp, String> {
    let tokens = tokenize(input);
    trace!(?tokens, "parse_sexp tokens");

    let mut pos = 0;
    let sexp = parse_sexp_tokens(&tokens, &mut pos)?;
    if pos != tokens.len() {
        return Err(format!(
            "trailing tokens starting at position {}: {:?}",
            pos,
            &tokens[pos..]
        ));
    }

    Ok(sexp)
}

pub fn parse_two_sexps(input: &str) -> Result<(Sexp, Sexp), String> {
    let tokens = tokenize(input);
    trace!(?tokens, "parse_two_sexps tokens");

    let mut pos = 0;
    let lhs = parse_sexp_tokens(&tokens, &mut pos)?;
    let rhs = parse_sexp_tokens(&tokens, &mut pos)?;

    if pos != tokens.len() {
        return Err(format!(
            "trailing tokens starting at position {}: {:?}",
            pos,
            &tokens[pos..]
        ));
    }

    Ok((lhs, rhs))
}

fn atom_i64(s: &Sexp) -> Result<i64, String> {
    match s {
        Sexp::Atom(a) => a
            .parse::<i64>()
            .map_err(|_| format!("expected integer atom, got '{a}'")),
        _ => Err("expected integer atom".to_string()),
    }
}

fn atom_u32(s: &Sexp) -> Result<u32, String> {
    match s {
        Sexp::Atom(a) => a
            .parse::<u32>()
            .map_err(|_| format!("expected unsigned integer atom, got '{a}'")),
        _ => Err("expected unsigned integer atom".to_string()),
    }
}

fn atom_str(s: &Sexp) -> Result<&str, String> {
    match s {
        Sexp::Atom(a) => Ok(a.as_str()),
        _ => Err("expected atom".to_string()),
    }
}

pub fn parse_ty_atom(atom: &str) -> Result<Ty, String> {
    match atom {
        "Nat" | "nat" => Ok(Ty::Nat),
        "Bool" | "bool" => Ok(Ty::Bool),
        _ => Err(format!("unknown type atom '{atom}'")),
    }
}

pub fn parse_ty_from_sexp(sexp: &Sexp) -> Result<Ty, String> {
    match sexp {
        Sexp::Atom(atom) => parse_ty_atom(atom),
        Sexp::List(items) => {
            if items.is_empty() {
                return Err("empty type list".to_string());
            }
            match atom_str(&items[0])? {
                "List" | "list" => {
                    if items.len() != 2 {
                        return Err("List expects exactly one type argument".to_string());
                    }
                    let inner = parse_ty_from_sexp(&items[1])?;
                    Ok(Ty::List(Box::new(inner)))
                }
                "Prod" | "prod" | "Sum" | "sum" => {
                    if items.len() != 3 {
                        return Err("Prod and Sum expect exactly two type arguments".to_string());
                    }
                    let left = Box::new(parse_ty_from_sexp(&items[1])?);
                    let right = Box::new(parse_ty_from_sexp(&items[2])?);
                    match atom_str(&items[0])? {
                        "Prod" | "prod" => Ok(Ty::Prod(left, right)),
                        _ => Ok(Ty::Sum(left, right)),
                    }
                }
                "->" => {
                    if items.len() != 3 {
                        return Err("(-> A B) expects exactly two type arguments".to_string());
                    }
                    let input = parse_ty_from_sexp(&items[1])?;
                    let output = parse_ty_from_sexp(&items[2])?;
                    Ok(Ty::Arrow(Box::new(input), Box::new(output)))
                }
                other => Err(format!("unknown type constructor '{other}'")),
            }
        }
    }
}

pub fn parse_ty(input: &str) -> Result<Ty, String> {
    if input.trim_start().starts_with('(') {
        let sexp = parse_sexp(input)?;
        parse_ty_from_sexp(&sexp)
    } else {
        parse_ty_atom(input.trim())
    }
}

pub fn parse_pred(s: &Sexp) -> Result<Pred, String> {
    match s {
        Sexp::Atom(atom) => match atom.as_str() {
            "even" | "Even" => Ok(Pred::Even),
            "odd" | "Odd" => Ok(Pred::Odd),
            other => Err(format!("unknown predicate '{other}' (expected even|odd)")),
        },
        Sexp::List(items) => match items.as_slice() {
            [Sexp::Atom(op), inner] if op == "not" => Ok(Pred::Not(Box::new(parse_pred(inner)?))),
            [Sexp::Atom(op), lhs, rhs] if op == "and" => Ok(Pred::And(
                Box::new(parse_pred(lhs)?),
                Box::new(parse_pred(rhs)?),
            )),
            _ => Err("expected (not P) or (and P Q)".to_string()),
        },
    }
}

fn parse_collection_pred(s: &Sexp) -> Result<CollectionPred, String> {
    match atom_str(s)? {
        "sorted" | "Sorted" => Ok(CollectionPred::Sorted),
        "unique" | "Unique" => Ok(CollectionPred::Unique),
        "canonical" | "canon" | "Canonical" => Ok(CollectionPred::Canonical),
        other => Err(format!(
            "unknown collection predicate '{other}' (expected sorted|unique|canonical)"
        )),
    }
}

pub fn parse_expr(s: &Sexp) -> Result<Expr, String> {
    match s {
        Sexp::List(items) => {
            if items.is_empty() {
                return Err("empty list is not a valid expression".to_string());
            }
            match atom_str(&items[0])? {
                "range" => {
                    if items.len() != 3 {
                        return Err("range expects exactly 2 args: (range a b)".to_string());
                    }
                    let a = atom_i64(&items[1])?;
                    let b = atom_i64(&items[2])?;
                    Ok(Expr::Range(a, b))
                }
                "map" => {
                    if items.len() != 3 {
                        return Err("map expects exactly 2 args: (map f expr)".to_string());
                    }
                    let fname = atom_str(&items[1])?.to_string();
                    let inner = parse_expr(&items[2])?;
                    Ok(Expr::Map(fname, Box::new(inner)))
                }
                "sort" => {
                    if items.len() != 2 {
                        return Err("sort expects exactly 1 arg: (sort expr)".to_string());
                    }
                    Ok(Expr::Sort(Box::new(parse_expr(&items[1])?)))
                }
                "unique" => {
                    if items.len() != 2 {
                        return Err("unique expects exactly 1 arg: (unique expr)".to_string());
                    }
                    Ok(Expr::Unique(Box::new(parse_expr(&items[1])?)))
                }
                "canon" => {
                    if items.len() != 2 {
                        return Err("canon expects exactly 1 arg: (canon expr)".to_string());
                    }
                    Ok(Expr::Canon(Box::new(parse_expr(&items[1])?)))
                }
                other => Err(format!("unknown expression form '{other}'")),
            }
        }
        Sexp::Atom(atom) => Err(format!(
            "bare atom '{atom}' is not an expression; use (range ...) or compound forms"
        )),
    }
}

pub fn parse_query(s: &Sexp) -> Result<Query, String> {
    match s {
        Sexp::List(items) => {
            if items.len() != 3 {
                return Err("query expects 3 items: (any|all|is pred expr)".to_string());
            }

            let kind = atom_str(&items[0])?;
            match kind {
                "any" | "Any" => {
                    let pred = parse_pred(&items[1])?;
                    let expr = parse_expr(&items[2])?;
                    Ok(Query::Any(pred, expr))
                }
                "all" | "All" => {
                    let pred = parse_pred(&items[1])?;
                    let expr = parse_expr(&items[2])?;
                    Ok(Query::All(pred, expr))
                }
                "is" | "Is" => {
                    let pred = parse_collection_pred(&items[1])?;
                    let expr = parse_expr(&items[2])?;
                    Ok(Query::Is(pred, expr))
                }
                other => Err(format!(
                    "unknown query kind '{other}' (expected any|all|is)"
                )),
            }
        }
        _ => Err("query must be an S-expression".to_string()),
    }
}

pub fn parse_op(s: &Sexp) -> Result<Op, String> {
    match s {
        Sexp::Atom(atom) => match atom.as_str() {
            "id" | "Id" => Ok(Op::Id),
            other => Err(format!(
                "unknown operator atom '{other}' (expected id or list form)"
            )),
        },
        Sexp::List(items) => {
            if items.is_empty() {
                return Err("empty list is not a valid operator".to_string());
            }

            match atom_str(&items[0])? {
                "id" => {
                    if items.len() != 1 {
                        return Err("id expects no args: (id)".to_string());
                    }
                    Ok(Op::Id)
                }
                "add" => {
                    if items.len() != 2 {
                        return Err("add expects one integer arg: (add k)".to_string());
                    }
                    Ok(Op::Add(atom_i64(&items[1])?))
                }
                "mul" => {
                    if items.len() != 2 {
                        return Err("mul expects one integer arg: (mul k)".to_string());
                    }
                    Ok(Op::Mul(atom_i64(&items[1])?))
                }
                "pow" => {
                    if items.len() != 2 {
                        return Err("pow expects one unsigned arg: (pow p)".to_string());
                    }
                    Ok(Op::Pow(atom_u32(&items[1])?))
                }
                "comp" => {
                    if items.len() != 3 {
                        return Err("comp expects two operator args: (comp op1 op2)".to_string());
                    }
                    let lhs = parse_op(&items[1])?;
                    let rhs = parse_op(&items[2])?;
                    Ok(Op::Compose(Box::new(lhs), Box::new(rhs)))
                }
                "seq" => {
                    if items.len() < 2 {
                        return Err(
                            "seq expects at least one operator: (seq op1 op2 ...)".to_string()
                        );
                    }
                    let mut parsed = Vec::new();
                    for item in &items[1..] {
                        parsed.push(parse_op(item)?);
                    }
                    let mut iter = parsed.into_iter();
                    let first = iter
                        .next()
                        .ok_or_else(|| "seq expects at least one operator".to_string())?;
                    Ok(iter.fold(first, |acc, item| {
                        Op::Compose(Box::new(acc), Box::new(item))
                    }))
                }
                other => Err(format!("unknown operator form '{other}'")),
            }
        }
    }
}

pub fn parse_expr_str(input: &str) -> Result<Expr, String> {
    let sexp = parse_sexp(input)?;
    debug!(?sexp, "parsed expression sexp");
    parse_expr(&sexp)
}

pub fn parse_query_str(input: &str) -> Result<Query, String> {
    let sexp = parse_sexp(input)?;
    debug!(?sexp, "parsed query sexp");
    parse_query(&sexp)
}

pub fn parse_op_str(input: &str) -> Result<Op, String> {
    let sexp = parse_sexp(input)?;
    debug!(?sexp, "parsed operator sexp");
    parse_op(&sexp)
}
