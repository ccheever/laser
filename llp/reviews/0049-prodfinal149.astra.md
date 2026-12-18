# LLP 0049.017, Composing checked operations — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/prodfinal149.txt, SHA-256 34451d87a45d5a2b3fe35c8c646b78fae03b3641b2a63bcad731aa57dd2a337e

**Verdict: No new proof-soundness blocker found in the supplied code.** Two verification gaps remain before claiming comprehensive native coverage.

- **Medium — Mixed-input test is insufficiently discriminating.** In `probes.c`, the only successful mixed case places all three views at `end-16`. Consequently, `a[0]` equals the low half of `b[0]`. Incorrect operand substitution or base selection could survive. Add successful cases with distinct buffers, unequal values and partially overlapping offsets. Retain the existing guard-page matrix.
- **Medium — Native selection and reproducibility.** `direct()` discards build metadata and never checks linked instructions for the tied or counted probes. Assert actual selection and inspect the linked probe executable. Archive byte equality strengthens the benchmark evidence, but `replay()` checks only `first0`. Bind every measured image to its recorded digest and validated archive.

**Proof and regression assessment.** The seven-bit cursors, pre-increment bounds, zero-extension model, immutable u32 alias propagation and recursive cast capture look sound. Counted state preserves binding identity and projects written slots correctly. The direct Lean refusals are useful. Add a chained-alias capture test and replay existing short counted proofs because `@SMALL@` changes simplification for unrelated workers. Native refinement remains outside the demonstrated theorem.

**Timing.** The 16-element schedule convincingly beats ordinary K at 4,096. At 341, uncertainty crosses both the 1.3× speedup target and the 1.15× tuned-assembly ceiling. Shared `umlal`/`umlal2` instructions rule out attributing gains simply to instruction admission. Optimized Rust parity remains unestablished. Keep Rust in production.

Static review only.
