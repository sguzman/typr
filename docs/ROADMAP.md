# Revival roadmap

Status definitions: pending, in progress, implemented/unverified, verified. A milestone is complete only when its acceptance tests pass and evidence is recorded. Keep scope sequential.

| Milestone | Campaign | Acceptance |
| --- | --- | --- |
| B0 (verified) | Bootstrap | Recovered vision, source audit, language docs, agent contract, locked Nix shell/package, CI, baseline build/test evidence and resumable state. |
| M1 (verified) | Semantic foundation | Decide Nat/Int domains; reproduce S1–S5/S7; validate signatures, numeric query domains and assumptions; make overflow, resource limits, false and unknown distinct; regression tests. |
| M2 (verified) | Signature algebra | Typed identities and named composition, reject mismatches, pipeline associativity and identity tests; compose bodyless functions and propagate justified facts. |
| M3 (verified) | Refinement logic | Typed predicates, negation and conjunction with documented three-valued semantics; consistency checks and explanation/provenance. |
| M4 (verified) | Collection reasoning | Verify equality relations, canonicalization, rewrites and symbolic query soundness with differential tests over small concrete domains. |
| M5 (verified) | Expressive type calculus | Evaluate products/sums, parameterization and higher-order signatures; introduce only constructs with documented semantics and tests. |
| M6 (verified) | Interactive research experience | Scriptable sessions, diagnostics, worked examples, reproducible releases, REPL human QA. |
| M7 | Theory and publication | Survey relevant research including polynomial functors; identify actual correspondence and limitations; formalize selected laws where justified; publish evidence-based writeup. |

B0 and M1 design boundary: the bootstrap records mathematical ambiguities rather than prematurely choosing new semantics. First iteration after B0 should reproduce the listed counterexamples and propose the minimal coherent numeric model before changing behavior.

No runtime rewrite or category-theoretic claims are authorized by this roadmap alone. Later milestones are proposed scope to refine as the original vision becomes more precise.

## Parked research register

[Categorical and higher type theory research paths](RESEARCH-PATHS.md) records R01–R07 as possible future investigations. All are parked, outside the active milestone sequence, and require explicit owner approval before activation. Existing M7 scope and ordering remain unchanged; its existing literature and correspondence audit does not activate the parked campaigns.
