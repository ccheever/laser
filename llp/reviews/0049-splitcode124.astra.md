# LLP 0049.012.003, Separate providers — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/splitcode124.txt, SHA-256 39ef2501c63b2cd930e28255ddb788c165e0808680e314f3c709c5978a230664

## 0049.012.003 — Independent review

**P1 — Selected leaves bypass view-length validation.** `caller.rs::Export::packet` skips the `length < 2^32` checks emitted by `body.rs::emit`. `support.lean::marshal` checks only the readable prefix. A directly selected root can therefore succeed on an oversized mathematical input where its ordinary forwarding wrapper fails. `Compare.lean::step_order` explicitly assumes `small`, masking this discrepancy. Regression: compare a selected scalar leaf reading two words with its forwarding wrapper on a symbolic list of length `2^32`. Establish a uniform domain or generate identical guards.

**P1 — Ordered consumption remains untested.** `Compare.lean::step_order` compares producers. It never checks `count_record`’s actual assignments. Exchange `c=s.c; d=s.d` with `c=s.d; d=s.c`. The ordered producer theorem survives, and the final sum can remain correct. Compare the generated loop transition’s ordered state using eight words with only word 2 nonzero. Limit published claims to scalar equality until that comparison exists.

**P2 — Identity ambiguity hypothesis.** `providers.rs::compose` rejects ambiguous selected names, but `forward.rs::imported_parameters` and `caller.rs::export` use first-match resolution. If duplicate public definitions can reach this layer, an ordinary imported product or root could bind incorrectly. Test duplicate exported names with distinct IDs and identical layouts. Require uniqueness or document the upstream invariant. The supplied nominal-product checks otherwise cover the principal cross-module collision.

**P2 — Option-loss hypothesis.** `prove_asm.rs` stores one `value("--require-model-eq")`. Verify repeated flags reject or accumulate both requests. Make the second comparison false and require no publication. The packet omits duplicate-option handling.

**P2 — Solver limits.** `graph.rs` misleadingly groups 45 seconds and 65,536 report bytes with per-comparison heartbeats. `caller.rs::replay` shares both across the entire file. Test many individually successful pairs and distinguish aggregate exhaustion from theorem failure.

**Performance.** Shipping Rust loses consistently, but optimized `split` beats both extractions on mini-runtime vectors (1.018×). Fresh comparisons remain unresolved. Archive identity establishes proof neutrality only. Try independent vector accumulators with deferred widening under the proven 120-word bound, preserving checked tails and ownership. Compare equivalent tuned Rust, linked bodies, paired uncertainty and memory costs. No adoption.
