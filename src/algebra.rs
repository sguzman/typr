//! Typed paths: the structural core of the signature algebra.
use crate::ast::{Name, Ty};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Signature {
    pub input: Ty,
    pub output: Ty,
}

/// A validated path retains its endpoints even when it contains no steps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypedPath {
    signature: Signature,
    steps: Vec<Name>,
}

impl TypedPath {
    pub fn primitive(name: Name, input: Ty, output: Ty) -> Self {
        Self {
            signature: Signature { input, output },
            steps: vec![name],
        }
    }

    pub fn identity(ty: Ty) -> Self {
        Self {
            signature: Signature {
                input: ty.clone(),
                output: ty,
            },
            steps: Vec::new(),
        }
    }

    pub fn signature(&self) -> &Signature {
        &self.signature
    }

    pub fn steps(&self) -> &[Name] {
        &self.steps
    }

    /// Pipeline order: self is applied first, next second.
    pub fn then(self, next: Self) -> Result<Self, String> {
        if self.signature.output != next.signature.input {
            return Err(format!(
                "composition mismatch: {} != {}",
                self.signature.output, next.signature.input
            ));
        }
        let mut steps = self.steps;
        steps.extend(next.steps);
        Ok(Self {
            signature: Signature {
                input: self.signature.input,
                output: next.signature.output,
            },
            steps,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Definition {
    Identity(Ty),
    Compose(Name, Name),
}

/// Maximum expanded nodes (including identities) and active named path depth.
pub const MAX_PATH_NODES: usize = 1024;
pub const MAX_PATH_DEPTH: usize = 64;

/// Resolve live references with cycle detection and bounded expansion.
pub fn resolve(env: &crate::env::Env, name: &str) -> Result<TypedPath, String> {
    fn visit(
        env: &crate::env::Env,
        name: &str,
        active: &mut std::collections::HashSet<String>,
        remaining: &mut usize,
    ) -> Result<TypedPath, String> {
        if active.len() >= MAX_PATH_DEPTH || *remaining == 0 {
            return Err(format!("path expansion limit exceeded at '{name}'"));
        }
        *remaining -= 1;
        if !active.insert(name.to_string()) {
            return Err(format!("cyclic function definition involving '{name}'"));
        }
        let result = match (env.funcs.get(name), env.definitions.get(name)) {
            (Some(_), Some(_)) => Err(format!("ambiguous function binding '{name}'")),
            (Some(spec), None) => {
                crate::typecheck::validate_spec(spec)?;
                Ok(TypedPath::primitive(
                    name.to_string(),
                    spec.input.clone(),
                    spec.output.clone(),
                ))
            }
            (None, Some(Definition::Identity(ty))) => Ok(TypedPath::identity(ty.clone())),
            (None, Some(Definition::Compose(first, second))) => {
                let lhs = visit(env, first, active, remaining)?;
                let rhs = visit(env, second, active, remaining)?;
                lhs.then(rhs)
            }
            (None, None) => Err(format!("unknown function '{name}'")),
        };
        active.remove(name);
        result
    }
    let mut remaining = MAX_PATH_NODES;
    visit(
        env,
        name,
        &mut std::collections::HashSet::new(),
        &mut remaining,
    )
}
