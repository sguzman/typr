# Typr

A signature-first type theory calculator and research REPL, written in Rust.

Typr lets you describe functions by their types and semantic properties before supplying implementations, compose them into typed expressions, and ask what can be established about the result without necessarily evaluating it.

This is an experimental mathematical language, not a production compiler or a proof assistant. The current implementation is a prototype; its semantic answers are not yet certified.

## Quick start

```sh
nix develop
cargo run --locked
```

Alternatively, use a Rust toolchain supporting edition 2024 and the locked dependencies.

```text
:fn f Nat Nat
:type (map f (range 1 10))
:query (any odd (map f (range 1 10)))
:prop f produces_even
:query (any odd (map f (range 1 10)))
:body f (mul 2)
:eval (map f (range 1 3))
```

Expected results, respectively: declaration, List Nat, unknown, annotation, false, body attachment, [2, 4, 6]. These are source-derived expectations; the baseline regression suite passes, but this exact interactive transcript has not been replayed. The important distinction is between knowing a type, knowing a property, and knowing concrete values.

## Development

```sh
nix flake check
nix build
nix run
cargo test --locked
cargo fmt --all -- --check
cargo clippy --locked --all-targets
```

The Nix flake uses the same locked nixpkgs release snapshot as nix-pilot at bootstrap. Cargo.lock remains authoritative for Rust dependencies.

## Project documents

- [Vision](docs/VISION.md): recovered intent and proposed boundaries.
- [Language reference](docs/LANGUAGE.md): existing prototype syntax.
- [Semantic model](docs/SEMANTICS.md): current rules, intended guarantees, and gaps.
- [Roadmap](docs/ROADMAP.md): ordered campaigns and acceptance criteria.
- [Project state](docs/STATE.md): resumable execution checkpoint.
- [Agent instructions](AGENTS.md): development and verification contract.

The original source is preserved in Git history at commit 42a37743eac7d72ca6a6da4885ca635863082edb. This bootstrap does not replace the original language.
