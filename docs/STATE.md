# Project checkpoint

Bootstrap date: 2026-12-01 (local time).
Original baseline: 42a37743eac7d72ca6a6da4885ca635863082edb.
Verified bootstrap implementation: 9b86f00a52464887c35b7a7faa91e5b97b234a5c.
Current campaign: M3, refinement logic (in progress).

## B0 — verified and complete

- Original vision, historical source, language reference, semantic audit, roadmap and agent contract documented.
- Rust implementation and Cargo.lock preserved; Nix shell/package and CI added with the nix-pilot release-26.11 snapshot.
- GitHub Actions run [46800692706](https://github.com/sguzman/typr/actions/runs/46800692706) completed successfully for the verified bootstrap commit.
- Both jobs and all required steps succeeded: nix flake check, nix build, cargo fmt --all -- --check, cargo clippy --locked --all-targets, cargo test --locked, cargo build --locked.
- This checkpoint is a documentation-only follow-up. The CI evidence above applies to the exact implementation commit, not a claim that every future commit is green.

## Limitations

Baseline tests pass; this does not prove semantic soundness. The source-derived REPL transcript has not been replayed as an end-to-end session. CI is on Ubuntu; aarch64-linux and the user's local environment were not independently tested. Clippy ran without treating warnings as errors.

## M1 — verified and complete

All six correction groups and final audit regressions passed CI on e79b258236b6f3ca2c5bc1fe97e34b16b8bde939, [run 46901817294](https://github.com/sguzman/typr/actions/runs/46901817294). Nat domain, signature/body validation, transactional assumptions, empty collections, range boundaries, distinct resource limits, compound signatures, conservative carrier cardinality checks, and opaque structural reasoning implemented.

Limitations: bounded concrete evaluator, conservative assumption checking, no complete satisfiability solver or formal soundness proof. Full proof provenance and rewrite verification remain M3/M4. This documentation-only closure records evidence for the implementation commit above.

## M2 — verified and complete

All four phases passed [CI run 46907434428](https://github.com/sguzman/typr/actions/runs/46907434428) on 6b857eef4661b25746cab50af80ebdad71b5ae51. Typed paths, live named compositions, identities, map integration, property transfer and evaluation, mismatch and cycle rejection, and end-to-end identity/associativity regressions are implemented. Earlier CI failures were formatting-only and are superseded.

Closure audit: parity maps preserve or swap universal facts or yield a constant parity; injectivity and monotonicity transfer through justified components; typed identities remove no primitive step. The conclusions are conditional on validated primitive assumptions. Path flattening currently has no dedicated expansion/depth budget; generic concrete values and complete extensional equivalence are unsupported. These limitations are not formal soundness claims.

## M3 checkpoint

Phases 1–3 passed CI on 3a58f63de27d7755cad926a09808f35a35703091, [run 46910627504](https://github.com/sguzman/typr/actions/runs/46910627504). Phase 2 separately passed run 46910237377.

Phase 4 adds end-to-end tests of live refinement, composed identity, explanation changes, failed constraint rollback, body attachment and same-signature reset, plus 432 small-range differential checks of parity quantifiers. Audit documents exact parity denotation versus query uncertainty and conservative provenance. No runtime changes. CI pending for this final regression commit.

Next: inspect CI, correct failures if needed, record M3 verified closure only after passing. Then M4 collection reasoning. Human action: none.

Phase 4 CI run 46917057034 passed Cargo tests/build and Nix check/build; rustfmt alone failed. Applied exact three reported formatting corrections; Clippy and full CI still require verification on the repair commit.
