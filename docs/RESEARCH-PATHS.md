# Parked research paths: categorical and higher type theory

Recorded 2026-12-10 at the owner's request. **All entries are PARKED.** This is a research idea register, not a development roadmap, accepted mathematical result, or authorization to implement anything. Do not auto-select these entries when continuing the project. M7 remains the existing theory/publication milestone; its status and scope are unchanged. Explicit owner approval is required to activate any parked entry, including work that overlaps M7.

## Motivation and current boundary

Typr is a signature-first research REPL: typed functions can be composed without bodies, semantic assumptions restrict admissible realizations, and symbolic queries can return true, false, or unknown. Current types include Nat, Bool, List, ordered products, tagged sums, and function spaces. Structural type equality, collection comparison relations, and typed composition are implemented; dependent types, universe types, higher identity types, certified soundness, and general function evaluation are not. See [vision](VISION.md), [semantics](SEMANTICS.md), and [type calculus](TYPE-CALCULUS.md).

The motivating question is whether a precisely specified future Typr calculus could be an internal language of an interesting categorical structure, rather than merely using categorical terminology. Earlier discussion with a technical contact highlighted Spivak's polynomial functors, the asymmetry of double categories, 2-cells, and (∞,1)-toposes. These are related research leads, not equivalent structures or an established sequence of implications.

## Register

| ID | Research path | Suggested order if activated | Status |
| --- | --- | --- | --- |
| R01 | Ordinary categorical semantics and soundness | Foundational; overlaps existing M7 | PARKED |
| R02 | Double categories of composition and refinement | Early, after R01 | PARKED |
| R03 | Polynomial functors and compositional interfaces | Early, parallel to R02 | PARKED |
| R04 | Witnessed equivalences and 2-cells | After a precise base semantics | PARKED |
| R05 | Higher morphisms and coherence | Exploratory; after R04 | PARKED |
| R06 | Homotopy type theory and univalence | Long-term, separate calculus | PARKED |
| R07 | Elementary ∞-topos semantics and internal language | Frontier, conditional on R06 | PARKED |

Suggested ordering is advisory, not a schedule or commitment. Each path can be rejected independently.

## R01 — Ordinary categorical semantics and soundness

Question: which part of Typr admits a category of types and typed transformations, and which inference laws hold in a model of admissible realizations?

- Specify objects, morphisms, identities and composition; distinguish syntactic paths, denotations, and extensional equality. Handle live environment changes explicitly (e.g., fix a consistent environment for each judgment).
- Model bodyless signatures and declared predicates as constraints on total functions; distinguish assumptions, checked evidence, and unknown. Analyze empty/inconsistent realization sets rather than using vacuity to certify invalid contexts.
- Prove selected identity, associativity, typing preservation and property-transfer laws; state domain, resource and numeric representation limitations. Separate executable regression evidence from mathematical proof.
- Determine which product, sum, function-space and list operations genuinely satisfy categorical universal properties, not merely which constructors have familiar names.

Future acceptance evidence: a precise semantic model, counterexample inventory, selected proved laws with explicit hypotheses, and a correspondence table for implemented versus idealized constructs. Do not assume Typr already forms a Cartesian closed category.

## R02 — Double categories of composition and refinement

Question: can computation and specification refinement be represented as two differently constrained directions of a double category?

Candidate A: types or refined carriers as objects; horizontal arrows as typed functions; vertical arrows as refinement inclusions; squares as commuting compatibility witnesses. Example: Nat → Even via doubling, Nat → Nat via doubling, left identity and right inclusion Even ↪ Nat. Both routes agree.

Candidate B: specifications as objects with a set of admissible realizations; study implication/inclusion between specifications and compositional maps separately. For a fixed signature A → B, adding a consistent predicate restricts the set of realizations. A concrete body is a selected realization, not automatically a proof that all assumptions hold. Compare this model with A instead of conflating type-level and function-specification refinement.

- Define horizontal/vertical identities and composition, square boundaries and both square compositions. Establish interchange and any necessary coherence, or exhibit a counterexample.
- Investigate tight/loose morphisms and whether a double category, equipment, or simpler indexed/preordered model is appropriate. The asymmetry is a motivation; a double category is not automatically an (∞,1)-category.
- Distinguish actual current output-predicate refinements from hypothetical subtype syntax.

Future acceptance evidence: one explicit construction with laws, worked Typr examples and failures, and a comparison to simpler alternatives. No obligation to add syntax.

## R03 — Polynomial functors and compositional interfaces

Question: can polynomial functors describe Typr's data shapes, interfaces or pipelines compositionally?

- Study set-polynomial functors P(X) = Σ_{i∈I} X^{E_i}, with positions I and directions E_i, and Spivak's Poly framework.
- Map candidate constants, sums, products and finite lists into the framework; distinguish polynomial operations from arbitrary functions and function spaces. Investigate whether interface composition is polynomial substitution or a different operation.
- Study natural transformations and their relationship, if any, to refinement and double-categorical structure.
- Compare with ordinary algebraic data types and categorical semantics before introducing new representations.

Future acceptance evidence: cited literature, explicit examples and equations, counterexamples to overbroad correspondences, and a decision on whether the framework provides useful new inference or compositional operations.

## R04 — Witnessed equivalences and 2-cells

Question: can Typr represent evidence of a relationship between transformations rather than only returning equality classifications?

