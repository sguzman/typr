# Project checkpoint

Bootstrap date: 2026-12-01 (local time).
Original baseline: 42a37743eac7d72ca6a6da4885ca635863082edb.
Current campaign: B0, revival bootstrap.

## Completed in this change

- Recovered original signature-first vision from prior discussion and existing implementation.
- Inspected all nine source modules, manifest and available default-branch history.
- Added vision, language reference, semantics audit, ordered roadmap, agent instructions, pinned Nix development/build configuration and CI definition.
- Preserved the Rust implementation and existing Cargo.lock. Reused the nix-pilot release-26.11 lock snapshot as a deliberate environment default.

## Verification state

- Source inspection completed; existing code has unit tests, but no tests have been executed in the bootstrap environment (no Cargo, rustc or Nix installed).
- Nix and CI configurations are newly authored and unverified. The copied lock must be validated by nix flake check.
- Do not mark B0 verified until CI or equivalent actual build/test evidence is recorded.

## Next action

Inspect CI for this commit. Fix infrastructure failures within B0, then record observed results and declare B0 complete if passing. If CI is unavailable, report the limitation and provide exact local verification commands. Only then move to M1. Medium is suitable for scoped implementation once the baseline is established; unresolved mathematical architecture decisions may merit High.

No changes to language behavior in this bootstrap.
