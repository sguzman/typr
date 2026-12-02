# Project checkpoint

Bootstrap date: 2026-12-01 (local time).
Original baseline: 42a37743eac7d72ca6a6da4885ca635863082edb.
Verified bootstrap implementation: 9b86f00a52464887c35b7a7faa91e5b97b234a5c.
Current campaign: M2, signature algebra (in progress).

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

## M2 checkpoint

Phases 1 and 2 passed CI run 46906417991. Phase 3 implementation 896f4e7bda322035a4d463c02107638579fd1d4f is undergoing CI [run 46906944984](https://github.com/sguzman/typr/actions/runs/46906944984) at this checkpoint.

Phase 4 adds end-to-end regression coverage for associative paths, left/right identity with opaque and concrete functions, resource limits and overflow, and invalid direct mutations at map boundaries. Updated signature-algebra documentation. No runtime changes in this phase. All M2 implementation phases are present; final CI and closure audit remain outstanding.

Next: inspect CI for both phase 3 and phase 4, fix failures, audit derived properties, record verified closure only when acceptance is satisfied. No M3 work yet.

Human action: none.

CI follow-up: phase 3 run 46906944984 passed Cargo tests/build and Nix check/build; rustfmt failed on three locations, now corrected exactly from logs. Phase 4 run 46907225554 was still running at inspection. Check latest CI before closure; no semantic changes in this formatting repair.
