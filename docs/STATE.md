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

Phases 1 and 2 verified by CI, most recently [run 46906417991](https://github.com/sguzman/typr/actions/runs/46906417991) on 2c71f7d53935cce827356a4a9796ed8ddefc3b7d.

Phase 3 implemented: map typing resolves named paths; evaluation executes available Nat arithmetic bodies in order or stays unknown; typed identities preserve input facts; structural reasoning transfers parity, order and injectivity across each primitive, including parity-preserving/flipping arithmetic after opaque assumptions. Added path_props and derived :show output, tests for concrete/opaque/heterogeneous pipelines and live updates. CI pending. Generic concrete values remain unsupported.

Next: inspect CI and fix any issues; add end-to-end associativity/identity, dependency mutation and resource-limit regression coverage, audit derived-property soundness, then close M2 after CI. No M3 work yet.

Human action: none.
