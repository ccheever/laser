# LLP 0038, Returning to paragraph bytes — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the first output port and its measurements. LLP 0038 records the revisions and reruns.
**Input:** Laser-Line-Output.hFu0Lf/panel/output.txt, SHA-256 1a67ddbf2ec37add1c7601b4f3d2624cc0d26ab16deeea4dae04a1f47a286aad

**Verdict: keep as an experiment and revise. No sub-RFC is justified now; make local repairs, then rerun the stale timings.**

**1. Speed: K trails matched Rust on every output row with offsets, and the wins over shipping are not K's.**
Indexed and long beat shipping by 56–59% but trail `aligned` by 58% and 38%. `direct` beats K by the same margin, so the gain comes from the host's batched charging. Two deficits:
- Search codegen: compact and churn are +67% and +50% against `wire`, which shares the scratch.
- Scratch bridge: long is +1.0 [−2.1, +2.7] against `wire` but +40% against `direct`.

Churn lines regressed against prior K (+6.1 [+4.4, +7.5]; relink +4.9 [+0.3, +8.3]). All eight lines rows trail `aligned` in followup. Hidden lines (+43% vs shipping) is inherited from paint.

**2. Correctness: the lower bound is neither proved nor tested at scale.**
Lean covers traps and `result==offsets.len`; three semantic mutants kept 66/66. The tests shown stop near 1,025 rows, 11 of 32 trips, so a trip cap of 16 would pass, and the widened midpoint never sees a sum above 2³². research.md omits the JSON's 23/26 functions and `assembly_verified:false`.

**3. Ownership and scheduling hold; the ABI is the cost.**
Charge order matches shipping. The 32-offset window comes from scratch size, not ownership: `words` is future-owned and dropped on cancellation. The midpoint failures are a checker repair, not syntax. Certified exports still return `Result`, so the host keeps `expect`, an assert on a proven count and a panic arm.

**4. The baseline cannot resolve small effects.**
K-vs-K excludes zero (compact output +1.0 [+0.1, +2.3]; relink long output +3.0 [+0.6, +9.0]), so gaps under 3% stay open; no job row resolves in both layouts. The 256-byte stack window is unmeasured, and the output future is 208 bytes against shipping's 176.

**Required fixes**
- Prove `projected_cell` returns the partition point over sorted starts; tests cannot reach 2³¹ rows. Parameterise the ABI limit so the Rust fallback runs, as `scan_parts` does.
- Use a halving-length lower bound with trips from length, which removes the midpoint sum.
- Return `terminal` to Rust; it is one comparison behind a fallible call.
- Rerun with thresholds calibrated on `repeat`, and report the promised min/max group medians.

**Later trials**
- A 64-bit layout-identical `usize` view with loans up to the uninterrupted run. Closing the dense gap would be the evidence for a native-width slice sub-RFC.
- A monotone hint from the previous offset.
- Infallible ABI for certified exports with cross-language inlining, which also helps churn.
