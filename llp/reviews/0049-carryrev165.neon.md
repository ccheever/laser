# LLP 0049.019.005, Inline machine helpers — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/carryrev165.txt, SHA-256 335d2b4f57d06cf1b61bfe67735b14a98f9b49ea9d7a4529a362c222b01fd109

**Assessment:** Good bounded experiment. Single-use connections catch stale wiring (`x8` vs `x12`) with zero codegen cost, avoiding per-callsite Lean theorems.

**Concrete gaps:**
- **Dynamic use:** Rejecting "return to the same consumer first" breaks loop-invariant values (producer outside loop, consumer inside). Unreachable consumers also need an explicit rule.
- **View rules:** Requiring `let bias = half.w` before using `half` is arbitrary; `edit` clobbers are already caught by the backward walk. Worse, nothing forbids multiple views (`bias1`, `bias2`) smuggling unconstrained fan-out, and wrapping `dup` in a 1-instruction helper adds boilerplate.

**Rust comparison:** Unconvincing. Rust matches K at 4,096 (1.01x) in six register-free lines; K's length-17 edge (~0.95x) sits near layout noise (0.97x vs identical assembly).

**Beating Rust:** Stop matching LLVM's schedules. Use K's proof-backed control to software-pipeline `Lbig` (overlapping next-block loads with current adds) and fix the shifted-clear alignment loss without sacrificing bounds/overflow guarantees.
