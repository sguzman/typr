# M3: typed refinement logic

## Scope and semantics

Extend the existing element predicate language, preserving even/odd syntax. First add (not P) and (and P Q) as recursive predicates over Nat. These denote complement and intersection of subsets of Nat, not Boolean-valued arithmetic operators. Existing quantifiers (all P expr) and (any P expr) retain their usual finite-list interpretation. Empty universal queries are true; empty existential queries are false. Do not treat unknown as false. Predicate typing is checked before reasoning, including all branches. No implicit coercion or new carriers.

Initially implement strong Kleene three-valued connectives: not swaps true and false, leaves unknown; conjunction is false if either operand is false, true if both true, otherwise unknown. For quantified element predicates, do not distribute existential conjunction or universal disjunction as if correlations were known. In the current parity-only fragment every predicate is exactly a subset of {even, odd}; normalize recursively to a two-bit mask, evaluating the predicate on each parity. This recognizes contradictions and tautologies even without bodies. Empty and full masks are resolved via nonemptiness and vacuity; singleton masks reuse existing parity facts. Concrete fallback uses the same mask semantics. This is exact for this restricted fragment, not a general predicate solver.

## Consistency and provenance

Preserve transactional primitive assumptions and live paths. Add a refinement annotation interface only after specifying what it means: a universal output constraint, not an assertion about some output. Reject empty output refinements for the existing inhabited input carriers; reject conflicting refinements, check compatibility with concrete body inference, and retain existing type and cardinality checks. Initially translate parity-only constraints into the existing produces_even/produces_odd properties rather than duplicate state. Tautological refinements add no constraint. Do not silently strengthen assumptions.

Provide structured query explanations distinguishing symbolic conclusions conditional on explicitly asserted primitive properties, concrete evaluation, logical simplification, and unknown (missing body, unsupported concrete carrier, resource cap). Include the rules and premises actually used, or explicitly label a conservative dependency inventory as such; do not claim an exact proof trace if one has not been produced. Explain error versus unknown separately. A proof explanation is not a machine-checked theorem.

## Phases

1. Typed recursive predicates, exact parity-mask normalization, quantifier evaluation, regression tests (including huge ranges and opaque functions).
2. Transactional universal output refinement annotations with consistency and body checks.
3. Structured explanation/provenance and diagnostic differentiation; preserve existing query API.
4. End-to-end tests, docs, CI, closure audit.

Syntax and limited parity fragment are implementation decisions within the approved M3 roadmap. More expressive predicates, arbitrary refinement types, general satisfiability, and collection rewrite verification are not asserted by this design.

## Implementation audit

The current predicate AST contains total classical predicates on Nat; uncertainty occurs at query inference, not in the element predicate denotation. Exact parity-set simplification is therefore stronger than a naive Kleene evaluation of unknown atomic propositions. Query explanations distinguish resolution category and conservative primitive dependency inventory; they do not certify minimal premises or formal proofs. Same-signature redeclaration resets primitive constraints and bodies, and live compositions observe that reset. Phase 4 regression coverage includes this behavior, transaction rollback, and differential checks against concrete parity quantification over small ranges. General collection rewrite verification remains M4.
