use std::fmt;

pub type Name = String;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Ty {
    Nat,
    Bool,
    List(Box<Ty>),
    Arrow(Box<Ty>, Box<Ty>),
    Prod(Box<Ty>, Box<Ty>),
    Sum(Box<Ty>, Box<Ty>),
}

impl fmt::Display for Ty {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Ty::Nat => write!(f, "Nat"),
            Ty::Bool => write!(f, "Bool"),
            Ty::List(inner) => write!(f, "(List {inner})"),
            Ty::Arrow(input, output) => write!(f, "(-> {input} {output})"),
            Ty::Prod(left, right) => write!(f, "(Prod {left} {right})"),
            Ty::Sum(left, right) => write!(f, "(Sum {left} {right})"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FuncProp {
    ProducesEven,
    ProducesOdd,
    Monotone,
    Injective,
}

impl FuncProp {
    pub fn from_atom(atom: &str) -> Option<Self> {
        match atom {
            "produces_even" => Some(Self::ProducesEven),
            "produces_odd" => Some(Self::ProducesOdd),
            "monotone" => Some(Self::Monotone),
            "injective" => Some(Self::Injective),
            _ => None,
        }
    }
}

impl fmt::Display for FuncProp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FuncProp::ProducesEven => write!(f, "ProducesEven"),
            FuncProp::ProducesOdd => write!(f, "ProducesOdd"),
            FuncProp::Monotone => write!(f, "Monotone"),
            FuncProp::Injective => write!(f, "Injective"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pred {
    Even,
    Odd,
    Not(Box<Pred>),
    And(Box<Pred>, Box<Pred>),
}

/// Exact denotation of the current parity-only predicate fragment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParitySet {
    Empty,
    Even,
    Odd,
    Full,
}

impl Pred {
    pub fn parity_set(&self) -> ParitySet {
        match (self.matches_parity(true), self.matches_parity(false)) {
            (false, false) => ParitySet::Empty,
            (true, false) => ParitySet::Even,
            (false, true) => ParitySet::Odd,
            (true, true) => ParitySet::Full,
        }
    }

    pub fn matches_parity(&self, even: bool) -> bool {
        match self {
            Self::Even => even,
            Self::Odd => !even,
            Self::Not(inner) => !inner.matches_parity(even),
            Self::And(lhs, rhs) => lhs.matches_parity(even) && rhs.matches_parity(even),
        }
    }
}

impl fmt::Display for Pred {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Pred::Even => write!(f, "Even"),
            Pred::Odd => write!(f, "Odd"),
            Pred::Not(inner) => write!(f, "(not {inner})"),
            Pred::And(lhs, rhs) => write!(f, "(and {lhs} {rhs})"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CollectionPred {
    Sorted,
    Unique,
    Canonical,
}

impl fmt::Display for CollectionPred {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CollectionPred::Sorted => write!(f, "Sorted"),
            CollectionPred::Unique => write!(f, "Unique"),
            CollectionPred::Canonical => write!(f, "Canonical"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Op {
    Id,
    Add(i64),
    Mul(i64),
    Pow(u32),
    Compose(Box<Op>, Box<Op>),
}

impl fmt::Display for Op {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Op::Id => write!(f, "(id)"),
            Op::Add(k) => write!(f, "(add {k})"),
            Op::Mul(k) => write!(f, "(mul {k})"),
            Op::Pow(p) => write!(f, "(pow {p})"),
            Op::Compose(lhs, rhs) => write!(f, "(comp {lhs} {rhs})"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Expr {
    Range(i64, i64),
    Map(Name, Box<Expr>),
    Sort(Box<Expr>),
    Unique(Box<Expr>),
    Canon(Box<Expr>),
}

impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Expr::Range(a, b) => write!(f, "(range {a} {b})"),
            Expr::Map(name, expr) => write!(f, "(map {name} {expr})"),
            Expr::Sort(expr) => write!(f, "(sort {expr})"),
            Expr::Unique(expr) => write!(f, "(unique {expr})"),
            Expr::Canon(expr) => write!(f, "(canon {expr})"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Query {
    Any(Pred, Expr),
    All(Pred, Expr),
    Is(CollectionPred, Expr),
}

impl fmt::Display for Query {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Query::Any(pred, expr) => write!(f, "(any {pred} {expr})"),
            Query::All(pred, expr) => write!(f, "(all {pred} {expr})"),
            Query::Is(pred, expr) => write!(f, "(is {pred} {expr})"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EqMode {
    Syntactic,
    Semantic,
    Permutation,
    Set,
    Canonical,
}

impl EqMode {
    pub fn from_atom(atom: &str) -> Option<Self> {
        match atom {
            "syntactic" => Some(Self::Syntactic),
            "semantic" => Some(Self::Semantic),
            "permutation" => Some(Self::Permutation),
            "set" => Some(Self::Set),
            "canonical" => Some(Self::Canonical),
            _ => None,
        }
    }
}

impl fmt::Display for EqMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EqMode::Syntactic => write!(f, "syntactic"),
            EqMode::Semantic => write!(f, "semantic"),
            EqMode::Permutation => write!(f, "permutation"),
            EqMode::Set => write!(f, "set"),
            EqMode::Canonical => write!(f, "canonical"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sexp {
    Atom(String),
    List(Vec<Sexp>),
}

impl fmt::Display for Sexp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Sexp::Atom(atom) => write!(f, "{atom}"),
            Sexp::List(items) => {
                write!(f, "(")?;
                for (index, item) in items.iter().enumerate() {
                    if index > 0 {
                        write!(f, " ")?;
                    }
                    write!(f, "{item}")?;
                }
                write!(f, ")")
            }
        }
    }
}
