# M1 decision: natural numbers first

## Decision

Preserve Nat and existing positive-range programs. Interpret Nat as mathematical nonnegative integers; i64 is a bounded evaluation representation, not the mathematical carrier. Reject negative range endpoints and arithmetic bodies with negative add/mul constants in the initial Nat fragment. This deliberately conservative syntactic restriction rejects some compositions that could be total on Nat; future domain analysis can relax it. Keep exponent zero defined as constant one, including at zero.

Do not introduce Int during M1: it would require separate order/injectivity rules, mixed-domain typing, and new surface semantics. Record it as a possible later extension, not a commitment.

Arithmetic bodies currently represent Nat -> Nat only. Other signatures remain meaningful and composable as opaque interfaces, but concrete numeric evaluation and parity/order queries must not pretend they return integers. Use checked arithmetic; overflow is an evaluation limitation/error, not a counterexample to a mathematical property. Empty lists are vacuously all-even/all-odd, sorted and unique, independent of a missing body. A range cap must be reported separately from logical falsity; a query whose fallback is resource-limited stays unknown with a diagnostic/provenance path.

## Assumptions

Explicit properties on opaque functions are assumptions; reject obvious inconsistencies (both parities, ill-typed numeric properties, impossible injectivity on known finite codomains where supported). For arithmetic bodies accept only properties justified by the current conservative inference rules; absence of an inferred property is not a proof of its negation. Validate updates transactionally and validate public Env/FuncSpec inputs at reasoning boundaries because callers can construct them directly. General satisfiability and richer proof provenance belong to later milestones; do not claim completeness.

## Execution sequence

1. Characterize old behavior with legacy_audit integration tests, run CI before changing runtime.
2. Replace S1/S3 counterexamples with desired regression tests while implementing Nat and domain checks.
3. Repair S2 annotation validation, including direct API and transactional mutations.
4. Repair S4/S5 empty/range/resource behavior and S7 compound signature parser.
5. Verify full suite and record limitations before M2.

This is an implementation decision within the approved M1 scope, not an assertion of historical user preference. Preserve existing syntax where possible.
