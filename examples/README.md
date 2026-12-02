# Worked research sessions

Run from the repository root with `nix run . -- --script examples/signature-first.typr`, or replace the filename with any example below. Without Nix use `cargo run --locked -- --script examples/signature-first.typr`.

| Session | Expected key observations |
| --- | --- |
| [Signature first](signature-first.typr) | List Nat; unknown parity before annotation; false for existence of odd values after annotation; concrete [2, 4, 6] after attaching a body. |
| [Opaque pipeline](opaque-pipeline.typr) | Nat -> Nat; universal even output follows conditionally from the declared refinement; concrete evaluation remains unknown. |
| [Collection relations](collection-relations.typr) | Sequence and multiset equality false; support equality true by a relation key; sort/unique normalize to canon. |
| [Higher-order interface](higher-order.typr) | Nat -> (-> Nat Bool); final parity property structurally established without constructing function values; evaluation unknown. |

Each script starts in a fresh seeded environment. All claims from opaque functions are conditional on the declarations. The subprocess integration suite checks key outputs from these exact files rather than duplicating their contents. These examples demonstrate the supported language, not a certified theorem prover.
