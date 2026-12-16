# LLP 0038, Batched font replies — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-Replies.kCJj8K/panel/replies.txt, SHA-256 4c0ed6d082483032ac7263a7ec0d06f03b4d759161217fc4daa2deae9358a828

## Recommendation — Revise

Keep the batched experiment and revise the LLP addition. K now makes meaningful validation, accounting and run-boundary decisions. The preliminary evidence also exposes substantial costs worth investigating before final measurement.

### Correctness and ownership

Credit accounting looks sound. Rust prepays one unit, K distinguishes reply validation from cell emission, and `ITEM_EMIT` resumes without charging twice. Output exhaustion stops before an unreported change. Oversized graphemes correctly distinguish inspected bytes from emitted cells, including clipped tails and scalar-width refusal.

Malformed ranges retain validation order. Maximum endpoints become rejecting sentinels. `project` nevertheless performs speculative lookups for later answers, including malformed interior endpoints. The supplied `Flow` methods tolerate these positions. Document that dependency explicitly. Add differential tests combining a valid prefix, descriptor exhaustion, a subsequent malformed answer and cancellation at every intervening checkpoint. Verify prefix contents and failure credit together.

Row lookahead preserves pending levels and unfinished spans across windows. The empty-row fault path appropriately lets an earlier refusal win. Script selection remains upstream. K splits on actual script IDs, preserves same-font reply boundaries and permits stitching across requests only when the complete font key and script agree. Establish that key equality exactly matches Rust `FontId` equality.

Rust owns replies and typed output throughout suspension. K retains numeric positions and receives temporary loans. This is credible ownership of run decisions, conditional on stable host data and correct ABI bindings. Lean’s 737 approved safety sites leave semantic equivalence, descriptor interpretation and native lowering open.

### Native performance

Five reversed pairs suggest a real optimization opportunity. The many-reply section improves 28.8% over prior K but still costs 22.6% more than fused Rust. Scheduled brackets costs 23.4% more than fused Rust. The future saves 32 bytes against prior K while exceeding optimized Rust by 88 bytes, alongside 896 bytes of declared scratch.

Prioritize three changes:

- Specialize singleton replies and avoid initializing unused scratch.
- Limit projection by remaining emission work. A long resumed answer can currently cause repeated lookups for unreachable successors.
- Scan arbitrary paid subranges with wide comparisons, continuing through the suffix in the same call. The current whole-slice condition misses common credit-limited and multi-answer cases.

Benchmark equivalent improvements in safe Rust. Preserve validation order, bounded work and checked publication. Complete the planned 18-pair comparisons under both link orders after revisions.

### Language goals

K’s explicit effects and loans aid inspection. Numeric phases, packed descriptors, repeated bounds guards and conversions make authoring harder than Rust’s typed loop. Investigate sub-RFCs for checked packed records, typed transitions and reusable range proofs.

Measure authoring independently through matched implementation and maintenance tasks. Measure clean and incremental compilation separately, including verification, bindings and linking. Cache unchanged function proofs and invalidate dependents by contract changes. Neither authoring nor compilation superiority follows from this port.
