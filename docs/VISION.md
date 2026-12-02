# Recovered vision

## Historical evidence

The initial implementation campaign on 2026-02-22 explicitly aimed at a small formal type theory in Rust with a playful REPL. The original discussion described functions as intrinsically inducing input/output types, composing signatures into pipelines before bodies existed, and asking ad hoc semantic questions about those pipelines. Illustrative notation included Range A B, f=x*2, F~=Even, Odd~=Not Even and Map F. These are historical ideas, not claims of implemented syntax.

Repository evidence: initial implementation commit b355bd536a8ab2859147b4953ffc2a2d041112c2 (2026-02-22), preserved baseline 42a37743eac7d72ca6a6da4885ca635863082edb (2026-05-03). The AST, optional function bodies, fact propagation, queries and collection equivalences are direct evidence of this direction.

## Product vision

A mathematical calculator for typed transformations: declare types and functions, build pipelines from interfaces, ask structural questions, introduce refinements and laws, compare expressions at meaningful levels of equivalence, and supply implementations only when useful. It should be fun to explore at a REPL and useful to investigate mathematical structures.

The central distinction is that a type describes admissible structure; semantic facts constrain possible realizations; a body is optional evidence or executable realization. A missing body does not make a typed expression meaningless. A missing proof does not establish falsity.

## Proposed design direction (not historical commitments)

1. Make signature composition a first-class operation, with typed identities and explicit order.
2. Extend the closed predicate enum toward composable, typed refinements and logical connectives.
3. Give derived facts and equivalence answers inspectable explanations and provenance.
4. Keep symbolic reasoning independent of materialization, including large ranges.
5. Investigate products, sums, parameterized types and categorical semantics after the foundational calculus is sound.
6. Explore polynomial functors and Spivak's Poly as a research connection, not an assertion that Typr already implements Poly.
7. Preserve an interactive, approachable language and publish worked examples; consider formalization or a paper only after a coherent semantics and evidence exist.

Non-goals for bootstrap: replace Rust, invent a new surface syntax, implement dependent type theory wholesale, or declare current inference sound without verification.
