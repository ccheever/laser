# LLP 0038, Revised paired cut checks and LLP 0038.008 — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the revised experiment, timing results and proposed withdrawal of the widening rule for this port. See LLP 0038 for the completed suites and subsequent adapter control.
**Input:** Laser-CutPairs.Es3NC7/panel/recheckcuts.txt, SHA-256 f0975ece5684d21fc3d3318afb298d7e7bdf716f32a4e261165629fe797809c5

**Recommendation: keep as an experiment (no adoption) and revise the record. Withdrawing 0038.008 for this port is right.**

1. **Per-call parity looks unreachable.** Rust behind the same ABI still trails matched Rust by about 25%/22% (156 vs 125; 5.87 vs 4.81). K's deficit against that control is only open/14%. The boundary dominates. To win, cross once per immutable run: lend rows, mask and a slice of ranges, and write bits into a caller buffer. Cross-language inlining is the alternative. Neither weakens the proofs.

2. **Hidden checks.** "Zero runtime checks" omits five hand-written guards per iteration, a dead `half>n`, fuel 33 and `valid`. Lean shows `invalid` is unreachable below 2^32 rows, but nothing ties the model to K source. A `lo+width<=len` invariant and `x>>1<=x` are better verifier targets than widening, and may explain the spaced 14%.

3. **RTL is unexplained.** Forced and rustabi equal direct, so the cost is adapter-side Rust, not K. Bisect `inline(always)` and placement.

4. **Record gaps.**
   - Public spaced widths trail shipping by 19% and matched by 8%, unreported.
   - ASCII is uninformative at a 14% band.
   - Cut rows read 1–165 µs against a 1 ms target; state the normalization.
   - If units are comparable, cuts are under 1% of the integrated primaries, which are all open.

5. **Outstanding.** Full suites and the `#print axioms` output.
