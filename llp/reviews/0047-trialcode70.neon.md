# LLP 0047, Compiler alternatives — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/trialcode70.txt, SHA-256 fec9dca855e921ce52ecb5a74823f54d05616c9cf35251730ec10eea6ab8428f

Four prioritized findings (experimental differential controls only; no production claim or ratification):

1. **Degraded Rust baseline confounds `equal`, `tuned`, and `fused` comparisons.**
   `flow::scheduled` (validated, no `skip`/`thin`) beats K `base` by 24% (`rows_schedule` 1.243) and edges out K `joint` end-to-end (`live_schedule` 1.007–1.010). Yet `RJ` (Rust `trial` with `skip`+`thin`) is 11% slower than `prepared` (`live_tuned` 1.110–1.116) and loses to `joint` (`rows_equal` 0.821–0.834, `live_equal` 0.952–0.962). `live_fused_prepared` (0.969–0.978) and `live_fused_compact` (0.956–0.967) compare K `specialized` (fused metadata+`skip`+`thin`) against Rust lacking those optimizations, while `live_fused_equal` (0.987–0.996) uses the same slow `passes` helper.
   *Cause:* `trial` walks `g.rows` twice when `SKIP=true` (`g.valid()` then `.all()`), whereas K `skip` fuses both; `passes` never binds `x`/`y`/`defs`/`uses` to `n` (retaining bounds checks on `i`), indexes `x[(a/4) as usize][j]` per word inside `from_fn`/loops instead of whole-row loads, and breaks silently if `THIN && FIRST` (`start` stays zero).
   *Fix:* Add `skip`/`thin`/fused-metadata directly to `flow::scheduled` (single-pass validation, slice-bound `n`, whole-row loads); label `compact_live` and `original_liveness` strictly as shipping baselines.

2. **Local schedule proof (`Alternatives.lean`, `schedules`) omits interior-entry checks and compiler wiring.**
   `transition()` checks unchanged words outside `[208, 224)` and exit liveness at `{196, 224, 564}`, but never verifies that no branch targets `212..220`, and trusts `laser query region` liveness without proof. `room` proves `8*idx+32 ≤ 8*cap` only for a hand-written 6-op model assuming alignment, register bindings, and loop-wide invariance, while compiler bound discovery still loses byte 588 (`rescheduled open offsets`).
   *Fix:* Assert zero interior jump targets into `[start, end)`, emit window/CFG obligations from the compiler, and feed the discharged postcondition back to restore byte 588.

3. **Measurement and budget-test confounds.**
   `rows()` zeroes `scratch` (`c.fill([0; 4])`) inside the timed loop, diluting ratios for fast kernels (`rows_joint`, `rows_thin`, `rows_line`). `build_driver` compiles `alt_vector.c` without `-flto` while linking Rust/K with `-C lto=fat`, confounding `rows_vector`/`rows_intrinsic`. `costs(w)` computes `expected` from `turns = result or limit` (the dynamic pass count), testing a runtime-parameterized fuel formula on valid inputs rather than a static precomputed pass budget (0047.007).
   *Fix:* Separate scratch zeroing, match LTO flags for `alt_vector.c`, and test static budgets separately from dynamic `turns` (including invalid inputs).

4. **How K can beat optimized safe Rust with equal guarantees.**
   At equal algorithms, safe Rust matches or beats K (`live_schedule` 1.01, `live_fused_equal` ~0.99) because both still pay bounds checks on graph-indexed loads (`incoming[a/b/h]`)—K `specialized` drops `valid()`, forcing checks back in. K's advantage with equal safety is **proof-carrying bounds elimination across construction**: verify `Graph` invariants once in a K builder so Lean4 discharges `incoming[a/b/h]` checks and emits unchecked native/NEON loads without `unsafe`, then benchmark against `flow::scheduled`-grade safe Rust.
