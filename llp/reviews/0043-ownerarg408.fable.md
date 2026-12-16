# LLP 0043, Keeping K simple at application scale — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/ownerarg408.txt, SHA-256 be93115f27ee32b808b4df2ed2df7046a75770afc0fc3938c0e7d3907b522e6d

**Independent review of LLP 0043.040 (no ratification position)**

**Relevance.** Demand is one owner: 343 lines, zero after a split that already builds. `GcBreakPage` splits by choice, and the prior round found no input cost. This is ergonomics, not coverage.

**Rust comparison.** 343 lines measures size, not speed. Optimized Rust passes an 8-byte struct in registers and inlines `get` into its caller. K crosses a C boundary with session, poison and closed checks. Compare whole protocols, with and without cross-language inlining. A Rust struct doesn't stop `new(generation, slot)`; neither does a record at the Wasm host.

**Faster K, same guarantees.**
- Pack `CoreSlotId` into one u64: every bit pattern is valid, so no pointer, offset or validity rules.
- `insert` and `remove` look up the directory twice; carry the index from one lookup.
- Return status, `present` and value in two registers natively instead of through `out`.
- Batch ids through existing slices to amortize per-call checks.

**Gaps.** No timings. The 7,885 bytes has no baseline. Residual checks on the column are unmeasured.

**Boundaries.** The stale-generation falsifier needs the split's baseline, since swapped scalars already pass there. Bound arity and fix field order in the manifest.
