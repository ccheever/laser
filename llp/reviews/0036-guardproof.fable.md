# LLP 0036.005 writer results, revised trial — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable (claude-fable-5-2), high effort, subscription and no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of research, proposals and source excerpts. Dispositions are in LLP 0036.005.
**Input:** Laser-Writer.58xiNM/panel/guardproof.txt, SHA-256 6a02769c90b1dc42f1442cf0da922a898a7efa6910132262c13e74b47b19ed21

**Verdict: don't build publication on this rule yet.** The big-M encoding is sound on u32 (S≥1 gives Y−M·S≤0≤c and −Y−M·S≤−M≤−c), and `prove` fails closed through `verify`. The problem is what it certifies.

**Blocking**
1. **The original-mutation control was not run.** `probe.py` only flips the literal in the newly added branch. On the old shape, the correct writer is already Unproved, so no mutant can be distinguished. On the new shape, deleting the final `n+=1` is reachable only with `text.len>0`, so I expect all three clauses Proved.
2. **The engine is non-monotonic.** True `requires` drop approved sites 44→18 and fail function 7's cutpoint. Diagnose this before interpreting any Unproved.
3. **Erasure breaks the proof-code binding.** The lowered IR is not the witnessed IR. Require byte-identical C and object against the same source with clauses deleted, and mask equality instead of site counts.
4. **The translator is trusted.** `guarded_result` is unverified Rust, and a Lean lemma about the math doesn't cover it. Differential-test source semantics against the goal over {0,1,c±1,M−1,M}³, plus duplicate atoms and one dropped half of `==`.

**Simpler alternative**
The disjunctions exist only because zero means both refusal and empty success. The native entry already returns status separately from count. Give K a refusal form that maps to status, and the contracts become unconditional: `result>=1` and `result==dst.len`. That removes big-M, the order-sensitive `or` chains and the restructuring. `result>=1` should also reject the original mutation on the existing loop. This is Rust's answer (`Result<NonZero…>`), but statically checked.

**Where K wins**
Rust cannot state `result<=text.len+1` statically. If K proves it, the host sizes once and capacity refusal is unreachable. That is a real input-dependent count, which a constant in a hand-written branch is not.

**Decisive tests**
- Run all 30 mutants plus new-branch mutants on the restructured writer. Count build-time rejections not already caught at runtime.
- Try `ensures result>=1` and `result<=text.len+1` on the unmodified cursor loop.
- Minimise the `requires` regression to one loop.
