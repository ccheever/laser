# LLP 0038, Paint windows — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the paint window port, measurements and Draft 0038.001. LLP 0038 and Draft 0038.001 record the outcomes.
**Input:** Laser-Paint-Windows.zqe3Aq/panel/windows.txt, SHA-256 322d30fcf31c8e96dfaca5a6bb3d0d00e4e5e9a1c4dd50078e8fa28ed5aed766

### Verdicts
- **Optimization:** **Revise** (retain as a local experiment; do not adopt). It resolves the `hidden`/`empty` regression, but regresses visible-heavy projection (`sparse`, `spaces`, `compact`) and `spaces lines`, with no clear `job` win.
- **Draft 0038.001:** **Defer.** Do not implement now; `^ 0xffffffff` already produces bit-identical objects, and CheckIr does not consume the extra precision yet.

### Fundamental Issues
1. **Conflated Rust comparison.** Comparing masked K against scalar `ship` attributes an algorithmic speedup (32-cell bitmasking + grouped work charges) to K. Against matched Rust (`aligned`), K has no clear wins, is clearly slower on `spaces lines` (+7.7%/+5.3%), and trails on `forced lines` (+5.0%/+5.0%). Meanwhile, `k` vs `inline` is near-zero on most workloads, showing `project_events` FFI overhead is not the primary bottleneck.
2. **Visible-heavy regressions.** On `sparse` (+7.7%/+6.1%), `spaces` (+6.4%/+5.6%), and `compact` (+6.1%/+3.9%) projection, packing two 32-bit masks per cell and decoding every bit via `trailing_zeros` costs more than scalar `ship`.
3. **Unaddressed per-cell K calls in `lines`.** `restore_breaks` still invokes `follow_text` and `gap_cell` once per cell, and `spaces` makes 192 `hangs` (`project_cell`) calls. This explains why `spaces`/`forced`/`churn` lines trail `aligned` by ~5–8% even after `project_events` is windowed.
4. **Narrow, out-of-tree proof boundary.** `PaintCheck.lean.in` verifies only three lines of bit-twiddling at a brittle positional index (`functions[26]?`), outside K’s `certify` pipeline (0/10 CheckIr postconditions constrain `project_events`). It does *not* verify Rust bit-packing/prefix-masking (`u32::MAX >> (32 - len)`), multi-window carry propagation, equivalence with `hangs`/`project_cell`, lowering/ABI, or grouped `due_chunk` scheduling.
5. **Premature, over-restricted RFC 0038.001.** Adding a `u32`-only, non-trapping tree whitelist to `witness_expr.rs` for one kernel creates brittle special-case debt while `^ 0xffffffff` suffices. When needed later, desugaring `UnaryOp::BitNot` uniformly for unsigned scalars via existing `ser_cexpr` recursion (preserving trap-site handling) is simpler than a tree whitelist.

### Ways to Make K Faster (Preserving Correctness, Ownership, Scheduling)
- **All-visible fast path in `project_window`:** When `places == 0 && empty == 0`, skip `project_events` and the bit-decode loop; check `hangs` only for cell 0 if `place.is_some()`, then copy the window directly under the same `due_chunk` budget.
- **Window `restore_breaks`:** Apply the same 32/64-cell bitmasking to `follow_text` and `gap_cell`, clamped by `work.uninterrupted()` to preserve exact suspension points.
- **Widen masks to `u64`:** Halves FFI calls and loop overhead on long runs (`min(63).min(work.uninterrupted())`).
- **Packed cell flags:** Store or extract `place`/`empty` bits densely in `Flow` to cut mask-packing overhead on `sparse`/`compact`.

### Must-Fixes vs. Later Trials
- **Must-fixes (before any adoption):** Eliminate `sparse`/`spaces` regressions vs `ship` and close the `spaces`/`forced` lines gap vs `aligned`; verify or exhaustively test multi-window carry + `hangs` equivalence; replace the positional `functions[26]?` lookup with name-based lookup.
- **Later trials:** `u64` windows, windowing `restore_breaks`, and revisiting 0038.001 once a second kernel or in-tree CheckIr postcondition needs bitwise complement precision.
