# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/indices69.txt, SHA-256 4be869e9ac5cca428900b0441fea15e3fdcf8820b57395370c43e62825d63b0c

**Recommendation — bounded forward analysis with optional, checked invariants.** Infer ordinary facts automatically. Let authors supply predicates at arbitrary cutpoints when inference loses precision or exhausts its budget. Use the same independent checker for both. Preserve exact instruction selection, register allocation, traversal order and validation strategy.

**Fix a soundness issue first.** Entry lengths constrain W registers only. `Candidate::edge` accepts a nonzero X test as evidence of a positive count. With length zero and nonzero upper bits, this can justify an out-of-bounds access. Require proven zero extension or a width-correct implication. Add this negative test before extending inference.

**Simplify the proof machinery.** Use one generic immutable-prefix invariant parameterized by view, stride and a predicate over record fields. Derive whole-view publication from prefix coverage. Keep scalar relations, congruences and address provenance separate.

- **Cycle** needs ordinary guarded indexing and join preservation.
- **Chain** needs a sentinel-or-bounded predicate preserved through repeated loads.
- **Swaps** needs scalar validation recoverable through paired loads, even remaining count and disjoint edits. Equal indices remain legal.
- **Solve** needs relational record predicates. Prove the lower endpoint even from the preceding endpoint or initial zero. Independent field bounds cannot establish ordered subranges.

Rechecking the same transfer function establishes worklist consistency, not transfer correctness. Independently replay edge implications against instruction semantics. Report coverage by access, counterexample mutations, compilation time and peak memory. Keep span proofs separate from functional equivalence and progress.

**Rust comparison remains unresolved.** Compare against optimized Rust with equivalent validation, vectorization, row carry and preparation reuse, plus shipping Rust separately. K could win by retaining validated views and vector state across private boundaries. Measure paired preparation, steady-state and integrated costs, including memory and uncertainty. Give Rust the same amortization opportunities. No timing evidence here establishes parity.
