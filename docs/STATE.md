# Project checkpoint

Bootstrap date: 2026-12-01 (local time).
Original baseline: 42a37743eac7d72ca6a6da4885ca635863082edb.
Verified bootstrap implementation: 9b86f00a52464887c35b7a7faa91e5b97b234a5c.
Current campaign: M6, interactive research experience (in progress).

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

## M3 — verified and complete

All phases passed [CI run 46918379040](https://github.com/sguzman/typr/actions/runs/46918379040) on de19cbf99abffc84950b7933552ac92ba26d99ae. Recursive typed parity predicates, exact complement/intersection, vacuity, transactional output refinements, live composition, structured explanations, and 432 differential quantifier cases passed. Earlier formatting failures are superseded. Provenance is a conservative inventory, not a proof certificate; refinement constraints remain parity-only.

## M4 — verified and complete

All phases passed [CI run 46924189639](https://github.com/sguzman/typr/actions/runs/46924189639) on 9eedfa95e323f5de76a8dfcb706e0bc82da02462. Verified 51,440 equality comparisons, 756 collection-query comparisons, 216 normalization cases, opaque pipeline equivalence, typed identities, constructor laws, contextual multiset/support laws, and resource/overflow boundaries. Previous formatting-only failure superseded. Informal rewrite audit in COLLECTION-REASONING.md; not a formal soundness theorem. Equality diagnostics remain less granular than query provenance; path expansion budget remains outstanding.

## M5 — verified and complete

All phases passed [CI run 46929609758](https://github.com/sguzman/typr/actions/runs/46929609758) on 0c3373ce44058735d06df58454662a4bdbd6c665. Product/sum carriers, explicit signature templates, higher-order interfaces, live symbolic reasoning, parser round trips, 52 enumerated finite carrier cases and 2,704 injection decisions verified. Earlier formatting failures superseded. No generic evaluator, implicit polymorphism, complete infinite-cardinality comparisons or formal soundness proof.

## M6 checkpoint

Design checkpoint passed CI 46933495600. Phase 1 implemented explicit script/file/stdin mode, shared seeded command handler, line-aware fail-fast diagnostics, quiet batch tracing on stderr, help/version flags and subprocess regressions. Interactive mode preserved. CI pending.

Next: inspect CI, repair if needed, then phase 2 diagnostics and equality explanations. Human action: none until batched QA.

Phase 1 CI run 46934609305 passed Cargo tests/build and Nix check/build, including binary-level script regressions. Rustfmt reported one discrepancy in script_cli.rs; exact correction applied. Clippy skipped on failed run and full verification pending on repair commit. No functional changes.
