# M2: signature algebra

## Semantics before implementation

A function expression is a named reference, typed identity, or ordered composition. For f:A->B and g:B->C, (comp f g) denotes g after f, of type A->C. Composition is rejected unless the intermediate types are exactly equal. (id T) denotes the actual identity on T, not merely an opaque endomorphism. This distinction matters even for nonnumeric carriers.

Implemented REPL syntax: :compose h f g (name an ordered composition), :identity i (List Nat) (name a typed identity), and :signature h (inspect the signature). Existing map syntax remains unchanged. Longer pipelines can be built by repeated composition.

## Binding

Use live named references, not a snapshot of an incomplete FuncSpec. Attaching a body or adding a justified assumption to a component must become visible to dependent pipelines. Resolve and validate references on use. Reject cycles, missing names and intermediate signature mismatches; failed definition or update must preserve existing valid bindings. Initially reject redefinition of a name referenced by a composition when its signature would change; same-signature changes remain observable. Composed definitions and identities cannot be overwritten by :body or :prop; annotate primitive components instead. Direct API mutations must be validated at resolution boundaries.

## Laws and facts

Flatten composition into an ordered sequence of primitive names; remove typed identities only after type validation. Associativity and identity laws follow from equal validated paths with the same source and target. Do not infer that different primitive names with equal signatures denote equal functions. This is a free typed path algebra with interpreted arithmetic bodies, not a complete extensional equality decision procedure.

Injectivity propagates if every component is injective. Monotonicity propagates only when every component establishes it and endpoints are Nat. Output parity follows a final component's guaranteed parity; identity preserves incoming parity. Concrete Nat arithmetic chains may derive stronger parity through the existing operator inference. Other cross-component transfer rules may be conservative; no unsupported property is assumed. Derived facts must never be presented as independently asserted properties. Full provenance belongs to M3.

## Execution phases

1. Add a typed path representation and resolver, with identity, mismatch, unknown-name, associativity tests.
2. Integrate named definitions, live binding and transactional REPL commands; reject invalid dependency changes.
3. Integrate map typing, structural facts and concrete evaluation, including missing bodies and generic typed identities.
4. Add law and end-to-end regression tests, update language reference, verify CI and close M2.

No new numeric domains, predicate logic or generic concrete evaluator in M2. Syntax is an implementation decision within the approved roadmap and may be refined before closure.

## Verification and limitations

All four phases verified by [CI run 46907434428](https://github.com/sguzman/typr/actions/runs/46907434428). Expanded paths currently have no dedicated depth or size budget. Generic carriers remain symbolic; path equality is structural rather than a complete extensional equivalence decision. Derived properties are conditional on primitive assumptions.
