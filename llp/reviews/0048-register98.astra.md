# LLP 0048, Language design — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/register98.txt, SHA-256 2b2ce471451737eba11f40fe6010ec23bc5abe26ea4dddb4179de0a5d656d03e

**0048.004 — Register programs**

The contiguous expansion rule limits scheduling freedom. Two independent `narrow` invocations cannot interleave their reversals and dependent arithmetic to hide latency. Test a second formulation allowing authors to compose named stages with explicit intermediate values. Require the checker to recover dependencies and reject interleavings that overwrite live intermediates.

Specify whether `edit` must actually write. Reject an `out` initialized only through a nested high-half preserving write. Test exponential expansion through repeated earlier definitions, including unused definitions. Bound validation work as well as emitted words.

Require extraction and reinsertion at multiple register assignments, unchanged machine words for unchanged schedules, and diagnostics identifying both definition and invocation.

This establishes checked **inlining**. A real call needs independently checked entry and return relations, link-register protection across nested calls, caller-private state, stack discipline, every exit and cumulative work accounting. Measure duplicated text against callable code separately.

**0048.005 — Lane operations**

The proposed families improve instruction coverage. Authors still cannot introduce an independently checked operation without compiler changes. Test reusable permutation and arithmetic descriptions against a fixed, trusted architectural vocabulary. Require another author to implement an unrelated algorithm after freezing.

Exhaust all 8-bit operand pairs. Include unsigned `0−1` yielding 255 after halving, signed extrema, destructive aliases, D upper-half clearing and valid encodings with reversed subtraction operands. Connect decoded lane semantics to the arithmetic lemma and scalar tail.

**Rust comparison**

Packed Rust already demonstrates the algorithmic improvement. Matching its instruction sequence establishes little competitive advantage. Try interleaving independent packed vectors, paired transfers and specialized short tails. Give tuned Rust identical opportunities, including inlining into a real consumer.

Measure shipping Rust separately, which remains absent here. Match validation, disjointness, failure behavior and allocation guarantees. Include admission, streaming, code size and peak memory. Require paired upper 95% ratios at most one across every primary workload and placement, with additional independent builds to challenge placement sensitivity. Keep exploratory schedules separate from frozen comparisons.
