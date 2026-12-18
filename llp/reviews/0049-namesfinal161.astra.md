# LLP 0049.019.004, Block facts — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/namesfinal161.txt, SHA-256 0ac54424852214d74ccda26175b0f4091ea7b4d01edce87b2e079eb5063e0bee

**No blockers for keeping this opt-in.** The expanded replay and concrete counterexamples address the earlier correctness concerns.

1. **Low — Negative-test attribution.** `reject_at` identifies the preceding theorem, but an unrelated elaboration failure within that theorem could still pass. The independent kernel reductions substantially mitigate this risk. Check the expected diagnostic category too.

2. **Low — Reuse boundaries.** `Search.stride` still assumes equal branch lengths. An extra binding in just one search arm could require proof changes. Document this limitation. Execution-checked boundaries preserve soundness.

3. **Low — Performance evidence.** The revised budgets measure proof execution, not native performance. Before adoption, benchmark against independently specialized, fused, and shipping Rust. Try hoisting `min(adv.len, line.len-used)` after validation while preserving checked arithmetic, early rejection, and exact store traces.

The long-name fallback and reordered-companion tests adequately support the stated scope. Keep Rust in production.
