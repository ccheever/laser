# LLP 0049.019.004, Block facts — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/namesfinal161.txt, SHA-256 0ac54424852214d74ccda26175b0f4091ea7b4d01edce87b2e079eb5063e0bee

**Verdict: No remaining blockers for keeping this opt-in.**

1. **Correctness & scope (strong):** `walk`/`transfer` enforce exact execution without skipping stores, traps, or early returns. Uniqueness checks (`unique?`), top-level-only loop matching, and non-truncating >256-byte handling are sound. Replay across shifted locals, extra branch/loop bindings, and reordered companions demonstrates the claimed scope.
2. **Negative-result rigor (strong):** `reject_at` pins failures to the intended theorem while excluding timeout/recursion-depth false positives, backed by concrete kernel and Pilot reductions (`BadEdit`, empty-line `.stuck`, `Disagree`). Minor fragility: scanning for `theorem ` prefixes would miss `private theorem` or `lemma`.
3. **Ergonomics (minor):** `pathSteps` only counts flat top-level branches, and `stride` still hardcodes loop-body branch overhead (`+ 2`/`+ 1`). Sound because `walk` verifies execution, but nested branches will require updating the cost proposal.
4. **Rust parity & speedups (deferred):** Keep Rust in production. Future benchmarks need optimized shipping Rust—fused calls, inlined SIMD/branchless search, and hoisting `min(cap - used, adv.len)` post-validation—with identical overflow and store guarantees.
