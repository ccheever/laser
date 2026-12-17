# LLP 0049.012.009, Linked iterations — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/linkedrev130.txt, SHA-256 79a2614fd0342a4a048b42084f48aefea6934efd3401b6f7dd76d4db9cfbb789

**Independent Review — LLP 0049.012.009 (Revised) — No Ratification**

**Lean Replay & Trust:** Running the symbolic checker in Lean via kernel reduction does not close the end-to-end gap without a soundness theorem linking it to a formal Arm64 semantics sharing `applyBlock machine`. Otherwise Lean only certifies that an unproved interpreter returned `true`, while `Fold.folded` still models fueled IR. Mach-O symbol sizing (gap-inferred), call-site binding, mid-function jumps, callee-saved/SP/LR preservation, and memory validity remain trusted.

**Counterexample (Candidate Invariant):** The revision checks `r ≥ 2G` at arbitrary prior progress `p` (back edge) and enumerates bounded residuals `r < G`, missing arbitrary-`p` exits where `G ≤ r < 2G`. Mutate `_partial_value_tally` at `0x1c0` from `cmp w11, #0xf` to `cmp w11, #0x0`. For `r ≥ 8` rows (`w11 ≥ 16`) and `r < 4` (loop bypassed), behavior matches; at `r = 5` (`w11 = 4`), `b.hi` wrongly loops again, reading three rows out of bounds.

**Stronger Implementation:** Keep invariant search untrusted, emit a per-block CFG/register certificate, and check it with a small Lean validator *proved sound* against one Arm64 subset semantics. Verify all three regimes at arbitrary `p` (`r ≥ 2G`, `G ≤ r < 2G`, `0 ≤ r < G`) plus ABI preservation.

**Author Control:** CLI flags still leave pointer arithmetic, induction variables, and redundant guards (`cmp w10, w1; b.hi`) to Clang; authors receive refusals, not predictable lowering.

**Rust Comparisons & Beating Rust:** Matched Rust beats K everywhere (1.011–1.030; 1.138–1.148 on 0–15 rows), the exploratory `0.994` CI touches 1.0, K rotates link order while Rust stays fixed, and the shipping predicate is a non-scanning strawman unused by the emitter. To beat Rust preserving checks: lower `schedule_guard` to eliminate redundant loop-exit tests, parameterize packets over `[base, #imm]` to drop `mov`/`add x0`, accumulate counts in NEON lanes with one post-loop reduction, and bypass partial initialization on short vectors.
