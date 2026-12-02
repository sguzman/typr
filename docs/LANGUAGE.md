# Prototype language reference

Source-derived, not yet execution-verified. The existing REPL uses S-expressions with line commands. Hash begins a comment.

| Command | Meaning |
| --- | --- |
| :help / :show / :q | Help, environment, quit |
| :trace on\|off | Toggle command tracing |
| :fn name Nat Nat | Declare a function signature without a body |
| :prop name produces_even | Attach an explicit assumed property |
| :body name (mul 2) | Attach an arithmetic operator body |
| :type (map name (range 1 10)) | Infer the expression type |
| :query (all even (map name (range 1 10))) | Query a semantic property |
| :eq semantic (map add1 (range 1 4)) (range 2 5) | Compare collections |
| :normalize (sort (unique (range 1 3))) | Normalize collection syntax |
| :eval (range 1 3) | Evaluate within the prototype's limits |

Types: Nat, Bool, (List T), (-> A B). Compound types are accepted in signatures, for example `:fn f (List Nat) (-> Nat Bool)`.

Expressions: (range a b), (map f expr), (sort expr), (unique expr), (canon expr). Range endpoints are nonnegative and inclusive; reversed nonnegative ranges are empty. Unique preserves first occurrence; canon sorts and deduplicates.

Arithmetic operators: (id), (add k), (mul k), (pow p), (comp op1 op2), (seq op1 op2 ...). Composition is pipeline order, first left then right. This is composition of operator bodies, not yet first-class composition of declared named functions.

Queries: (any even expr), (all odd expr), (is sorted expr), (is unique expr), (is canonical expr). Results are true, false, or unknown; invalid inputs may error.

Function properties: produces_even, produces_odd, monotone, injective. Builtins: double, add1, square, id. Equivalence modes: syntactic, semantic, permutation, set, canonical. See SEMANTICS.md for limitations.

Arithmetic bodies require Nat -> Nat and nonnegative add/multiply constants. Explicit properties must be consistent with supported types and inferred body facts. Parity, sortedness and canonicality queries require (List Nat); uniqueness supports any list through structural facts. Numeric evaluation returns unknown for opaque bodies and reports a separate range resource limit. Checked arithmetic overflow remains an error. Non-numeric concrete values are not implemented.

Named algebra commands: `:compose h f g` defines g after f; `:identity i (List Nat)` defines a typed identity; `:signature h` resolves endpoints. Derived names work in map expressions. Their properties and available arithmetic bodies are resolved live, not copied at declaration. Generic values remain symbolic. See SIGNATURE-ALGEBRA.md.

Element predicates accept recursive `(not P)` and `(and P Q)` over Nat, including in `all` and `any`. The parity-only fragment normalizes exactly to empty, even, odd or full subsets; tautologies and contradictions retain correct quantifier vacuity even for opaque functions. Nonnumeric parity queries remain type errors.

`:refine f (and even (not odd))` constrains every output of a primitive with Nat output. It normalizes to the existing parity properties, rejects empty or conflicting constraints and incompatible bodies transactionally, and leaves tautological constraints as no-ops. Derived names cannot be annotated directly; live compositions observe refinements of their primitives.

`:explain <query>` reports the answer and logical, structural or concrete reasoning category, or a reason for unknown. Its dependency inventory lists referenced primitives, explicit properties and body availability; it is conservative, not a minimal proof trace. Errors remain distinct from unknown.

Non-syntactic equality modes now first compare validated sequence-preserving normal forms, expanding live composition paths and removing typed identities. Known-empty collections of the same type are equal; empty versus known nonempty is unequal. These deductions do not require bodies or materialization. Distinct primitive names do not by themselves establish inequality.

Permutation equality ignores sorting, including beneath pointwise maps. Set and canonical equality ignore sort, unique and canon in support-preserving contexts, including beneath maps. For permutation comparison, unique and canon have the same multiplicities when their inputs have equal supports. These are comparison keys, not ordered-sequence rewrites. No general interchange of map and unique is assumed.

Ground type constructors `(Prod A B)` and `(Sum A B)` denote ordered pairs and tagged alternatives. They compose structurally with List and Arrow in signatures. Arrow display now uses parseable prefix `(-> A B)` syntax. Exact finite cardinality uses checked multiplication/addition/exponentiation; impossible injections into known finite carriers are rejected. Generic values remain symbolic; no pair/sum arithmetic bodies are introduced.

`:template wrap ($A $B) $A (Prod $A $B)` defines a reusable signature schema with explicit `$`-prefixed type parameters. `:instantiate n wrap Nat Bool` creates a fresh primitive `Nat -> (Prod Nat Bool)`. Templates occupy a separate namespace; duplicate templates and existing instance names are rejected. Parameters cannot escape into ground signatures. Instances are independent, without shared implementations or implied polymorphic laws.

Higher-order interfaces may take or return `(-> A B)` values, including nested products/sums. For example `:fn inspect (-> Nat Bool) Nat` permits a Nat output refinement; the input function need not be evaluated. See TYPE-CALCULUS.md for a full symbolic pipeline. Generic uniqueness/equality and typed composition use existing laws; function application and concrete function values are not implemented.

Batch sessions: `typr --script FILE` or `typr --script -` (stdin). Each invocation seeds builtins in a fresh environment, runs one command per line, accepts comments and blanks, stops at quit or EOF, and fails on the first error with source and line number. No history or prompt is used. Command output is stdout; diagnostics and explicit RUST_LOG tracing are stderr. Use `--help` and `--version` for CLI information.

`:explain-eq MODE EXPR EXPR` reports the equality answer and a reasoning category (type mismatch, syntax, sequence normal form, relation key, emptiness, concrete comparison, missing body, unsupported carrier or resource limit). `:normalize` uses the typed sequence normalizer, expanding named paths and eliminating identities; it does not apply weaker equality rewrites. `:show` displays complete template signatures. Named path resolution is bounded to 1,024 visited nodes and 64 active names per resolution; exceeding either is an explicit resource error, not false or unknown.

See [worked research sessions](../examples/README.md) for complete executable examples of signature-first reasoning, opaque composition, collection equality and higher-order signatures.

Interactive pasted blocks are dispatched one physical line per command, in order, on submission. Errors are reported and subsequent lines continue; `:q` or `:quit` stops the session and skips remaining lines. History records individual nonblank commands. This is not multiline syntax within a single expression. Script mode remains fail-fast.
