# LLP 0049.019, Incremental line fitting — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/carryrev152.txt, SHA-256 95cfc34ccc560492912b9e81c4ee020abfe3b5af10d21dec67053b36a3988e4c

**Verdict: Yes, try the revised proof transfer.** Keeping `Checker.lean` fixed preserves soundness; bugs cause Lean rejection, not unsoundness.

**Evidence that could invalidate it:**
1. **Aliasing (`argsOverlapMod`):** Both `call_facts` and `Checker.lean` drop `calleePost` and erase `dst` when `dst` appears in `args`. `narrow.lsrk` (`n=step(n,...)`) works only if IR lowers via a fresh temp; direct self-assignment breaks it.
2. **Cert/hypothesis alignment:** Two-index certs assume Rust’s `after_hyps` matches Lean’s `afterCall` order. `prove_goals` uses `filter_map`, silently dropping failures and misaligning `checkAllGoals`.
3. **Scope & stale `oct`:** One-hop unit bounds at call returns miss non-call assignments and multi-hop chains; `oct` isn’t updated with `call_facts` or derived bounds.

**Minimum fix & tests:**
- Assert temp-lowering prevents `argsOverlapMod`; emit explicit two-index certs without `filter_map` drops, verifying `after_hyps`/`afterCall` parity; seed `oct` if needed.
- Test `p3`/`p4` and `narrow`/`echoed` (4/4 Lean masks), plus negative cases: self-assign aliasing, unverified postcondition, widening update, corrupted cert (Lean must reject), and the 128-hyp/8-invariant caps.

**Rust comparison & making K faster:**
- Warm, predictable-branch microbenchmarks flatter register tuning and hide cache/mispredict costs. Safe Rust pays bounds checks only where LLVM fails to elide them, while K’s `inside` still pays a fallback branch without proving logarithmic steps.
- To speed up K with equal guarantees: prove midpoint shift arithmetic to remove the fallback branch, inline verified helpers, and emit branchless `csel` search with zero bounds checks.
