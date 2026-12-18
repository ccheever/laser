# LLP 0049.019.004, Block facts — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/editfinal160.txt, SHA-256 4ef88f9156175055a9ed2808bc16373381af47cbec7aaac62596aff21d6dda1f

**No remaining actionable blockers** for the opt-in source-model experiment, based on static review.

The revised store bound, code separation, rejection assumptions, wide arithmetic tests, and exact write traces address the material concerns. Composition carries initialized, ordered memory into search, including ties, reduced limits, and logical rollback.

Two nonblocking recommendations, ranked:

1. Require the misplaced-store mutant to fail the original `fit` proof. Its distinct trace currently demonstrates detection without testing proof rejection directly.
2. Make skipped Lean replay visible in CI so an unavailable toolchain cannot silently produce a green verification run.

The trusted exporter and producer machine-code gap remain appropriately scoped.

No Rust performance conclusion follows. For future comparison, benchmark against equivalent optimized Rust and test bounding iteration by `min(adv.len, line.len-used)` after validation, preserving early exit and exact writes.

I did not execute the tests.
