# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/alienideas66.txt, SHA-256 6292068abf8596a092083aceb1cc702002e6edb4894274318335393d0ad40642

## Proposed sub-RFC — Checked spans across control flow

**Implement a small, reusable vocabulary of relational extent facts.** K should be able to establish how much of a particular view remains accessible as a cursor advances or retreats. Let ordinary portable K and explicitly placed code consume the same evidence. Keep register choices, instruction selection and placement under author control.

### Ranked directions

1. **Counted traversal evidence.** Establish that a remaining count justifies the next access and that each iteration preserves the relation. Support equal-length views, grouped elements, nonzero origins and both traversal directions. Require arithmetic and narrowing to preserve the bounds.
2. **Caller-inclusive cost accounting.** Identify transfers, spills, repeated address calculations and surviving checks across a selected boundary. Weight them by observed execution counts. Use this to decide whether an inner call deserves to exist.
3. **Versioned content evidence.** Distinguish stable extent from mutable contents. Reject stale value claims after overlapping edits while preserving valid extent claims.
4. **Checked evidence transfer across calls.** Pursue only where a measured boundary must remain. Defer private workers and cloning.

### Strongest first experiment

Start with `initial`. Its three equal-length columns and 27,764 iterations expose a useful limitation of the existing nonempty analysis. Require static justification of all three loads on every iteration, including the backedge. Then apply the same rules to the reverse grouped accesses in `sweep`.

The experiment fails if it requires algorithm-specific knowledge, accepts a mismatched stride, unchecked wrap, missing predecessor justification or invalid cursor origin, or cannot explain an outstanding obligation. Freeze the rules before testing an undisclosed third routine. Keep indexed descriptor reads open wherever the available evidence is insufficient.

**Separate proof success from speed success.** First try expressing the entire traversal in ordinary K with one enclosing region. Test whether carrying cursors and live values across successive runs eliminates enough setup and register traffic to beat Rust. The capacity comparison executes only 1,040 times and never branches on these workloads. Its removal is a weak primary performance hypothesis.

### Challenge the baseline

Identical leaf instructions isolate neither caller cost nor compiler quality. Give optimized safe Rust equivalent fusion, validation reuse, layout and target features. Retain unchanged shipping Rust separately. Measure paired section and integrated times, preparation, code size and memory across varied layouts. Require convincing parity on each primary workload before adoption.

The simplest winning result may be ordinary K with better evidence and no inner boundary.
