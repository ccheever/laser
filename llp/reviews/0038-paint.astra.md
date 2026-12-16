# LLP 0038, Paint positions — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the first paint position port, its draft and measurements. LLP 0038 records subsequent changes.
**Input:** Laser-Projection.cHcodH/panel/paint.txt, SHA-256 bc0a3306a872a70436d7eb1e67c037b3693fd6eb340b738880fc5746fbd032a1

**Keep the experiment, revise the draft, and retain shipping Rust.** Proceed to the next section after the local correctness checks and baseline documentation below. Defer optimization and any language sub-RFC.

1. **Required — Close the cross-language correctness gap.** The scalar boundary preserves Rust ownership of offsets, histories and suspended work. The differential and cancellation tests are substantial. However, `restore_gap` admits zero by contract, and neither certification nor the adapter establishes that a selected middle position exists. Four semantic mutants retained all Lean approvals. Strengthen the result bound to `1..6` and check reachable transition invariants, including `HANG_SPACE` requiring a saved place and middle choices requiring `MARKED`. Add explicit branch witnesses for decorated opening edges with nonzero decoration and consecutive opportunities carrying distinct histories. The matrix constructs zero-width edges and restores one opportunity at a time.

2. **Required — Improve authoring locally.** The six symbolic placements make the decision tree understandable. The overlapping `u32` vocabularies, positional bindings and duplicated optional state make changes fragile. Generate domain-specific Rust wrappers and decoding checks from the shared constants, document valid input combinations, and separate persistent projection bits from transient actions visibly. The packet establishes a binding ergonomics problem. It offers insufficient evidence that K needs new syntax.

3. **Required — Preserve the unfavorable comparisons explicitly.** Hidden mapping loses 33.9% and 40.2% against direct Rust across layouts, despite approximately tying external Rust. Sparse mapping loses 25.6% and 30.2% against prior K. Preserved-space scheduled lines lose 12.2% and 14.6% against shipping. External Rust deliberately inherits the crossing cost, so it diagnoses overhead but cannot establish parity. Report both layouts and retain unresolved integrated comparisons. Three paired blocks share each process group, weakening the nominal interval interpretation. Heap equality with prior K is credible for requested bytes. Record the 88-byte scheduled-future increase over shipping and distinguish allocator measurements from total memory.

4. **Later — Remove unnecessary work before batching.** Projection eagerly looks up styles for every blank, whereas original Rust consults the preceding style only after a saved place. Measure lazy fact construction, then test certified inlining or bounded bulk transitions over scalar facts. Preserve exact charging, cancellation boundaries, conditional queries and host-owned offsets. Compare each variant against equally optimized direct Rust and shipping Rust, including integrated costs. Revisit a language proposal only if these experiments isolate a recurring compiler or expressiveness limitation.
