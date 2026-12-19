# LLP 0046.048 and 0049.017.010.003, Trail and store steps — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/code186.txt, SHA-256 a9781d768798b7d364c706b660f50b2a8c3fdb9386598db38d4f7c2ca12dbfde

**Medium — Measurement.** `extra` executes 25% more repetitions but records the nominal count. This intentionally plants a slowdown, yet its reported nanoseconds per operation are inflated. Record actual repetitions separately. Replaying identical irregular inputs up to 3,072 times also permits branch-predictor learning. Treat results as warm repeated workloads. No timing observations were supplied to establish parity.

**Medium — Portability.** Gale’s `umin` at `0x100000bf0` requires FEAT_CSSC. Confirm host support and restrict conclusions to compatible CPUs.

**Low — Lean regression coverage.** `wide 400` writes 7 into the upper word of a published 64-bit 7, whose upper word is zero. Add a genuinely identical-value overlap test. The separation predicate itself correctly rejects both cases.

**Linked review.** I found no concrete ABI or functional defect across all eight first0 routines. Rust’s paired shortcut preserves the last append, and Gold’s unchecked loop has sufficient reserved capacity. Both handle full-capacity removals. SIMD fare tails appear bounded. The rivals are legitimate optimized controls, though their algorithmic advantages prevent isolating compiler quality.

**K opportunity.** Carry the live top in a register, prove sufficient capacity once for an unchecked append loop, and vectorize fare with a bounded scalar tail.

**Lean repair.** `covers` accounts for modeled legal edits. Shared replay preserves ordered writes and mask dependencies. `Inputs.check` enforces full eight-byte separation through `reserves`; generic replay alone does not. This is static inspection, without proof execution.
