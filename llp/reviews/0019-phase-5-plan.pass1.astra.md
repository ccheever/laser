# Blind Panel Review — Astra Seat (Pass 1)

**Document reviewed:** [LLP 0019](../0019-post-phase-4-empirical-reassessment-and-phase-5-options.research.md) & [LLP 0019.000](../0019.000-phase-5-big-step-soundness-real-consumer-and-edge3.rfc.md)
**Seat:** Astra (`gpt-6-astra`, `model_reasoning_effort="max"`, `codex exec`)
**Date:** 2026-12-11
**Input artifact:** [`0019-phase-5-plan.pass1.panel-input.md`](0019-phase-5-plan.pass1.panel-input.md)

---

Local file reads failed because the sandbox could not start; escalation also failed. This review is therefore based on the supplied documents, **not independently verified code**.

1. **The proposed big-step theorem needs an explicit connection to concrete execution.**  
   Proving safety under deterministic `opaque = ty.minVal` does not establish safety for arbitrary concrete values merely because an assignment lemma accepts arbitrary in-range values. Likewise, allowing `.trap none` requires establishing that every concrete check deletion remains represented by an annotated site. These are fundamental obligations: the theorem could otherwise be correct while failing to justify the compiler’s deletions.

   **Instead:** make opaque evaluation relational or parameterized, and establish that concrete executions are represented by the checked semantics. Include call argument/return transfer, mutable slice contents and lengths, loop steps, and site identity in that contract. Put this work first; let it determine necessary checker changes before pursuing coverage percentages.

2. **Step 5.3 overstates what structural lift-back validation would establish.**  
   An independent validator can detect errors that differential tests miss, so it is not redundant. But matching expressions, guards, and control flow does not by itself establish C semantics or runtime-helper correctness. Integer promotions, pointer operations, helper implementations, and preprocessing remain relevant. Comparing against `CheckIr` also requires establishing which concrete operations that representation preserves. A sidecar cannot supply trusted answers to those questions.

   **Instead:** specify the supported C subset, runtime contracts, and exact validation claim before committing to implementation or a 1–2k LOC estimate. Begin with a narrow arithmetic/guard validator and runtime sanitizer/property tests. Defer general lift-back validation; neither a shared emitter AST nor moving to LLVM IR automatically supplies independence or semantic correctness.

3. **The A3 `musttail`/`preserve_none` gate tests a dispatch architecture the RFC says A3 does not use.**  
   Given the described `static inline` helpers inside a computed-goto dispatch function, an inlined helper has no calling-convention boundary on which `preserve_none` can provide its intended benefit. Requiring a `musttail call preserve_nonecc` would encourage manufacturing a call boundary or changing dispatch architecture to satisfy the gate. Zero stack-frame instructions are also not generally a correctness requirement for the enclosing dispatcher.

   **Instead:** inspect and benchmark the actual generated `dispatch.c` fast paths: whether helpers inline, whether unexpected calls or spills appear, and whether performance changes. Keep Clang capability testing separate. Require tail-call-convention gates only if tail-call-threaded dispatch becomes an independently justified design.

4. **Phase 5 combines several independently risky projects and makes certification coverage a graduation prerequisite.**  
   Semantic proof repair, completing A2 coverage, integration graduation, a new target platform, a new consumer, and C translation validation are substantial separate commitments. Keeping residual checks is compatible with safe adoption; requiring their elimination everywhere can delay useful integration without resolving the more important semantic obligations.

   **Instead:** scope Phase 5 around the corrected Edge-2 theorem and `ibex3` graduation, including reproducible checker packaging and actual integration benchmarks. Preserve justified residual checks. Make consumer/Wasm exploration a separately gated follow-up and defer general Edge-3 validation. This gives the phase a clear deliverable rather than four research milestones.

5. **The whole `exact-svg-filter` port is not yet justified as the smallest useful consumer experiment.**  
   The RFC’s own description includes floating-point values and a substantial filter representation, while the proposed platform path is restricted to freestanding `no_alloc` kernels. The document does not establish the representation, buffer-ownership, or host ABI mapping that makes those compatible. Integer/bounds certification also does not establish floating-point or wire-format equivalence. An isolated port demonstrates feasibility; actual consumer integration is a separate outcome.

   **Instead:** prioritize landing the existing `ibex3` integration. Then prefer a tightly bounded `exact-svg-filter` wire-format operation over the entire crate: define caller-owned buffers, preserve float payload bits where appropriate, and identify an actual native/web call site. That offers a sharper experiment than `exact-num` or `snapback6-wire` with their additional safe-boundary constraints. C11→Wasm is a reasonable route once that concrete interface requires it; a custom backend is unnecessary.

**Verdict: Needs revision. Confidence: 72/100.**