- Distinguish definitional/syntactic equality, extensional equality, sequence/multiset/set/canonical comparison, type isomorphism, and equivalence. Existing collection relations do not imply univalence or higher identity types.
- Example: Prod Nat Bool and Prod Bool Nat are structurally distinct but have a candidate swap isomorphism. Specify both maps and inverse laws; do not silently identify the types.
- Choose precise sources/targets for 2-cells (e.g., parallel 1-morphisms or structured diagrams), evidence types and composition. Determine which cells are invertible and whether proof-relevant witnesses are beneficial.
- Explore certificates and provenance while preserving unknown versus false and distinguishing declared from verified evidence.

Future acceptance evidence: a small calculus or mathematical model with typed witnesses, composition and identity laws, and examples showing what the new evidence buys. No automatic runtime change.

## R05 — Higher morphisms and coherence

Question: when do distinct witnesses themselves have meaningful relationships?

- Investigate 3-cells between parallel 2-cells and higher coherence only where the lower-level model supports them.
- Compare strict 2-categories, bicategories, (2,1)-categories and (∞,1)-categories. In an (∞,1)-category all k-morphisms for k > 1 are invertible in the appropriate weak sense; 1-morphisms need not be.
- Study associators, unitors and coherence requirements, and distinguish strict equality from equivalence up to higher cells.
- Assess whether a finite truncation or a simpler proof-certificate model meets the research goal.

Future acceptance evidence: a justified model of at least one nontrivial higher relation, coherence conditions, and a reason to pursue or reject further levels. Do not promise an infinite hierarchy in the REPL.

## R06 — Homotopy type theory and univalence

Question: could an explicitly separate extension of Typr have dependent types, proof-relevant identity types and univalent universes?

- Study dependent products/sums, identity types, transport, equivalences, universe levels and univalence (A =_U B) ≃ (A ≃ B). Distinguish equivalence from ordinary judgmental equality.
- Specify a candidate calculus and semantic assumptions before considering implementation; compare intensional, cubical and other relevant type-theoretic approaches. Keep existing Typr behavior intact.
- Evaluate kernel requirements. Lean's native equality lives in proof-irrelevant Prop and cannot directly realize general HoTT proof-relevant identity types or native univalence. External encodings/models in Lean remain possible; a different kernel/calculus is an option, not a present dependency.
- If interoperating with Cofinal or another project is later approved, distinguish shared interfaces from kernel-specific judgments. No claim about Cofinal's actual architecture is made here.

Future acceptance evidence: a literature-backed feasibility analysis, minimal coherent candidate calculus, and explicit compatibility/limitations decision. No kernel replacement authorized.

## R07 — Elementary ∞-topos semantics and the internal language conjecture

Question: can a future explicitly defined HoTT-like calculus for Typr be interpreted as an internal language of a suitable elementary ∞-topos, and what hypotheses would be needed?

An ∞-topos is not just an arbitrary higher category. Elementary and Grothendieck ∞-topos formulations must be distinguished. A December 2026 note supplied by the owner reports two claimed proofs of the Kapulkin–Lumsdaine internal language conjecture, relating localized models of HoTT with univalent universes to elementary ∞-toposes. Treat the following as literature leads, not verified theorems in this repository:

- Yoshihiro Maruyama, [arXiv:2612.00624](https://arxiv.org/abs/2612.00624). The supplied note describes enough univalent universes via classified pullback-stable classes closed under composition and dependent products.
- Maximilian Petrowitsch, [arXiv:2612.10708](https://arxiv.org/abs/2612.10708). The supplied note describes cumulative univalent classifiers, inaccessible cardinals, and an extension of work by Nguyen–Uemura.

The note reports both as v1/unrefereed and not formalized. Bibliographic details, proof correctness, assumptions, and current publication status have not been independently audited for this register.

- Read exact definitions of models, morphisms, weak equivalences, localization, universe structures, elementary ∞-toposes and theorem hypotheses.
- Determine whether the two elementary ∞-topos definitions specify equivalent classes, or distinct variants; do not infer independence or confirmation merely from two reported proofs.
- Compare the resulting correspondence with Typr's actual syntax and any hypothetical R06 calculus; identify missing constructs and prove only correspondences supported by explicit hypotheses.
- Separate categorical semantics of a language from claims that the language presents all models or provides the internal language of a class of toposes.

Future acceptance evidence: source-level literature audit, definition comparison, applicability matrix, and either a precisely scoped semantic result or a documented non-applicability finding. This is speculative frontier research, not an implementation task.

## Literature entry points (for future audit)

- David I. Spivak, *Category Theory for the Sciences*; polynomial functors and Poly research (select exact relevant papers during R03).
- Emily Riehl, *Category Theory in Context*.
- Univalent Foundations Program, [*Homotopy Type Theory: Univalent Foundations of Mathematics*](https://homotopytypetheory.org/book/).
- Jacob Lurie, *Higher Topos Theory* (Grothendieck ∞-topos context; not a substitute for elementary ∞-topos definitions).
- The two preprint leads recorded in R07.

## Activation and stopping rules

All seven entries remain parked indefinitely unless explicitly activated by the owner. A future activation should specify the research question, bounded deliverables, prerequisites, source audit and acceptance evidence. Negative results and decisions not to implement are valid outcomes. Do not turn this register into an automatic queue, add it to the active milestone sequence, change the language, start CI experiments or introduce dependencies merely because it exists.
