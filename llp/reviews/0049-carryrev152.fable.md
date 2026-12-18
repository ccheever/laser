# LLP 0049.019, Incremental line fitting — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/carryrev152.txt, SHA-256 95cfc34ccc560492912b9e81c4ee020abfe3b5af10d21dec67053b36a3988e4c

**Verdict: try it, on a branch outside the freeze.** The fixed Lean checker tests every appended goal against `afterCall`, so the worst case is rejection, not unsoundness. But one rejection flips `cutOk` for the whole function.

**Invalidating evidence**

1. **Cert misalignment.** `prove_goals` uses `filter_map`, so one unproved appended goal shifts every later cert. `prove_goals(&after_hyps, &after_hyps)` would also let derived facts cite themselves, at indices `afterCall` lacks.
2. **Overlap.** If `n=step(current:n,…)` writes `n` directly, `argsOverlapMod` voids all postconditions and the rule does nothing. `echoed` reaching 4/4 suggests a temp; confirm.
3. **Probe-shaped.** Inline midpoints, two-hop chains and the size caps fail silently.

**Minimum fix:** build each two-index cert against the list mirroring `afterCall`, append a fact only with its cert, and assert one cert per goal.

**Tests:** both parameter-free probes reach 4/4; destination equals argument; premise modified before the call; too-small bound; corrupted index; 129 hypotheses; a fifth candidate; old masks byte-identical.

**Rust:** safe Rust slicing `&line[..used]` once pays one check and can compile branchless; K's fallback costs a compare and branch per iteration. Warm repeated queries hide mispredictions, flattering branchy code. Guarantees differ: Rust proves no progress, and K with a fallback proves no logarithmic bound.

**Faster K:** transfer removes no instruction that p4 didn't; it only saves the parameter. The lever is proving the midpoint unguarded (a shift fact like `2·(d>>1) ≤ d`), which deletes the branch and yields the bound; then a `csel` update.
