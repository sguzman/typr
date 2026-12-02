# M5: expressive type calculus

## Ground carriers

Add binary ordered products (Prod A B) and tagged disjoint sums (Sum A B). Product denotes pairs; sum denotes either a left A or right B with the tag retained. Structural equality of type ASTs remains the compatibility relation. Do not identify A x B with B x A, or differently associated products, even though isomorphisms exist. Same rule for sums. Existing Nat, Bool, List and Arrow retain their meanings. All supported carriers remain inhabited and have at least two elements. No unit, empty type, subtyping or recursive type definitions in this milestone.

Finite cardinality: product multiplies, sum adds, arrow exponentiates. Exact finite cardinalities use checked arithmetic; None means unknown exact size (including infinity and overflow). Lower bounds use saturating arithmetic and may reject impossible injectivity only when the target exact finite cardinality is known. Nat and List of an inhabited carrier have infinite cardinality. No general satisfiability claim.

Typing extends declarations, identities, composition and map to these ground carriers. No concrete pair or sum values yet: bodies remain Nat -> Nat, generic collections symbolic, parity and order restricted to Nat, uniqueness and equality support existing conservative symbolic rules. No implicit projections, constructors, distributivity, or product/sum map laws without an explicit representation and tests.

## Parameterization and higher-order interfaces

List is already a parameterized type constructor; Arrow already denotes a ground function-space carrier. Explore explicit reusable signature templates with named type parameters and explicit instantiation to ground types. Keep template parameters separate from ground types; require every parameter bound and reject undeclared variables and wrong arity. Instantiate a fresh primitive signature, not a claimed polymorphic implementation; instances with different names have no implied semantic relationship. This provides useful reusable schemas without introducing System F, unification or implicit polymorphism.

Higher-order signatures can use Arrow in input/output recursively, including product/sum components. Verify typing, identity, composition, cardinality and generic query boundaries. Function-valued data may be described but not evaluated or applied by the present numeric evaluator. A higher-order evaluator, lambda terms and parametricity proofs are deferred. Type display should round-trip through the parser; prefer existing prefix Arrow syntax in display if regression compatibility permits.

## Phases

1. Ground product/sum AST, syntax/display, checked and saturating cardinality extensions, parser and type tests.
2. Explicit parameterized signature templates: specification, ground substitution and transactional named instantiation, tests; defer if it cannot be implemented coherently without altering the ground calculus.
3. Higher-order interface and composite carrier integration; live composition, refinement restrictions, cardinality boundaries, generic symbolic laws, examples.
4. Final differential finite-cardinality checks and end-to-end regressions, documentation and CI closure.

The above scope realizes the original signature-first direction without claiming a fully expressive programming language. Product/sum and explicit template syntax are implementation choices within M5; further categorical interpretation belongs to M7.

Phase 2 syntax: `:template name ($A $B) input output` and `:instantiate fresh name ground-type ...`. Template parameters are distinct `$`-prefixed atoms (ASCII alphanumeric/underscore suffix); constructor positions cannot be substituted. Templates are immutable in a separate namespace and instantiated functions are fresh ordinary declarations. Unused parameters are allowed but must still receive arguments. This is explicit signature substitution, not a polymorphic function implementation.

## Higher-order integration

Function-space carriers are interpreted extensionally as total functions. A primitive may accept or return them without a body. The existing typed path and pointwise map laws apply unchanged; injectivity transfers conditionally on declared premises and finite cardinality validation. For example:

```text
:template lift ($A $B) $A (-> $A $B)
:instantiate lift_nat lift Nat Bool
:fn inspect (-> Nat Bool) Nat
:refine inspect even
:compose h lift_nat inspect
:query (all even (map h (range 0 100001)))
```

The final query is structurally true under the declared refinement; no function-valued data are materialized. Numeric evaluation of a nonempty pipeline with opaque steps remains unknown. A nonnumeric final carrier is rejected by the numeric evaluator, while generic uniqueness and equality remain available symbolically. Same-signature primitive redeclaration resets assumptions; dependent paths observe the change live. Higher-order signatures do not introduce application terms or lambda abstraction.

## Final audit

The finite oracle enumerates Bool values, Cartesian pairs, tagged alternatives and all finite function tables independently of arithmetic cardinality formulas. The differential suite checks 52 type cases (including repeated types), their parser/display round trips, exact sizes and saturated lower bounds, and 2,704 ordered input/output injection decisions. Additional regressions cover overflowing finite function spaces and infinite lists. All carriers have at least two inhabitants, so the exponent-conversion saturation rule is justified; adding unit or empty carriers would require revisiting it. Saturated lower bounds are not exact cardinalities. Acceptance of an injection assumption outside the exact finite comparison is not a proof of existence (for example, infinite function spaces can have distinct cardinalities). Template substitution remains explicit syntactic substitution validated through the ground parser, not a parametricity result. No generic evaluator or formal soundness theorem is claimed.
