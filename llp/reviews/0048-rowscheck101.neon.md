# LLP 0048.002, Frozen machine authors — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/rowscheck101.txt, SHA-256 08d8d444e53baf1949738b7fc8bd46eb5de48954f72eb4544b5c62147533c620

**Correctness & Coverage Blockers**
- **Unverified follow-up**: `adjacent_skip.lsrm` (150 insns) has no `caller` output, `image_hash` log, peak credit charge, or timing data in the packet. With `checked` at 9,961,790/10,000,000 credits on replay (8,233,505 on Ibex3), 9 extra hot-loop instructions risk credit-admission failure on larger graphs.
- **Silent baseline swap**: In `measured_construction`, `else if adjacent && (name == "authored" || skip)` assigns `adjacent.lsrm` to `incumbent` when `skip` is set, silently replacing the old K baseline in `rows_old`/`live_old`.
- **Coverage & ABI gaps**: `Region::parse` negative checks only run for `packed`. `malformed_columns()` only tests short columns at `limit = 1` on a 1-row empty-edge graph (missing `limit = 0`, `u64::MAX`, dirty scratch). No proof connects machine semantics or the private ABI to K.

**Measurement Blockers & Rust Comparisons**
- **Unattributed/incomplete results**: The timing table omits the variant (`adjacent` vs `adjacent_skip`), `trial inputs` digest, and `.memory` output. `positions` only checks `expert` and `same_rust`, not K leaf symbols.
- **Post-hoc bias**: `adjacent_skip` was authored after reading safe Rust, breaking the blind protocol with no out-of-sample workload.
- **Challenging optimized & shipping Rust**: K trails tuned safe Rust (`rows_tuned` 1.32–1.34×, `rows_uncapped` 1.37–1.39×; `live_tuned` 1.04×, `live_uncapped` 1.04–1.05×) and `live_specialized` (1.13–1.15×). Beating `live_original` (0.78–0.79×) conflates representation changes with solver speed; `live_original` is omitted from the packet, while `live_specialized` exposes ~14% overhead from the fixed `CheckedWriter` + 4-word `Row` + `convert` boundary.

**How K Can Beat Rust (Same Guarantees)**
1. **Split pass 1 from pass 2+**: Drop `subs x10, #1` from the hot loop and remove `uses` from `scan` (cutting pre-scan read bandwidth by one third).
2. **Cut SIMD-to-GPR stalls & dead stores**: Even `adjacent_skip` runs `umov` from `v24` on every fallthrough row and `stp` on unchanged rows; track `dirty` in a GPR and skip stores when `after` is unchanged.
3. **Exploit Arm64 & narrow the boundary**: Pack `[a, b]` into one 64-bit compare, use indexed `ldp`/`stp` to drop address arithmetic, remove `handler` checks already guaranteed by `CheckedView`, and specialize row width/output layout to eliminate `convert`.
