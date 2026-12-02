# Semantic model and audit

## Intended contract

A typing context maps names to input/output signatures, optional bodies and assumptions. A well-typed expression need not be evaluable. For a valid consistent context, a proven true/false query should hold for all admissible realizations; unknown means neither direction has been established by available rules. Errors (ill-typed expressions, invalid contexts, resource failures) must remain distinguishable. The prototype does not yet satisfy this contract.

Core typing: range : List Nat (current label); if xs : List A and f : A -> B then map f xs : List B. Sort currently requires List Nat. Unique and canon currently retain list types. The numeric representation is signed i64, and a decision on Nat versus Int semantics is necessary before claiming soundness.

Current implementation: facts_of_expr propagates nonemptiness, parity, sortedness and uniqueness, then answer_query tries concrete evaluation if structural reasoning cannot decide. Explicit and inferred properties are currently unioned; explicit annotations are assumptions, not verified proofs. Evaluation is limited to 100,000 range elements and checked i64 arithmetic.

Equality modes: syntactic AST equality; semantic ordered list equality; permutation multiset equality; set equality ignoring multiplicity and order; canonical mode attempts normalization then compares canonicalized values. These are different relations, not interchangeable notions of equality.

## Source audit (not yet regression-tested)

| ID | Observed issue or risk | Proposed resolution |
| --- | --- | --- |
| S1 | Negative range values and arithmetic results can inhabit Nat; even powers are not monotone/injective over signed integers. | Define numeric domains, validate literals/bodies, scope inference laws. |
| S2 | Contradictory parity annotations are merely warned about; inferred and declared properties may disagree. | Validate consistency; track assumptions and provenance. |
| S3 | Parity queries and numeric evaluation can operate on expressions with nonnumeric declared outputs; body attachment lacks signature validation. | Make query/body domains explicit and check all entrypoints. |
| S4 | For known-empty input, evaluation of map with missing body returns unknown rather than empty; range ending at i64::MAX can overflow stepping after final element. | Fix evaluation boundary behavior and test vacuity. |
| S5 | Oversized materialization returns an error even when a well-typed query could reasonably be unknown. | Separate symbolic answer, unknown and resource-limited evaluation. |
| S6 | Canonical rewrite/equivalence rules have not been verified against all supported expression types. | Specify rewrite laws and test soundness/idempotence. |
| S7 | :fn whitespace splitting prevents compound signature syntax. | Parse structured signatures and reject invalid types consistently. |
| S8 | Signature composition of named functions remains absent despite original intent. | Introduce typed composition without needing bodies. |

Architecture: ast defines syntax, parser builds AST, env stores function specifications, typecheck checks expressions, facts infers properties and evaluates, query implements queries/equality/normalization, repl is the command surface. Separate layers before extending expressive power.

## M1 implementation update (verified by regression suite)

The numeric domain decision is recorded in [NUMERIC-DOMAIN.md](NUMERIC-DOMAIN.md). S1–S5 and S7 now have implementation changes and regression tests. Nat is nonnegative, arithmetic bodies are restricted to Nat -> Nat, contradictory/unsupported properties are rejected, and failed REPL spec mutations preserve prior definitions. Empty collection facts are vacuous; range length is computed in i128; evaluation cap is distinct from unknown and checked arithmetic overflow. Compound signatures use structured parsing. Opaque intermediate carriers do not force concrete evaluation when an outer numeric map lacks a body. Uniqueness queries on nonnumeric lists use structural facts only; unsupported numeric operations remain errors. Non-numeric equality falls back to unknown rather than a numeric evaluator. General satisfiability, proof provenance and full rewrite soundness remain outstanding (M3/M4). Earlier audit table preserves the historical defects, not current behavior.

### Final M1 audit additions

Finite cardinalities of Bool and representable function spaces are computed conservatively; input lower bounds saturate, permitting rejection of impossible injectivity without claiming a complete satisfiability solver. Numeric facts on generic collections are unknown, including on empty lists. Existential parity uses the negation of universal complementary parity, avoiding unnecessary materialization of large ranges. Opaque bodies short-circuit evaluation after type validation (unknown takes precedence over an unused materialization budget); concrete maps propagate resource limits. The REPL validates expressions before normalization; the raw AST normalizer and raw operator inference helpers remain syntactic utilities, not certified reasoning entrypoints. Full rewrite verification remains M4.

M1 closure evidence: [CI run 46901817294](https://github.com/sguzman/typr/actions/runs/46901817294), implementation commit e79b258236b6f3ca2c5bc1fe97e34b16b8bde939. Passing tests do not establish a formal soundness theorem.

## M2/M3 implementation update

S8 addressed by typed live composition and identities (CI 46907434428). M3 adds exact parity predicates, transactional output refinements and conservative explanation provenance (CI 46918379040). S6 remains M4; see COLLECTION-REASONING.md. Neither passing suites nor explanation inventories constitute formal proofs.

## M4 implementation update

S6 addressed by typed sequence normalization and relation-specific comparison keys, with independent differential regressions and documented informal law justification. CI 46924189639 passed. Generic support reasoning is symbolic; concrete evaluation remains Nat-only. No complete extensional equality or formal soundness result is claimed.
