# M4: collection reasoning

## Relations

For well-typed expressions with the same collection type, syntactic equality is exact AST identity; semantic equality is ordered sequence equality; permutation equality is equality of multiplicities; set equality ignores order and multiplicity; canonical equality is equality of sorted deduplicated representations, extensionally the same as set equality on Nat. Preserve the existing public modes and cross-type false result; malformed expressions remain errors. Generic set equality denotes equality of finite supports, not an executable sort on arbitrary carriers. Canonical mode may establish support equality without constructing generic canonical representatives.

Sequence equality implies permutation equality implies set equality. Conversely neither implication holds in general. Different syntax does not imply different values. Different function names need not denote distinct functions. Unknown remains unknown when no rule establishes either result. Mathematical equality concerns total functions satisfying the context; bounded evaluation errors and resource limits are not counterexamples.

## Existing rewrite audit

Sort is ascending Nat order; unique retains first occurrences; canon sorts and deduplicates. All three are idempotent. Sort after unique and unique after sort both equal canon, as sequences, on Nat. Canon absorbs sort and unique on either side. These laws do not permit replacing unique alone by canon for ordered-list equality. Raw normalize_expr is an AST utility; validate original input before using rewrites as semantic evidence. Normalized output must preserve type. On generic carriers only unique idempotence is applicable among these constructors.

Map of typed identity equals its input; map g after map f equals map of the composed path, under total-function semantics. Compare flattened validated paths without asserting extensional equality between distinct primitives. For permutation/support equivalence, pointwise maps preserve the respective relation, whether or not injective. Do not push sort through arbitrary maps or unique through noninjective maps. No new rewrite is accepted without an explicit law and regression evidence.

## Phases

1. Characterize existing equality and canonicalization with independent concrete oracles, nested constructor cases, type errors, idempotence and opaque/large-range cases. Record observed failures, not speculative claims.
2. Add typed structural normalization/equivalence: identity and composition paths, reflexivity, known-empty expressions and validated existing constructor laws. Retain concrete fallback and conservative unknowns.
3. Add mode-specific reasoning: sort preserves multiplicities and support; unique preserves support; canon preserves support; test contextual lifting and counterexamples. Audit resource/overflow distinctions and expose clear diagnostics where needed.
4. Differential tests for all modes and supported facts over small concrete domains; end-to-end opaque examples, documentation, CI and closure audit.

No new carrier or general theorem prover in M4. Tests support confidence in a restricted implementation, not a universal formal soundness theorem.

## Phase 4 audit

The sequence normalizer expands validated named paths and applies only sequence-preserving constructor identities. Equality of its outputs implies equality under the same total function interpretation. Relation keys preserve the selected observational relation: sort is erased for multiset and support comparisons; deduplication and canonicalization are erased for support comparisons; for multiset comparisons they produce one occurrence per member of the input support. Pointwise maps respect sequence, multiset and support equality. No converse is inferred from unequal keys. Empty/nonempty mismatch distinguishes all nonsyntactic relations. This is an informal compositional justification, not a formal proof certificate.

Mathematical equivalence is separate from bounded execution: reflexivity can prove equality even when evaluation would overflow or exceed its range budget. If symbolic rules cannot decide, concrete overflow remains an error and resource-limited evaluation yields unknown. The equality API does not yet expose structured unknown reasons as the query explanation API does. Path expansion still lacks a dedicated depth/size budget. Phase 4 regressions cover these boundaries and compare nested maps/constructors against concrete oracles for all five equality modes and seven collection queries.
