# LLP 0049.017.013, Checking callers — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design assessment re-review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/positions237.txt, SHA-256 eb4dcbb16346c9dcb7db581e595f4577e83a683208d3e4d6d96aa18b6952588b

**Draft assessment — no concrete blocker for same-author transfer.**

The corrected shuffle removes modulo bias and balances positions in both layouts. The revised decisions are justified. Keep strict calls, the atomic exit and independent leaf checks. Retain the alternate schedules as regressions. The proof boundary remains unchanged.

**Methodology advice.** Position balance does not guarantee balanced predecessor effects. Check carryover and report block-level uncertainty before interpreting small differences. The duplicate measures repeatability, but its interquartile range cannot establish equivalence.

**Rust comparison.** Source-order vectorized Rust strengthens the Lift result. Matching forced-call Rust does little to establish competitiveness against optimized Rust. Repair’s dense and clustered losses deserve particular attention. Shipping Rust remains unmeasured.

**Next experiment.** Try bounded unrolling with ordered calls and conditional stores under the strict contract. Under a separately specified value contract, test checked SIMD Lift with independent wrapping accumulators and a scalar tail, plus a dense Repair fast path. Prove preservation of bounds, ownership, required effects and results. Give optimized Rust the same opportunities. Keep production Rust.
