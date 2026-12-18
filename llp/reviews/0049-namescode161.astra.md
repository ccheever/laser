# LLP 0049.019.004, Block facts — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/namescode161.txt, SHA-256 746a7ddc479726f1bf6ca9e4bde7e4d470d1e01857d5fbf4ec00a1550dd497fe

1. **High — Negative tests can pass for unrelated failures.** `replay.rs` accepts generic `Invalid `, type mismatches or unsolved goals anywhere in `Advance` or `Source`. Require a diagnostic at the intended obligation and kernel-checked counterexamples for the misplaced store and skipped advance. The trap witness is stronger.

2. **Medium — Entry costs remain partially handwritten.** `fit` assumes `pre+2` for the nonempty prefix. An innocuous binding inside `if used!=0` breaks reuse. Derive branch costs from the actual statements and test this edit. `transfer` preserves soundness, but the demonstrated reuse scope is narrower than intended.

3. **Medium — Metadata introduces compatibility limits.** `portable.rs` rejects every source export exceeding 256 name bytes or 2,048 bindings, including proofs that never resolve names. Document and test these boundaries or gate metadata separately.

4. **Low — Guard coverage is incomplete.** Changing the counted lower bound and search comparison does not exercise a changed `while` guard. Mutate `lo<hi` to `lo<=hi` and establish the empty-input failure.

5. **Performance — No parity evidence.** Benchmark fused optimized Rust with an `x>=width` fast path against equivalent K, preserving validation, exact stores and overflow checks. Measure paired latency and memory across short, rejected and full batches.
