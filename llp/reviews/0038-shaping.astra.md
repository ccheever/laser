# LLP 0038, Shaping run boundaries — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-ShapingRuns.zTaJyt/panel/shaping.txt, SHA-256 bb19bd7a3ae18e860e8dfea6aaca374e5cd0d4d0e5a0efcb21de1299501055e0

**Revise. Retain the experiment in LLP 0038 and defer adoption.** The port demonstrates a useful bounded compaction pattern, but refusal ordering remains unresolved and the survey shows substantial regressions against direct Rust.

### Authoring, syntax and correctness

The K loop is compact and readable. `edit`, the explicit effects and the returned carry make mutation and continuation easy to inspect. Most authoring difficulty lies in the Rust adapter and duplicated bit conventions. Name the masks and document the encoding in one place. No language change is warranted.

The central invariant is `count <= i` before each iteration, so writes cannot overwrite unread input. The carry correctly handles inherited levels and isolation across windows. Adjacent metric comparison is sound given the stated equality properties, including NaN. The six passing suites, matching dumps and differential tests provide substantial evidence. The module-wide Lean figures establish narrower safety properties and should remain clearly distinguished from semantic verification.

### Ownership, refusal and scheduling

The exclusive loan ends before suspension. Retaining owned starts across shaping calls is reasonable. The sentinel safely rejects partially compacted rows because the host checks success before consumption.

The more serious issue is speculative host indexing. Even a single-cell window can access a style that shipping Rust skips because a special cell or level change already establishes a boundary.

Use checked lookahead. On encountering a missing style or level, stop packing and switch to a scalar compatibility path from the earliest unreturned run, retaining its effective head level and credit for already charged cells. Reproduce shipping’s short-circuit predicate and head-access order. Never manufacture a boundary at the fault. Test an earlier refusing shaper followed by malformed data, including a fault exactly at a special-cell boundary.

The charge tests support bounded scanning and cancellation. Add integrated traces of fallback calls, refusals and suspension points. Equal total charges do not establish equal responsiveness.

### Performance and revisions

Against fused Rust, K’s section median improves 21.4% on overflow but regresses 86.5% on short labels, 38.9% on brackets and 57.5% on alternating directions. The latter persists at 10.7% scheduled. Aligned Rust tracks K closely. Shipping comparisons conflate allocation removal and earlier ports with K execution.

Sweep shorter windows, measuring call overhead alongside the 536-byte future premium over fused Rust. Cache metric reflexivity per encountered style before skipping identical-index comparisons. Give fused Rust both applicable optimizations and a monotonic split cursor.

K’s strongest opportunity is reducing packing and output traffic through narrower rows and certified blockwise boundary masks, especially for dense starts. Preserve validation, bounded work and exclusive ownership. Run the planned two-link study and require demonstrated parity across primary workloads and integrated costs. Keep Rust wherever comparisons remain unresolved.
