# LLP 0038, Returning to paragraph bytes — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the first output port and its measurements. LLP 0038 records the revisions and reruns.
**Input:** Laser-Line-Output.hFu0Lf/panel/output.txt, SHA-256 1a67ddbf2ec37add1c7601b4f3d2624cc0d26ab16deeea4dae04a1f47a286aad

**Verdict — revise and retain as an experiment.** Proceed to the next section after the local correctness and ownership checks. Preserve these pre-optimization measurements as the baseline. No language sub-RFC or adoption is justified yet.

1. **Correctness and proof scope — required.** `ensures result==offsets.len` proves the returned count, not that any slot was processed. A no-op returning the length satisfies it. Correct that claim and add this mutation to the suite. Similarly, terminal range certification permits the wrong action. The differential tests provide valuable semantic evidence, including the repaired single-scalar wrapper cases. Exercise the oversized Rust fallback through an injectable small ABI limit, covering rows and dense indices independently. Synthetic wide endpoints currently bypass that adapter.

2. **Ownership and scheduling — required.** The first potentially suspending charge followed by a bounded uninterrupted suffix looks sound. The cancellation comparisons are strong evidence. Correct the comment claiming no slice survives suspension. Rust’s `remaining` mutable slice does survive, while the K loan and scratch storage end synchronously. Document that distinction and the generated ABI’s non-retention guarantee. For future cross-record batching, preserve empty-record charges, publish every completed prefix before suspension and rerun every seed and cancellation comparison.

3. **Rust controls and measurement — required reporting repair.** Compact output loses 75.3% and 73.5% to aligned Rust across layouts. Indexed wins against shipping while losing 58.4% and 55.8% to aligned Rust. Keep both controls. `wire` changes search implementation and inlining alongside the language boundary, so its delta cannot isolate ABI cost. The 18 paired observations share six process groups. Supply the promised group medians, absent from `blocks.py`, and use independent process-level replication for adoption. Integrated job ties remain unresolved.

4. **Performance, memory and syntax — later trials.** Try a length-dependent fixed-trip partition search with guarded accesses, then batch churn’s 448 offsets across fewer than 225 calls. Profile hidden-only paint separately, since its roughly 43% line regression occurs without offset loans. K and aligned have identical measured allocation costs. The output future grows 32 bytes versus shipping, and the 256-byte scratch array’s stack cost remains unmeasured. Measure stack high water before claiming memory parity. The widened wrapping midpoint is mathematically safe but obscures intent. Add a checker regression for ordinary midpoint arithmetic before extending syntax or introducing native-width borrowed slices.

Retain Rust until every primary use establishes reproducible parity or better against both optimized equivalent and shipping Rust.
