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

S1/S3 passed CI run 46803773072. S2/S4/S5 and formatting repairs passed [CI run 46896030100](https://github.com/sguzman/typr/actions/runs/46896030100) on 87914844069fd13357b509a4ce1e2369d340fbdf.

This change implements S7 compound signature parsing, audits nested opaque evaluation (avoid forcing unsupported intermediate types), enables generic structural uniqueness, and makes unsupported concrete nonnumeric equality unknown. Adds regression cases and updates language/semantic documentation. All six M1 correction groups implemented; final CI and review pending.

Next: inspect CI and audit remaining M1 acceptance items, especially resource-limit propagation vs opaque short-circuiting, finite Bool codomain injectivity for composite types, and direct API reasoning behavior. Fix issues within M1 scope before marking it verified. General satisfiability, full provenance and rewrite soundness are deferred. No M2 work yet.

Human action: none.
