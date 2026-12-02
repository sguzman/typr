# Typr

A signature-first type theory calculator and research REPL, written in Rust.

Describe functions by their types and semantic properties before supplying implementations. Compose typed pipelines, reason about refinements, compare collection expressions under different mathematical relations, and evaluate concrete numeric expressions when enough information is available.

Typr is an experimental research language, not a production compiler or certified proof assistant.

## Quick start

```sh
nix run .
```

Or use a Rust toolchain supporting edition 2024: `cargo run --locked`.

```text
:fn f Nat Nat
:type (map f (range 1 10))
:query (any odd (map f (range 1 10)))
:prop f produces_even
:query (any odd (map f (range 1 10)))
:body f (mul 2)
:eval (map f (range 1 3))
```

The first query is unknown; the second is false under the declared even-output property; the final evaluation gives [2, 4, 6]. The distinction between a type, a property and concrete values is central to Typr.

Replay this exact session:

```sh
nix run . -- --script examples/signature-first.typr
cargo run --locked -- --script examples/signature-first.typr
```

Use `:help` for interactive commands or `--help` for CLI options. Scripts can also be read from stdin with `--script -`; they stop at the first error.

## Capabilities

- Ground types: Nat, Bool, List, ordered products, tagged sums and function spaces.
- Explicit signature templates, named composition and typed identities.
- Universal parity refinements, conservative property inference and query explanations.
- Sequence, syntactic, permutation, set and canonical equality with diagnostic reasons.
- Typed normalization and bounded numeric evaluation.

See [worked research sessions](examples/README.md) for executable examples. Opaque conclusions depend on declared assumptions; unknown is not false. Numeric evaluation is bounded and checked; general function application, implicit polymorphism, complete satisfiability and certified soundness are not implemented.

## Development

```sh
nix develop
cargo test --locked
cargo fmt --all -- --check
cargo clippy --locked --all-targets
nix flake check
nix build
```

Cargo.lock and flake.lock pin dependencies. CI runs Cargo and Nix checks, including binary-level example replay.

## Project documents

- [Vision](docs/VISION.md)
- [Language reference](docs/LANGUAGE.md)
- [Semantic model](docs/SEMANTICS.md)
- [Type calculus](docs/TYPE-CALCULUS.md)
- [Collection reasoning](docs/COLLECTION-REASONING.md)
- [Roadmap](docs/ROADMAP.md)
- [Project state](docs/STATE.md)
- [Agent instructions](AGENTS.md)

The original source is preserved in Git history at commit 42a37743eac7d72ca6a6da4885ca635863082edb.

## Release candidate

[0.2.0-rc.1 release notes and QA checklist](docs/RELEASE-0.2.0-rc.1.md). Candidate status and verification evidence are tracked in [project state](docs/STATE.md).
