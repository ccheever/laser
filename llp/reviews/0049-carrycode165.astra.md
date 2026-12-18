# LLP 0049.019.005, Inline machine helpers — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/carrycode165.txt, SHA-256 6058a1d93aa52c6bd2d6a0a3a6aeb93b285f0df876acfa36233ca1c3733e0282

**No correctness blocker found by static review.** Connection propagation, nested frame accounting, physical alias rejection, X-to-W projection and backward freshness checks appear consistent with the revised contract. The Lean broadcast theorem correctly requires the mathematical sum to fit before asserting low-word equality.

**P2 — Analysis budget excludes graph construction.** `result.rs::check` builds every predecessor list before charging its 1,048,576-step budget. Reproduce with a synthetic graph containing 1,025 dispatch nodes each targeting 1,025 nodes, followed by an adjacent producer and consumer. Construction exceeds the advertised budget while traversal can succeed immediately. Charge predecessor insertion too, or document a separate enforced graph bound.

**P2 — Width robustness.** `Results::view` directly indexes an 18-element table. Verify that `register()` rejects `x18` and higher before projection, or use checked indexing and add a rejection test. The supplied files do not establish that invariant.

**Rust comparison.** Identical assembly’s positional advantage undermines attribution of short-input wins. Neither long workload establishes parity. Retain Rust pending randomized placement, fresh seeds, paired uncertainty and shipping-Rust comparisons.

To beat Rust, compute the second group’s local endpoint independently, then add `half` once on the critical path. Defer remaining prefix adjustments until acceptance. Preserve overflow checks, retry behavior, ownership guarantees and linked-word replay. Benchmark the extra additions against reduced dependency latency.
