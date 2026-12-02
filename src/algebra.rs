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
