# LLP 0049.019.005, Inline machine helpers — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/cutfinal168.txt, SHA-256 c87bafdb35752a8fd96db62a37462cf79194d2a27fa680af2f463fd5d94ce901

**Blockers**

1. **Binding covers one execution.** `twoVisits` binds setup to use only for `exactFit`. `overflowRetry` and `fullBytes` also run the loop but go through `Wide.executed`, which checks no binding. A duplicate producer taken only when `used ≠ 0` passes everything. Extend `Live.check`: the only edge into the loop region is the fallthrough into `header`, and nothing enters the setup span except at `setup`. Binding then holds for all inputs and the trace becomes the non-vacuity witness.

2. **No proof log.** I ran nothing. Without `LASER_LEAN_CHECK` all six tests return early as passes. Acceptance needs a log from a run with it set.

3. **The trial ranks nothing.** Byte-identical code measured 0.967 [0.963, 0.975], then 1.026 [1.018, 1.028]. Both intervals exclude 1, so they omit placement variance and effects under about 6% are unresolved. The short-fit win (0.931) vanishes in reverse order (1.004, 1.022). K equals the assembly bytes, so the ratios compare one schedule with one Rust NEON build. There is no tuned or shipping comparison. Resample over layouts.

**Verdict: keep and revise.** Reading found no soundness gap. `First.more` rules out earlier stops. `pattern` holds from any state, so a misplaced label cannot shrink the producer.

**Missing control.** Nothing exercises the `useMask` arm of `lastCut`. Add a case where seeking publication from the first arrival fails.

**Faster K.** Each 24-word block carries six dependent adds through `x8`. Sum the block off that chain and add `x8` once. Compare-before-store, the write log and the label proofs should survive. The gain is unmeasured.
