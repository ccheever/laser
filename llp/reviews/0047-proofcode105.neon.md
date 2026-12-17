# LLP 0047.010.003, Register placements — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/proofcode105.txt, SHA-256 f77a5849d62467cb6eb37bf278306690c187e2eedb5938c590a06f7c109f0855

**Code Review & Scope Judgment**
No admitted source counterexamples or blocking faults found within the stated trusted boundary. The scope is sound and tight: `scalarOperands` independently checks scalar operand order and width, `convention` ties placement tags to typed ABI lists, `Placement.follows` proves `OnPaths` over the numeric image, and existing `vectorImage`, `EventHistories`, and `Checked` conjuncts remain intact without duplicate expected vectors.

One non-blocking latent mismatch: `proof.rs::scalar` collapses `Op::Branch(..)` to `.jump`, which would misclassify `Test::Bit(r, _)` (present in `flow::effects`) against `RegionPlacement.lean`'s `.test` if `isa::parse` ever emits it. Match `Test` exhaustively instead of using a wildcard.

**Rust Comparisons & Closing the Gap**
The packet's benchmark data shows `placed` K matches `live_old`/`rows_old` (~1.00x) and modestly beats shipping Rust (`live_rust` ~0.985x, `rows_rust` ~0.95x), confirming placement adds zero runtime regression. However, optimized Rust decisively beats K: `live_tuned`/`uncapped` (+4–5%), `live_specialized` (+13%), and `rows_tuned`/`uncapped` (+32–39%). Prefix-decoder timings and compile/proof/memory costs required by the RFC are also absent.

Placement alone cannot close a 4–39% gap because it preserves instruction count and control structure. To beat optimized Rust with identical Lean guarantees:
1. **Sparse/conditional passes:** Replace dense full-pass scans with verified dirty-row/worklist or conditional-store regions, proving soundness against the same event-history model.
2. **Branchless handler masks:** Replace `handler`'s 4-way lane branch and repeated per-edge alignment checks with pre-validated edge indices and branchless 256-bit mask construction.
3. **Guarded specialization:** Emit specialized verified kernels (e.g., handler-free or width-specialized) behind a checked entry dispatch.

No ratification.
