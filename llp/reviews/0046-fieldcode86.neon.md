# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/fieldcode86.txt, SHA-256 60e341755e74f88f82a6e7f59421c691903cddaca26b2ffaf1ee385a6fd2934a

**Status:** Independent read-only review; no ratification.

**Existing Arm64 obligations:** Caller disjointness, loan extents, shadow-buffer edit checks, cumulative fuel, `indexOK` cap/root stability, and `validImage` clock/budget checks remain intact in the shown code, except for an unverified `DIRECT`-path gap.

**Findings (by severity):**
1. **High — Potential entry-scan bypass in `DIRECT` mode:** `index.rs` emits the scan into `guard` using `frame.reg[...]`, while `laser_inner` zeros `frame` and under `#ifdef DIRECT` calls `invoke(n, values, ptr)`. The receipt shows `direct_linked_words == exact_body_words == 143` (vs `179` exact-linked). If `DIRECT` skips `guard`, it executes an unchecked body and biases direct benchmarks.
2. **Medium — Conditional Lean transfer (`validImage` → `Run`):** `RegionFields.lean` assumes `group`, `wordLoad`, `contents`, `capEq`, `cmn`, `keepEqual`, and `miss` as `Run` fields without proving them from `validImage`/`columnOK`. `Column.readsLane` delegates load-direction and 4-byte unsigned width checks to `fieldOffset` (omitted).
3. **Low — `columns.rs` projection/scan mismatch:** `project` skips arbitrary pre-loop rejections without verifying `len % stride == 0` and requires fixed operand order. Safe (scan enforces `count & mask`), but can unexpectedly reject valid K inputs.

**Concrete corrective advice:**
- Enforce an equivalent scan on `values`/`ptr` in `DIRECT` mode (or forbid `DIRECT` with `check fields`) and add a negative `DIRECT` test with a late bad record.
- Explicitly check `reads e.w` and 4-byte unsigned width in `Column.readsLane`; close or explicitly scope the `validImage` → `Run` gap.
- Test a second layout (`stride = 2`, lane 1 via `ldr w, [x, #4]`) and discriminating negatives: off-by-one/misaligned last record, unvalidated pair second word (`w12`), smaller shift (`lsl #1`), stale flags (`cmn; cmp; b.eq`), overwritten index, `b.eq` taken edge, writeback load, and `count % stride != 0`.

**Challenging Rust comparisons & beating Rust:**
- Measure `old` vs `old+scan` vs `new+scan` against optimized/shipping safe Rust paying the *same* single validation—avoid charging K twice (K validator + C scan) or charging Rust a redundant scan if a private validated newtype avoids it.
- K can beat Rust with identical guarantees by: (1) replacing the O(N) entry scan with a static producer proof from K's validator; (2) fusing a NEON vectorized scan into `clean:` instead of scalar C `memcpy`; (3) keeping zero-spill NEON bitset schedules (`ldp q`/`orr`/`bic`) that safe Rust struggles to auto-vectorize across dynamic gathers.

**Limitations:** Packet omits `invoke` (exact/`DIRECT`), `fieldOffset`, `walkOK`, and `prior` for `.block`; these could not be audited.
