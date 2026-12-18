# LLP 0049.019, Incremental line fitting — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/baseline152.txt, SHA-256 599a885cf6d21dcb863799f5e9117c879bfbcce95a6600916daaac72371d465c

**Verdict:** by inspection only (nothing run, as instructed), I found no contract violation in any of the three entries. The comparison is fair entry-versus-entry but not yet language-versus-language. "Expert" is justified for craft and unproven for speed.

**Correctness (hand-traced, all three)**
- **Shapes:** C > 2^20 or used > C writes all-ones and stores nothing. C = 0 with null, and used = C, never dereference.
- **Overflow:** block totals are exact in u64 (at most 25 terms) and stores follow acceptance. So limit = 2^32−1, and width > limit with a zero advance, are handled correctly.
- **Bounds:** reads are capped at min(room, len). Every hit window stays inside `used`, including 0–7, 8, 24/25, 48/49 and 2^20.
- **Ties:** `<=` throughout.

**Fairness**
- **Algorithm:** same ABI, representation and block-accept scheme, so the entries are comparable.
- **Flags:** `rustc` is unpinned (PATH pins only LLVM), and `-O` was opt-level 2 before Rust 1.86. The asm object is byte-checked with `cmp`; the Rust object is not.
- **Evidence:** only the asm shows a test runner. `test.c`, evidence, limits and abandoned attempts were not in what I was given. One common differential harness should run all three.
- **Budget:** `rain` and `gale` share a file and helpers, while the brief says one final entry. Confirm each had its own 14 minutes.

**Expert label**
- **For:** flag-only validation, no stack, store-after-validate, branch-free hit ladder.
- **Against:**
  - Fit carries width through six serial adds per 24 words; the Rust source carries one or two.
  - No block path runs at 17 (runs are under 16 words), and only about ten blocks run at 257.
  - The computed `br` can mispredict when `used` varies.
  - Power-of-two probe strides alias in cache near 2^20, outside the measured sizes.

**Where K can compete** (K withheld; I assume the same brief)
- **Stops:** all three discard a rejected block and replay it by fours, then singles. Reusing the exact partial ends to locate the stop would win the late and early cases.
- **Length 17:** probe-free counting for used ≤ 24.
- **Fit:** a one-add carry chain.
- **Not representation:** prefix rollback plus O(1) append leaves little beyond sorted cumulative ends.
