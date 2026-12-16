# LLP 0038, Explicit embedding levels — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the port, LLP 0038 addition, draft 0038.007 and first paired comparison. LLP 0038 records the subsequent revisions and rerun.
**Input:** Laser-Embedding.HcGIHW/panel/embedding.txt, SHA-256 d35686d24c3e27fb72f4258e61d6bb26870587dd26853c7d8c2bbd58797a6ef8

## Exact3 port — Keep experimental, defer adoption

The packed predecessor links, forward-only mate decoding, isolate anchors, override restoration, bracket truncation and sticky overflow agree with Exact3 on ordinary reachable states. I found one extreme discrepancy. Exact3’s untyped overflow counters default to `i32`. From base zero, 62 LREs reach level 124. Another 2³¹ LREs overflow Rust’s embedding counter. With wrapping arithmetic, PDF then pops a valid level while K consumes overflow. Checked Rust panics. This fits K’s scalar limit on sufficiently large 64-bit systems unless an upstream byte limit excludes it. Establish that limit or widen the oracle counters deliberately.

Verify that every bracket recognized by Exact3 has original class ON. Packing assumes this invariant.

Scratch remains future-owned and calls appear synchronous. The packet omits generated wrappers and `sequence_room`, limiting independent verification of borrowing and charge boundaries. Total credits reconcile, but moving one initialization pass into final scatter changes cancellation timing. Measure maximum poll duration.

## Research — Revise

The section wins 11/12 against shipping and prior Rust, yet every aligned and ABI comparison remains open. The evidence supports the representation and batching improvements. It establishes no K-specific speed advantage. Default-layout unmatched is 11.2% slower than aligned Rust. Investigate that discrepancy across layouts.

Shipping public resolution regresses on eight workloads, scheduled on six and preparation on five. Prior isolates this port’s incremental effect. Full-layout gains against shipping cannot be attributed to embedding. The future grows 384 bytes over prior despite heap savings.

Add an independently optimized Rust implementation free to specialize valid states, alongside the guarded controls. Account for omitted ABI pointer validation. Profile generated branches, repeated stack checks and memory traffic. Propagate verified bounds through helpers, specialize emission-disabled loops and trial direct consumption of packed levels during run construction. Preserve ABI validation, bounded work and allocation guarantees. Require affirmative paired parity per primary workload.

## RFC 0038.007 — Revise

Keep conditional chains and named arguments. Repeated proof helpers, numeric masks and overlapping field meanings complicate maintenance. The missing LSR0108 diagnostics justify an additive JSON channel.

`origin` inherits preceding rows across generated gaps. Use checked row extents for JSON, explicitly classify synthetic spans as `generated-beam`, and preserve legacy text. Define handling for owner expansions, multiline spans and zero-width boundaries. Preserve diagnostic order, multiplicity, hints and verdicts.

## Highest-value tests

- Exercise return-slot overlap against every borrowed region, including partial overlaps and adjacent valid buffers.
- Compare every restart suffix against Exact3, including mixed canonical brackets, overflow and nested overrides.
- Cancel integrated resolution at every suspension and observe publication. The current cancellation test checks immutable input only.
- Test generated gaps between mapped statements, UTF-8 offsets, duplicate naming errors and empty diagnostic arrays with failed verdicts.
