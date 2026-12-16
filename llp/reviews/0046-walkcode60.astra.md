# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/walkcode60.txt, SHA-256 8e08237498a903baf5153fc6bad9b8db2cd85096981bd7381f296e1c695b767b

1. **High — Graph construction can panic.** `walk_graph.rs::prepare` unwraps offset conversions and checks the final edge offset after appending handlers. Oversized inputs can abort analysis before K returns its invalid-input sentinel. Make construction fallible, check capacity before growth, and retain shipping Rust for unrepresentable graphs. Test arithmetic boundaries without allocating enormous graphs.

2. **High — The optimized Rust comparison lacks matched schedules.** Rust carries fallthrough through joins and handlers. K restricts carrying to single-successor, handler-free rows. Rust scans scratch and uses separately while K fuses them. Add matched variants, including prepared carried Rust and Rust with the exact block’s branch structure. Compare against the fastest safe Rust implementation and shipping Rust independently.

3. **High — Linked guard and ownership evidence is incomplete.** `inspect` counts branches and frame references without establishing guard dominance, identifying spills or checking Rust code generation. Verify all three four-word guards before loads, exercise independently truncated views, and check exclusive-borrow enforcement and scratch invalidation. `replay` removes allocation certification and cannot establish equivalent guarantees.

4. **Medium — Memory instrumentation understates scope.** The Rust allocator misses foreign allocations and stack usage. Scratch allocation precedes measurement, and default reallocation changes peak behavior. Report persistent graph and scratch bytes, frame sizes, allocator peaks and integrated process peaks separately. Retain every comparison’s measurements.

5. **Medium — Timing controls need strengthening.** Reversing `--extern` arguments does not establish changed machine-code placement under fat LTO. Record linked addresses and verify distinct layouts. Interleave executable orders, retain pair direction, and evaluate unrounded confidence bounds. Earlier snapshot agreement provides no timing evidence for this revision.

6. **Medium — Projection and boundary tests need isolation.** The ADD mutation also invalidates a directly returned lane. Exercise an unprojectable operand feeding only EOR, independently on both sides. Test reserved maximum budget and malformed graph lengths with matching column lengths.

7. **Optimization opportunity —** Specialize the first sweep for validated empty scratch. Accumulate incoming OR while computing rows and omit old-after loads and the uses pre-scan. Process handlers once per four-word row. Give Rust both optimizations and preserve checked indexing.
