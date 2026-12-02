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
