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

Added legacy characterization tests for S1–S5/S7 and recorded a conservative Nat-first design in [NUMERIC-DOMAIN.md](NUMERIC-DOMAIN.md). Tests intentionally characterize existing bugs, not correct behavior. Runtime unchanged. CI has not yet verified these new tests.

Next: inspect CI, fix test formatting/characterization if necessary, then replace S1/S3 assertions with desired regressions and implement domain checks. Keep M2 out of scope until M1 acceptance is verified.

Human action: none. Medium iteration approved.
