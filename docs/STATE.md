# Project checkpoint

Bootstrap date: 2026-12-01 (local time).
Original baseline: 42a37743eac7d72ca6a6da4885ca635863082edb.
Verified bootstrap implementation: 9b86f00a52464887c35b7a7faa91e5b97b234a5c.
Current campaign: M4, collection reasoning (in progress).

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

## M4 checkpoint

Phases 1–3 verified by [CI run 46922135344](https://github.com/sguzman/typr/actions/runs/46922135344) on 6c5a2fb6ae24d94c2d94d843efcdc0b368f11506. Baseline includes 32,000 equality comparisons and 108 constructor cases.

Phase 4 adds 19,440 equality comparisons, 756 collection-query comparisons and 108 typed normalization/idempotence cases across nested maps, identities, compositions, deduplication and sorting. Explicit boundary regressions distinguish mathematical equality from resource-limited/overflowing execution. Informal compositional rewrite audit recorded. No runtime changes; equality unknown reasons remain less detailed than query explanations; no dedicated path expansion budget. Final CI pending.

Next: inspect CI, repair failures if necessary, record M4 verified closure only after passing. Then M5 expressive type calculus. Human action: none.

Phase 4 CI run 46922580885 passed Cargo tests/build and Nix check/build, but rustfmt failed on one tuple in the differential test; exact correction applied. Clippy was skipped and full verification is pending on the repair commit.
