# M6: interactive research experience

## Audit and scope

The existing binary always starts rustyline, loads/saves history, and seeds builtins. Command handling prints directly to stdout; interactive command errors print to stderr and permit continuation. There is no explicit script mode, argument parser, version flag, or binary-level transcript regression. README examples are historical source-derived expectations. Preserve the signature-first REPL and existing commands; no new mathematical calculus or GUI in this milestone.

## Phase 1: scriptable sessions

Add explicit `typr --script FILE` and `typr --script -` (stdin), plus `--help` and `--version`. No arguments retain interactive mode. Batch execution uses the same command handler, one command per line, one fresh seeded environment, comments/blank lines accepted, :quit stops normally, EOF succeeds. No prompt, history, or interactive banner in batch. Fail fast on first read/command error with source and one-based line number; nonzero exit for failure and invalid CLI usage. Successful query results go to stdout, diagnostics/tracing to stderr. Default batch logging quiet; explicit RUST_LOG still works. No dependency needed for this small interface. Add subprocess tests for stdin/file, stateful commands, errors and exit codes. No implicit execution of untrusted downloaded scripts.

## Phase 2: diagnostics

Improve discoverability and consistency of help, template display, type signatures, and typed normalization. Add equality explanations that distinguish structural proofs, concrete comparisons, unsupported carriers, missing bodies and resource limits while preserving the existing equivalent API. Audit errors versus unknown; address path expansion limits conservatively if required for robust interactive use, without new semantic laws. Tests cover existing commands and new diagnostics.

## Phase 3: worked research sessions

Publish executable examples for original signature-first workflow, opaque composition/refinement, collection relations and higher-order/template signatures. Run them as real binary subprocesses in CI, checking key outputs and exit status. Refresh README, language reference, limitations and Nix instructions against verified examples. Keep examples small and understandable.

## Phase 4: reproducible release candidate and human QA

Use existing Cargo.lock and flake.lock; verify cargo and Nix builds and example replay from the exact candidate commit. Provide a versioned release candidate with reproducible build instructions and documented known limitations; do not claim binary/platform support not tested. Batch local interactive QA into one short checklist (editing/history, help, representative queries, script execution). Record human feedback before closing M6. No publication claims or M7 theory work until M6 acceptance.

Implementation decisions: explicit batch mode rather than implicit non-TTY detection; fail-fast scripts rather than silently ignoring errors; no new CLI dependency. Existing REPL output is the initial transcript format, not a stable machine-readable protocol.

Phase 2 implementation: equality reasons are coarse rule categories, not proof certificates. If both concrete fallback operands are unavailable, a resource-limited operand takes precedence over missing-body diagnostics; checked arithmetic errors still propagate. The named resolver counts all expanded nodes, even identities, and limits active recursion depth. These limits do not bound arbitrary parser nesting or all expression expansion; those remain limitations. The REPL normalizes typed sequence expressions, not relation keys.
