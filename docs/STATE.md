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

Legacy characterization: all seven tests passed on commit 258b65506068ef7bbc5d810a518870b2cd53a3f7, [CI run 46802842431](https://github.com/sguzman/typr/actions/runs/46802842431). Cargo and Nix build/check passed; rustfmt failed on one line in legacy_audit.rs, so Clippy was skipped.

This change fixes the reported formatting discrepancy and implements the initial S1/S3 domain restrictions: nonnegative Nat endpoints and arithmetic constants, Nat -> Nat bodies, checks at typechecking and REPL mutation boundaries, numeric-only concrete evaluation and queries. Opaque nonnumeric signatures still typecheck. Three characterization tests converted to desired regressions. Other legacy cases intentionally remain unchanged. This change is unverified until CI.

Next: inspect CI, then S2 assumption validation; follow with S4/S5 and S7. Review numeric queries through nested opaque expressions and the scope of collection predicates before M1 closure. Full provenance is deferred to M3. No M2 work yet.

Human action: none.
