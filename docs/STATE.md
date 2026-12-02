# Project checkpoint

Bootstrap date: 2026-12-01 (local time).
Original baseline: 42a37743eac7d72ca6a6da4885ca635863082edb.
Verified bootstrap implementation: 9b86f00a52464887c35b7a7faa91e5b97b234a5c.
Current campaign: M1, mathematical soundness (in progress).

## B0 — verified and complete

- Original vision, historical source, language reference, semantic audit, roadmap and agent contract documented.
- Rust implementation and Cargo.lock preserved; Nix shell/package and CI added with the nix-pilot release-26.11 snapshot.
- GitHub Actions run [46800692706](https://github.com/sguzman/typr/actions/runs/46800692706) completed successfully for the verified bootstrap commit.
- Both jobs and all required steps succeeded: nix flake check, nix build, cargo fmt --all -- --check, cargo clippy --locked --all-targets, cargo test --locked, cargo build --locked.
- This checkpoint is a documentation-only follow-up. The CI evidence above applies to the exact implementation commit, not a claim that every future commit is green.

## Limitations

Baseline tests pass; this does not prove semantic soundness. The source-derived REPL transcript has not been replayed as an end-to-end session. CI is on Ubuntu; aarch64-linux and the user's local environment were not independently tested. Clippy ran without treating warnings as errors.

## M1 checkpoint

S1/S3 passed CI run 46803773072. S2 commit 90b7c6d3862462413727edc99becb2a0e38c326f passed Cargo tests/build and Nix check/build in [run 46805469201](https://github.com/sguzman/typr/actions/runs/46805469201); rustfmt failed on two conditions and Clippy was skipped. This change applies the exact formatting corrections.

S4/S5 implemented: empty numeric maps evaluate without bodies, empty collections have vacuous facts, inclusive ranges handle i64::MAX, range sizing uses i128, resource cap returns a distinct EvalResult::ResourceLimited(reason), queries return unknown with a debug diagnostic when fallback is capped, direct evaluation reports the limitation, arithmetic overflow remains an error. Added boundary tests. New changes unverified until CI.

Next: inspect CI; repair S7 compound signatures, review nested opaque evaluation and collection predicate scope, update semantic docs, then verify M1. General satisfiability and full provenance remain deferred. No M2 work yet.

Human action: none.
