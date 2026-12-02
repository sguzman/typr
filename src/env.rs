use std::collections::{BTreeSet, HashMap};

use tracing::info;

use crate::algebra::{Definition, TypedPath};
use crate::ast::{FuncProp, Name, Op, ParitySet, Pred, Ty};
use crate::template::Template;
use crate::typecheck::validate_spec;

#[derive(Clone, Debug)]
pub struct FuncSpec {
    pub input: Ty,
    pub output: Ty,
    pub props: BTreeSet<FuncProp>,
    pub body: Option<Op>,
}

impl FuncSpec {
    pub fn new(input: Ty, output: Ty) -> Self {
        Self {
            input,
            output,
            props: BTreeSet::new(),
            body: None,
        }
    }
}

#[derive(Default)]
pub struct Env {
    pub funcs: HashMap<Name, FuncSpec>,
    pub trace: bool,
    pub definitions: HashMap<Name, Definition>,
    pub templates: HashMap<Name, Template>,
}

impl Env {
    pub fn register_template(&mut self, name: Name, template: Template) -> Result<(), String> {
        if self.templates.contains_key(&name) {
            return Err(format!("template '{name}' is already defined"));
        }
        self.templates.insert(name, template);
        Ok(())
    }

    pub fn instantiate_template(
        &mut self,
        name: Name,
        template: &str,
        args: &[Ty],
    ) -> Result<(), String> {
        if self.funcs.contains_key(&name) || self.definitions.contains_key(&name) {
            return Err(format!("name '{name}' is already defined"));
        }
        let spec = self
            .templates
            .get(template)
            .ok_or_else(|| format!("unknown template '{template}'"))?
            .instantiate(args)?;
        self.declare(name, spec)
    }

    pub fn resolve(&self, name: &str) -> Result<TypedPath, String> {
        crate::algebra::resolve(self, name)
    }

    pub fn validate_bindings(&self) -> Result<(), String> {
        for name in self.definitions.keys() {
            self.resolve(name)?;
        }
        Ok(())
    }

    pub fn declare(&mut self, name: Name, spec: FuncSpec) -> Result<(), String> {
        validate_spec(&spec)?;
        if self.definitions.contains_key(&name) {
            return Err(format!("'{name}' is a derived definition"));
        }
        if let Some(old) = self.funcs.get(&name) {
            if (old.input != spec.input || old.output != spec.output)
                && self.definitions.values().any(|definition| {
                    matches!(definition, Definition::Compose(a, b) if a == &name || b == &name)
                })
            {
                return Err(format!("cannot change signature of referenced function '{name}'"));
            }
        }
        let old = self.funcs.insert(name.clone(), spec);
        if let Err(err) = self.validate_bindings() {
            if let Some(old) = old {
                self.funcs.insert(name, old);
            } else {
                self.funcs.remove(&name);
            }
            return Err(err);
        }
        Ok(())
    }

    /// Add a universal output refinement to a primitive transactionally.
    pub fn refine(&mut self, name: &str, pred: &Pred) -> Result<(), String> {
        let mut candidate = self
            .funcs
            .get(name)
            .ok_or_else(|| format!("expected primitive function '{name}'"))?
            .clone();
        if candidate.output != Ty::Nat {
            return Err("parity refinements require Nat output".to_string());
        }
        match pred.parity_set() {
            ParitySet::Empty => {
                return Err("empty output refinement on inhabited input".to_string());
            }
            ParitySet::Even => {
                candidate.props.insert(FuncProp::ProducesEven);
            }
            ParitySet::Odd => {
                candidate.props.insert(FuncProp::ProducesOdd);
            }
            ParitySet::Full => {}
        }
        self.declare(name.to_string(), candidate)
    }

    pub fn define(&mut self, name: Name, definition: Definition) -> Result<(), String> {
        if self.funcs.contains_key(&name) || self.definitions.contains_key(&name) {
            return Err(format!("name '{name}' is already defined"));
        }
        self.definitions.insert(name.clone(), definition);
        if let Err(err) = self.validate_bindings() {
            self.definitions.remove(&name);
            return Err(err);
        }
        Ok(())
    }
}

pub fn seed_builtins(env: &mut Env) {
    info!("seeding builtins");

    let nat = Ty::Nat;

    let mut double = FuncSpec::new(nat.clone(), nat.clone());
    double.props.insert(FuncProp::ProducesEven);
    double.props.insert(FuncProp::Monotone);
    double.props.insert(FuncProp::Injective);
    double.body = Some(Op::Mul(2));
    env.funcs.insert("double".to_string(), double);

    let mut add1 = FuncSpec::new(nat.clone(), nat.clone());
    add1.props.insert(FuncProp::Monotone);
    add1.props.insert(FuncProp::Injective);
    add1.body = Some(Op::Add(1));
    env.funcs.insert("add1".to_string(), add1);

    let mut square = FuncSpec::new(nat.clone(), nat.clone());
    square.props.insert(FuncProp::Monotone);
    square.props.insert(FuncProp::Injective);
    square.body = Some(Op::Pow(2));
    env.funcs.insert("square".to_string(), square);

    let mut id = FuncSpec::new(nat.clone(), nat);
    id.props.insert(FuncProp::Monotone);
    id.props.insert(FuncProp::Injective);
    id.body = Some(Op::Id);
    env.funcs.insert("id".to_string(), id);
}
