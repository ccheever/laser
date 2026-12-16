# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/loopcode440.txt, SHA-256 63cd98ba0419354d3959330e02941b67c85882db7860b9766a7a46c0bb08cc80

Three substantive gaps remain.

- **Misleading allocation repair.** `Arena.push` recommends fixed backing, yet the verifier explicitly says borrowed backing can grow. Recommend a checked capacity guard or a genuinely non-growing operation. Test that the suggested repair satisfies `no_alloc`.
- **Timeout coverage.** The 12 ms test asserts only a lower bound. A regression that waits 750 ms would pass. Test the upper bound with scheduling tolerance and independently verify the 32 ms missing-label budget.
- **Warm performance.** The paired intervals still admit 21.9% layout and 16.8% rank wall-time regressions. Lock avoidance explains why direct overhead should be small, but the RFC’s retention criterion remains unresolved. Predefine a material regression threshold and collect more pairs.

The four-client cold CPU reductions are convincing for these workloads. They establish compiler work sharing, not K performance against optimized Rust. Compare equivalent and shipping Rust with matched concurrency, cache state, memory accounting and correctness checks.

For faster K compilation, index unique providers once per graph and reconstruct shortest witnesses from predecessor links. Both eliminate repeated work while preserving ambiguity handling, traversal order and verification guarantees.
