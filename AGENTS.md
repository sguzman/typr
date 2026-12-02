# Agent development contract

Read docs/VISION.md, docs/SEMANTICS.md, docs/ROADMAP.md and docs/STATE.md before making changes.

- Continue the first unfinished approved milestone; do not invent new campaigns.
- Preserve Rust, signature-first reasoning, optional function bodies, and the distinction between false and unknown.
- Keep the S-expression REPL working while evolving the core. Do not replace the project with a conventional interpreter or a different language.
- Distinguish trusted assumptions, derived facts, evaluation evidence and unknowns. Never claim a theorem from an unchecked annotation.
- Add regression tests for semantic changes, including negative cases and symbolic versus concrete agreement.
- Prefer locked Cargo dependencies and pinned Nix. Avoid unrelated dependencies, rewrites and toolchain churn.
- Run cargo fmt, cargo test --locked, cargo clippy --locked --all-targets, and nix flake check where available. Report which were actually run; CI configuration is not verification.
- Persist checkpoint updates with every meaningful milestone. Record commit, tests, known gaps, and next task. Do not mark a milestone complete on unverified results.
- Do not change the mathematical domain or public syntax without documenting the decision and its consequences.
- Human QA is for actual interaction or unresolved design decisions; batch it when practical.
