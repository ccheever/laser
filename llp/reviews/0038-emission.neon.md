# LLP 0038, General glyph emission — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the draft general glyph port, RFC 0038.004 and Rust comparisons. See LLP 0038 for revisions.
**Input:** Laser-Emission.2x3evF/panel/emission.txt, SHA-256 dfbaf64175a1069a1ead6cf9c5b43edf699758db0d92026337f579e6ff181066

### Dispositions
- **RFC 0038.004 (`f64_to_f32`):** **Revise.** Semantics and C UB avoidance are sound; revise C codegen and test coverage.
- **LLP 0038 General Glyph Emission:** **Revise.** Retain as an experiment after fixing gaps; **block adoption**.

### Correctness, Ownership, Syntax & Ergonomics
- **Budget-split NaN divergence (counterexample):** For `rows=[row(f32::NAN), row(1.0)]` and `steps>=2`, `emit_glyphs` writes `positions[0]=0`, then fails at `i=1` (`valid=0`), panicking before pushing glyph 0 and leaving `positions` partially mutated. Shipping Rust on 1-step budgets emits glyph 0 and yields `Poll::Pending` before panicking on the next poll.
- **Narrowing test gaps:** `compiler.patch` tests `2^-150` (tie to `0`) and `MIN_POSITIVE-2^-150`, but omits an interior subnormal odd-to-even tie (`3*2^-150`, `0x00000001`→`0x00000002`) and a discarded call `f64_to_f32(x)`. None of the 15 Lean postconditions cover the three new K functions.
- **Ownership & ergonomics:** `SlotOutput::append` forces a two-pass copy (K fills a 64-byte stack scratch array; Rust drains `IntoIter`, checks `len==0` per glyph, clones `source`, and pushes `PlacedGlyph`) and adds `gap_after: f64` to `Phase::EmitGlyphs`. `emit_glyphs` (8 positional args: four `f64`s, two `bool`s) and `snap_edges` (7 args) are swap-prone; `valid: u32` sentinels and dual-meaning `Emission.{gap,advance}` before `finish` replace sum types with C-style traps. Crossing FFI for 2-line `clip_hyphen` and manual `*64.0`/`*0.015625` math hurt ergonomics.

### Benchmarks
- **`section`:** K is **+53–132%** slower than `aligned` (12/12), **+17–63%** slower than non-inlined `call` (12/12), and **+53–222%** slower than `direct` (12/12). Losing to `call` proves the bottleneck is codegen (`raw_trunc`'s branches + `f64_to_js_i32` vs ARM64 `fcvtzs`, plus `f64_to_f32`'s `FLT_MAX` branch), not merely FFI.
- **End-to-end:** K trails `ship` on 10/12 `layout` (+29.6% max), 9/12 `one` (+33.8%), and 4/12 `full`. Against `prior`, `preserve` regresses +6.6% in `layout` and +6.2% in `walk` (which does not emit glyphs, indicating icache/layout perturbation). No primary workload achieves rank-14 `<=0` against both `ship` and `aligned`.
- **Methodology:** Timed `layout`/`one`/`full` workloads mostly hit the cached painter; `corpus` `full` skips painting; `section` omits `PlacedGlyph` construction; all runs used a shared machine.

### Blockers
- **Experiment blockers:** Add `3*2^-150` and discarded-call tests (RFC), fix mid-window partial mutation (emission), add Lean postconditions, and add a timed end-to-end general-painter benchmark (`letter_spacing!=0`).
- **Adoption blockers:** Regressions vs `ship`, `aligned`, `call`, and `prior`; shared-machine measurements; API/FFI overhead.

### How K Could Beat Both Without Losing Guarantees
1. **Native float ops:** Add a verified `f64_to_i32_sat` builtin (`fcvtzs`) and branchless IEEE `f64_to_f32` (`fcvt` via target intrinsic/LLVM IR).
2. **Single-pass batching + hoisted NaN check:** Write `PlacedGlyph` directly into a pre-reserved slice in K, fuse `snap_edges`/`clip_hyphen` into enclosing phases, and check `pen_before_last!=pen_before_last` once at loop exit (since NaN is absorbing).
3. **Cross-language LTO + `restrict`:** Link Clang bitcode with `rustc` LTO to erase FFI cost and enable disjoint-slice vectorization without per-glyph `Vec::push` checks.
