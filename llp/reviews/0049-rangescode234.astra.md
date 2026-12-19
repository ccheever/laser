# LLP 0049.017.012.002, Consecutive ranges in one entry — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/rangescode234.txt, SHA-256 96af72a7124c0dfbb7a25337ed8efdf68cab73e2710f85764017442b1e2dfc5a

**Advisory verdict — hold adoption.** Keep Rust in production.

**Blockers**

- `Entry::uses_ranges()` requires an explicit ordinal. Reduce `traverse` to one loop returning `Results`. Compare an omitted ordinal with `range 1`. The former fails the record ABI gate despite the specified default. Make dispatch consistent or document the restriction.
- `equivalent` establishes equality against generated `words`. The packet supplies no connection to linked instruction bytes. Replace the linked reset `mov w4,w5` with `mov w4,w4` after proof generation. Require artifact verification to reject it.
- `ranges::program` takes record literal fields in IR iteration order. Demonstrate that reversed named initializers normalize to ABI order before translation. Otherwise the proof can certify the wrong correspondence.

**Regression tests**

- `[1,1]` must produce cells `[1,3]` and `(position,score)=(3,6)`.
- Reject omitted carries, shadowed bindings, stale samples or flags, reader stores, swapped outputs, skipped ranges and zero-progress cycles.
- Exercise three empty passes, vector thresholds ±1, maximum u32 symbolic extent, and statement, expansion and replay budget boundaries. Ordinal 256 cannot fit alongside the mandatory return.
- Recheck legacy scalar and multi-label proofs.

The continuation, full-extent restart and decreasing phase argument look coherent on inspection. Kernel execution remains unverified.

**Performance**

No shipping comparison or parity evidence is supplied. Benchmark matched optimized and inline Rust with randomized paired measurements, uncertainty and memory costs. Try swapping index/count register roles, branchless scoring and independent SIMD accumulators while preserving ordered effects and ownership.
