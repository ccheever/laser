# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/aliendraft66.txt, SHA-256 e32c75a3551978261673976bee01a8756005ab796b9896d63dd50d7eabb22aa9

**Not ratifying. Keep the evidence half; the cost half is mis-aimed.**

**Fundamental flaws**

1. **Cost is counted where the gap cannot be.** The graph is word-identical to the hand loop Rust calls, so the 17–20% sits outside it. Capacity instructions are 2,080 of 285,356 (0.7%). Adapter moves, spills and external validations, the only candidates, stay "unknown".
2. **Every proof roots in the unproved adapter.** Backward `available = offset` needs `offset ≤ extent`. That and `0 ≤ lo ≤ hi`, per view, come from `at(view,hi)`, not from any instruction. Report them as named premises, status *conditional*, never *proved*.
3. **Replay falsifies; it does not validate.** Inference and checking share machinery, and the guarded arms (`b.hs`, `cbz`, `b.ne invalid`) have zero corpus visits.

**Dangerous assumptions**

- The rules are shaped by nine known sites. One author-chosen holdout is no generality gate.
- The W comparison equates truncated lengths, which is sound only as `count ≤ each len`.

**Simpler**

Use one linear inequality per cursor per program point over offset, count and extent, substituted along each edge. A small separate checker validates the emitted certificate. That subsumes the forward, backward, updated-cursor and guarded-index rules. Treat entry as an ordinary edge: its premise list is its per-call cost list (1,095 calls, mean 14 rows).

**Rust**

"Rust plus trusted assembly" carries weaker guarantees, and unsplit K, the real incumbent, is outside the query. Run it on ordinary K first. Hypotheses to measure against fused safe Rust:

- **Two cursors, one loan:** `incoming` is stored through a cursor and read at a data-dependent index. Safe Rust cannot hold both borrows, so it indexes both or uses `Cell`. That is likely 15,327 store checks plus 1,040, against K's 1,040.
- **Extent once per solve:** extent is immutable per loan. Validate lengths once per solve (113) with explicit reborrow inheritance, not 1,095 times. Rust gets this only when LLVM inlines.
- **Fusion:** fuse discovery with the sweep, dropping twelve bound locations per call.

**Keep:** separate obligations, no self-justifying backedge, zero-visit reporting, mutations, guard retention.

**Revise:** premise status, certificate checker, entry-edge cost, reborrow inheritance, outsider-written holdouts.

**Withdraw:** in-graph instruction counts as cost evidence; site counts as acceptance criteria.
