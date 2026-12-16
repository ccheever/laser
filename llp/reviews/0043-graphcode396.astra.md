# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode396.txt, SHA-256 814e811418362025548620c4681c5a8e09620df2a0c99225d4a39c92240eb434

**Correctness and ownership blockers**

- `View::borrow` checks alignment, nullness and size. Its safety still depends on every C producer preserving initialization, allocation identity and immobility across callbacks. The packet lacks the producer audit. `fresh()` exercises only an empty arena. Add a populated arena, overlapping subviews and nested calls that allocate while the outer loan remains live.
- The native tests omit malformed hook descriptors and an oversized second entry argument. Require status 2, unchanged output and zero provider calls. Exercise the byte-size limit on 32-bit native builds.
- `worker` converts descriptor overflow into a panic. Shipping Rust accepts slices longer than `u32::MAX` on 64-bit systems. Preserve the shipping path for oversized inputs or establish an enforceable workload bound.
- Negative checks mostly accept any diagnostic. Assert the intended effect and ownership failures so unrelated parse errors cannot satisfy them.

**Performance**

The provisional late-filter `2/1` reports +1.64%, although 991.98 versus 758.16 ns suggests roughly +31%. Verify column mapping and paired calculations against raw rounds.

Batching delegates the loop to Rust. Brotli likewise measures the same encoder. Neither establishes K parity. The fueled K predicate trails inline Rust by roughly 63% on long scans.

Inspect generated code for redundant bounds checks. Hoist invariant checks and specialize pure equality scans with bounded vector loads, preserving exact fuel consumption and first-hit behavior. Measure integrated traversal, speculative visits and memory before adoption.
