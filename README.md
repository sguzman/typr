# typr

`typr` is an experimental Rust REPL for a signature-first type theory calculator.

## Intent

Explore a programmable environment where functions, operators, refinements, and queries can be reasoned about structurally before they are fully implemented as ordinary programs.

## Ambition

The current README and module structure point toward a research playground for typed expression reasoning rather than a conventional language interpreter with broad production goals.

## Current Status

The AST, parser, env, typecheck, query, fact, and REPL modules are already present. This looks like a substantive experiment, not just a parser stub.

## Core Capabilities Or Focus Areas

- Interactive REPL for the experimental language.
- AST, parser, and environment modeling.
- Typechecking and query/reasoning support.
- Fact and inference-related modules.
- Architecture focused on signature-first composition.

## Project Layout

- `src/`: Rust source for the main crate or application entrypoint.
- `Cargo.toml`: crate or workspace manifest and the first place to check for package structure.

## Setup And Requirements

- Rust toolchain.
- Comfort with an experimental language model rather than a stabilized DSL.

## Build / Run / Test Commands

```bash
cargo build
cargo test
cargo run
```

## Notes, Limitations, Or Known Gaps

- This repo is exploratory by design; language semantics may still shift as the research direction evolves.
- The REPL is the primary product surface right now.

## Next Steps Or Roadmap Hints

- Document the evolving semantic model as examples become more representative.
- Add focused regression tests around parser/typechecker/query interactions.
