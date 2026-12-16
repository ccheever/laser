# LLP 0038, Measuring mixed lines — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of mixed measurements, budget behavior, dispatch and the Rust comparison. LLP 0038 records the outcomes.
**Input:** Laser-Measure.OEas9T/panel/measure.txt, SHA-256 f66d028fe21bf3ce30f887e31e15b20bc5575493a6972c3bdb8552c23bed3bb1

**Verdict: revise and keep experimental. Keep `direct` as a stopgap hint, not as the design.**

**Blockers for the next section**
1. **Possible exclusion gap.** A span row that overflows first is pushed with `SCAN_DONE`. The reference reaches `FIT_INSPECT` and may `Skip` via `after_hanging_space_with`, which needs `cells[end].is_place()`. `scan_row`'s four marker conditions cover that only if `is_atomic()` includes places. Prove it, or add a marker and a targeted test.
2. **`direct` is under-tested.** It was timed on synthetic inputs only and is absent from the corpus and budget runs. Its guard is a third hand-copied detail predicate. It reads as sound only as a hint:
   - False positives fall to the scalar branch, which per its comment filters, charges, then excludes, in K's order.
   - Raw and clamped cells agree because `tab ≥ settled ≥ start`.
   - `measuring` short-circuits the guard on resume.

   Run the 1/7/255 dumps and the corpus before making it the default.
3. **The plain path regressed.** latin, unbroken, thai, kana, rtl, short and empty run 11–16% slower than prior with zero spans. `aligned` matches K there, so the shared runtime-`mixed` helper is the cause, not K codegen. Specialize now, not later.

Masks and summary merging read consistent, but `1<<(i&31)` leans on wrapper validation; state `requires` on the helper.

**Does `direct` earn its keep?** Yes: 7 scans faster, none separated slower. By ratio it is still far behind:
- edges: about 3.97µs against ship's 2.08.
- spaces: about 6.7µs against ship's 2.9 and scalar's 4.4.
- churn: unchanged, at 272 calls for 351 charges.

One-row lookahead is too weak.

**Comparison**
- Four of the 11 wins over ship are inputs of ≤0.06µs, and five are span-free plain inputs inherited from prior. Losses reach +214% (spaces) and +198% (edges).
- Scalar is about 30% slower than prior on edges. The new detail path costs before spans exist, plausibly from the 14-scalar call and `flow.index` replacing the cursor. `packed` keeps shipping detail arithmetic, so it is not like-for-like there.
- Ranks 5 and 14 of 18 give a middle band, not a confidence interval. The paid and corpus runs are single-layout.
- By ratio, `aligned` beats `packed` on long (about 15%) and marginally on sparse, tabs and inline. The algorithm is competitive; the boundary costs 12–39%. Confirm in `pairs.csv`.

**Beating Rust without weakening guarantees**
- Store the run length to the next detail row at prepare time and lend exactly that slice. This removes zero-row calls, the guard and the in-loop marker test.
- Batch detail rows in K over a borrowed record slice with prepare-time edge deltas. Same operands give identical bits, except on start-clamped rows. The host keeps tabs and inspection.
- Inline the K object through cross-language LTO, with checks retained.

**Ergonomics and ownership**
- Loans, by-value masks and commit after the loan ends are sound. Job size and allocations are unchanged.
- "No language change" undersells the evidence. Positional adjacent f64s, three copies of the invalid literal and the `+0.0` trick argue for by-reference records in `@export_abi` and helper preconditions.

**Adoption: no.** K wins none and loses 16 scans against packed, loses to ship at 96px on the corpus, and is slower than ship on most budget rows. Combined times are within 0.5% of prior.
