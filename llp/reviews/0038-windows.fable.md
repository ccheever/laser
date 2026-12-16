# LLP 0038, Paint windows — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the paint window port, measurements and Draft 0038.001. LLP 0038 and Draft 0038.001 record the outcomes.
**Input:** Laser-Paint-Windows.zqe3Aq/panel/windows.txt, SHA-256 322d30fcf31c8e96dfaca5a6bb3d0d00e4e5e9a1c4dd50078e8fa28ed5aed766

**Verdict:** keep the windowed projection as a local experiment, but revise its claim and host code. Implement the complement change now, narrowly, once the two RFC must-fixes in issue 4 are settled.

**1. Attribution — must-fix (text).** The win comes from the window algorithm, not from K.
- `inline` is the only matched control for the mask. It puts the K boundary at neutral to about 4% slower (hidden project +3.5 [+1.6, +5.7], relink).
- `aligned` also changes the output partition, so it cannot isolate K. Yet it is clearly faster on spaces lines in both layouts (+7.7, +5.3) and nearly removes the one clear loss against shipping (spaces lines +8.9, +8.8).
- The method's own rule prefers that simpler alternative; the research does not say why it is set aside.
- Hidden job is +0.0/+0.8, so the target saving (about 0.6 µs of 54 µs) is invisible end to end.

**2. Spec boundary — must-fix.** The theorem ties the emitted function to a newly written `event` spec, and nothing ties that spec to the scalar K rule.
- `paint_events` checks against a hand-written Rust loop, not `project_cell`.
- The new `hangs` skips K when the previous visible cell is not blank, which assumes `project_cell` never returns `HANG_SPACE` without `BLANK`.
- Both domains are finite, so add exhaustive differential tests: `project_events` against folded `project_cell`, and every blank-free prior × facts.
- The proof ran on the XOR spelling while timing used tilde; the only bridge is object identity on one toolchain.

**3. Scheduling evidence — must-fix.** The arithmetic holds: a window ends exactly before the wrap, so each yield lands on the same cell as scalar. The supplied test does not show it.
- It checks final output and the final counter on nine seeds, with no suspension positions and no cancellation.
- I can't tell whether `projected` is independent of the windowed code.
- Keep the baseline scalar projection as a test-only oracle, assert cells visited at every `Pending` for all 256 seeds, and drop the future at each one.

**4. RFC trust claim — must-fix before implementing.** "No new proof claim" is inaccurate. `opaque` is sound by over-approximation; `bxor` is a refinement, so the serializer gains a trusted equivalence with native lowering.
- **Exact match:** require the bitwise-not operator with operand and result both `u32`. The catch-all `Unary` arm currently covers every non-`Neg` operator.
- **Oracle steps:** dropping an `opaque` drops an `o.advance`, shifting later oracle indices in every function using `~`. Show that nothing (Pilot correspondence, stored witnesses, caches) depends on step position.

With those, implement: it is one arm, the acceptance checks are mechanical, and the proof then runs on the spelling that was timed.

**5. Making K faster — later trials**, each checked against the oracle from issue 3:
- **Port the output partition** to the K host; this is the likely source of the 3–8% lines gap to `aligned`.
- **Copy visible runs in bulk** (`trailing_zeros`/`trailing_ones`), with the hang check only on the first cell after a saved place. This targets the +2–8% dense projection gap to shipping.
- **Build class masks once** in `Flow` instead of two predicates per cell per window.
- **Memoise `hangs`** from K over its small fact domain; spaces makes 192 scalar calls.
- **Skip** 64-bit windows and cross-language inlining; `inline` bounds the gain at about 4%.
