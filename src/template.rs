//! Explicit signature schemas. Variables never enter the ground type calculus.
use std::collections::{BTreeMap, BTreeSet};

use crate::ast::{Sexp, Ty};
use crate::env::FuncSpec;
use crate::parser::parse_ty_from_sexp;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Template {
    parameters: Vec<String>,
    input: Sexp,
    output: Sexp,
}

fn substitute(s: &Sexp, bindings: &BTreeMap<String, Sexp>) -> Sexp {
    match s {
        Sexp::Atom(name) => bindings.get(name).cloned().unwrap_or_else(|| s.clone()),
        Sexp::List(items) => Sexp::List(
            items
                .iter()
                .enumerate()
                .map(|(i, item)| {
                    if i == 0 {
                        item.clone()
                    } else {
                        substitute(item, bindings)
                    }
                })
                .collect(),
        ),
    }
}

impl Template {
    pub fn new(parameters: Vec<String>, input: Sexp, output: Sexp) -> Result<Self, String> {
        let mut seen = BTreeSet::new();
        for name in &parameters {
            let Some(variable) = name.strip_prefix('$') else {
                return Err("template parameters must start with '$'".to_string());
            };
            if variable.is_empty()
                || !variable
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_')
            {
                return Err(format!("invalid template parameter '{name}'"));
            }
            if !seen.insert(name.clone()) {
                return Err(format!("duplicate template parameter '{name}'"));
            }
        }
        let schema = Self {
            parameters,
            input,
            output,
        };
        // Ground validation catches undeclared variables and invalid constructor forms.
        schema.instantiate(&vec![Ty::Nat; schema.parameters.len()])?;
        Ok(schema)
    }

    pub fn parameters(&self) -> &[String] {
        &self.parameters
    }

    pub fn instantiate(&self, args: &[Ty]) -> Result<FuncSpec, String> {
        if args.len() != self.parameters.len() {
            return Err(format!(
                "expected {} type arguments, got {}",
                self.parameters.len(),
                args.len()
            ));
        }
        let bindings = self
            .parameters
            .iter()
            .cloned()
            .zip(
                args.iter()
                    .map(|ty| crate::parser::parse_sexp(&ty.to_string()))
                    .collect::<Result<Vec<_>, _>>()?,
            )
            .collect();
        let input = parse_ty_from_sexp(&substitute(&self.input, &bindings))?;
        let output = parse_ty_from_sexp(&substitute(&self.output, &bindings))?;
        Ok(FuncSpec::new(input, output))
    }
}

impl std::fmt::Display for Template {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "({}) {} -> {}",
            self.parameters.join(" "),
            self.input,
            self.output
        )
    }
}
