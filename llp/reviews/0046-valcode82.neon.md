# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/valcode82.txt, SHA-256 311bd314042e2e112b4f2c2853d056e9b57d048e4aa26bc848a365e18bff7428

**Blockers**
1. **Direct-entry linkage gap (`laser-emit-c/src/emit.rs:648–656`):** `static ` for validated helpers sits in an `else if` *after* `__attribute__((always_inline)) `. Any validated helper taking that branch gets external C linkage, enabling direct C entry. **Fix:** emit `static` unconditionally for non-exported functions when `validated_calls` is true, independent of `always_inline`.
2. **Wildcard in CFG checker (`laser-ir/src/validated.rs:349–418`):** `Context::block` ends with `_ => {}`, silently skipping `Tailcall { callee_id: None, .. }` and any unhandled call/block-bearing `IrStmt`. **Fix:** match `IrStmt` exhaustively and reject unresolved tailcalls.
3. **`unsafe asm` validators (`laser-ir/src/validated.rs:99–107`):** `resolve` checks `v.facets.raw` and `leaf(&v.body)`, yet `step` shows `unsafe asm` does not require `facets raw`. A validator with `unsafe asm` could pass `leaf()` via its K fallback body. **Fix:** explicitly forbid inline assembly on validators.

**Non-Blockers & Harness Errors**
- **Synthetic `repeat` arm (`caller_bench.rs:156–166`):** `validated_source(true)` pastes `if not valid(...)` twice back-to-back in `checked` and omits `validated` on `solve`, rather than testing two independent validating consumers. **Fix:** place the second scan in `solve`.
- **Region-entry aliasing (`region_trial.rs:58–63`):** `emit_region_caller` blocks obligated `outer` callers, but should also require `@export_abi` (or emit disjointness checks) so foreign aliasing cannot mutate validated slices mid-call.

**Challenging the Rust Comparison**
- **Shipping Rust (`live_shared_original`, 0.77×):** The ~23% gain conflates flat-CSR layout, pass-capping, and NEON `step` with `validated`.
- **Previous K (`live_shared_previous`, 1.018–1.021×):** `shared` *regresses* ~2% versus the unsplit baseline, beating only the artificial double-scan `repeat` (0.968×) and portable C (0.98×).
- **Optimized Rust:** `shared` loses to every optimized Rust control—`priced` (+1.1–2.2%), `matched` (+1.9–3.1%), `scheduled` (+2.6–3.2%), `k_facts` (+8.2–9.5%), `specialized` (+9.6–10.1%)—and trails K’s `constructed` arm (+6.5–7.0%). Transferring only a boolean verdict leaves K paying for both the upfront scan and every inner-loop bounds/fuel check.

**How K Can Beat Rust With the Same Guarantees**
1. **Constructed ownership:** validate once via an opaque cross-export owner, reclaiming the ~7% per-call scan.
2. **Verified postconditions:** attach provable index/alignment facts to `valid` so the backend soundly elides inner-loop `graph`/`edges`/`incoming` bounds and `tail()` checks.
3. **Fuse and widen:** fold the initial zero/`uses` scan into pass 1, vectorize branchy successor/exception merges beyond `step`, and amortize FFI/disjointness checks across calls.
