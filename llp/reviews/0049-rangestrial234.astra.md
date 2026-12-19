# LLP 0049.017.012.002, Consecutive ranges in one entry — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/rangestrial234.txt, SHA-256 01503d206590e26aff7e36f89ed5b1ec69e74a709604d036dae58d08ac31e4a8

Fair for retaining experimental schedules, conditional on resolving one reproducibility blocker.

- As pasted, `select()` never returns `row`. Consequently `before[name]` is `None`, and linked verification must fail. Reconcile the executed script and document the separate `--time` invocation.
- Paired inputs, shuffled execution, whole-buffer checks and matching external status branches make the timing comparison credible. Per-call output checks occur in a separate execution. The reported intervals describe dispersion, not confidence bounds.
- Cascade wins convincingly at 257 but loses shuffled short inputs against inline Rust. Its 4096 external result establishes no reliable advantage. Tuned calibration remains 81–89% slower than external Rust on long inputs despite substantial scalar improvement.
- Shipping Rust integration, memory costs and traversal’s fused Rust results remain unreported.

Try fixed-offset paired vector loads, specialized short tails and verified SIMD edits preserving ownership and required memory ordering. Fable’s guided success demonstrates schedule expressibility only.

**Keep production Rust.**
