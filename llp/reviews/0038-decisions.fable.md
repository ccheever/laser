# LLP 0038 and 0038.000, repeated tokens and spaces — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable (claude-fable-5-2), high effort, subscription and no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of research, proposals and source excerpts. Dispositions are in LLP 0038.
**Input:** Laser-Decisions.qvOLoy/panel/decisions.txt, SHA-256 971037788d481964bad5b7c78772e523bccbe6772a04effd7080219833c18440

**Verdict.** Yes, keep the corrected kernel in the example if the locked object meets the gate in both link orders, with the gate tightened as in issues 1–2. That is not adoption, and no timing of the corrected code exists yet.

**Issues**

1. **The gate rewards the fixture the paths were selected on.** The new classes map onto the mixed line (上海/かな ID·ID, 한글 H3·H3, the RI run, post-space AK/H3/EB). That line repeats 72 times, so prediction is near-perfect. Name the held-out corpus in the gate and report it as the only selection-free estimate. It also repeats per rep, so add one non-repeating stream as a diagnostic.

2. **"No resolved regression" passes on noise.** The earlier default order had bounds near ±30%. Pre-state a margin on the upper bound versus previous K for every other cell, calibrated by the duplicate `noise` arm. Run 43 rounds as before, not the minimum 31.

3. **The Rust arm cannot judge this change.** `candidate.rs` mirrors every path, so K/Rust measures codegen plus boundary. Rust `decide` is in-crate and inlinable into `refill`, while K crosses an ABI every 16 tokens. That is a quarter of the amortisation in the 64-token wrapper diagnostic. Carry the C-ABI Rust arm from the screen into the full run.

4. **Value correctness rests on a non-gating research proof.** `sameStep` shows new K ≡ prior K through one translator applied to both sides. `sameAfterSplit` is `resume` plus `sameStep`, and says nothing about the emitted loop or the adapter rebuilding state at refill. Standard verification (27/27, count) constrains no values. Record whether the first draft failed the 10.7M differential or the Unicode suites. If only Lean caught it, those tests are blind there. Keep the prior kernel checked in as reference and make the proof rerunnable.

**Faster without losing guarantees?** Probably, but not through more fast paths. ASCII is at parity with matched Rust, and the isolated 64-word diagnostic had single-file K ahead of Rust on both distributions. Public mixed is still +3.9%, which points at the boundary. Test release-only inlining of the exported kernel into the adapter via bitcode, as the sibling trial did between K modules. Proofs, `no_alloc` and check elision sit above that step, but object-identity evidence must be redone.

**Simpler source**

- **Allow mask:** use `(right&(CLASS|EAST|UNASSIGNED_PICT))==right` instead of denying `ZWJ_END|OPEN_QUOTE|DOTTED`. The missed bit was a denylist failure, and new bits would then fail safe.
- **Total after-space rule:** replace the 14-class list with an `allows_after_space` function. Once `last==SP`, about ten tests of the rule chain remain. It covers every class and derives from the rules, not the fixture, under the same Lean obligation.

**Adoption.** Unchanged: shipping Rust stays. Adoption needs parity against shipping and ABI-matched Rust per section and integrated, plus real fonts, styles and contention. This change cannot close the Rust gap, because Rust received it too.

**Confidence and limits.** High on the logic: I traced each new path against `allows_nonspace` and `advance_nonspace` and found no divergence, and `long.py`'s interval arithmetic is sound. Medium on the boundary attribution, which combines separate diagnostics with dependent samples. I ran nothing. The memory excerpt matches previous-K figures, so confirm it for the locked object.
