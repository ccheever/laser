# LLP 0049.017.013, Checking callers — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design assessment. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/localassess237.txt, SHA-256 0cbef56aec95d15da796937e5e5e1f2ddadf62066aebe69f2f9c347199ffb1a6

**Verdict** (packet-only, nothing run): keep both as Draft. I found no correctness blocker within the narrow model. Not ratified.

**Keep:** local W procedures, the `Ready` invariant, the atomic exit and the concrete leaf refinement. Withdrawing Early is supported (early/K 0.999–1.002).

**Revise (advice, not blockers)**
- `equivalent` only conjoins `Realizes` with the caller result, and `agree` relates two interpreters of one extracted Plan. Qualify "every initial memory" accordingly.
- The five linked mutations fail on "differs at word i". That is byte binding; call identity rests on the source regressions alone.
- Repair's 3.4–4.6% gap to out-of-line Rust sits beside a 2.4% identical-binary spread, so it is unresolved.
- The `#print axioms` output is absent and `trial.py` never asserts it. Gate on it.

**Rust challenge**
- `rust` Lift is not Lift: forwarding and the `delta` reduction are hand-written in `control.rs`. The equal-obligation arm is `calls`: ratio 1.000, at 108 vs 180 code bytes and 16 vs 80 stack bytes.
- `calls` forces `extern "C"` helpers. Inline, source-order Rust with vectorizers on was never timed.
- Seed chaining rewards hoisting the seed, and shared `invoke` overhead compresses the short-mix ratios.
- The excluded scalar binary appears to miscompile correct source. Reduce and report it. It is one data point for checking final words, with no generalization.

**K faster, same guarantees (hypotheses)**
1. **Value contract:** `Realizes` already licenses replacing `bl` with the summary, and a call-free caller needs no frame.
2. **Reduction:** prove the mod-2³² reduction split once in Lean, then select a multi-accumulator NEON body with a checked scalar tail.
3. **Repair under a final-state contract:** edit permission, initialized views and no observers justify a speculative load, a select and an unconditional same-value store. That is branchless and vectorizable; inline Rust did neither.
4. **Within the strict trace:** a bottom-tested loop and one counter.

Independent authorship remains the gap before any transfer claim.
