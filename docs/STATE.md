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

Legacy characterization passed all seven tests on 258b65506068ef7bbc5d810a518870b2cd53a3f7; only rustfmt failed. S1/S3 implementation c0168615870742c622ccc0f18a1d064145a41e13 passed [CI run 46803773072](https://github.com/sguzman/typr/actions/runs/46803773072).

This change implements S2: validate function specs at expression typing boundaries, reject conflicting parity and ill-typed properties, require arithmetic bodies to establish explicit properties by conservative inference, reject Nat-to-Bool injectivity, and make REPL updates transactional. New tests cover direct API bypass, failed mutations and compatible assumptions. CI pending. General satisfiability, additional finite-domain checks and proof provenance are not implemented; explicit opaque annotations remain assumptions.

Next: check CI, then repair S4/S5 evaluation boundaries and resource handling, then S7. Review nested opaque expressions and collection predicates before M1 closure. No M2 work yet.

Human action: none.
