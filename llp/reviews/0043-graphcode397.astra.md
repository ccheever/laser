# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode397.txt, SHA-256 4d83cc0b185c0c30635b127f74d115b529428f1f6153546180f28dd59a61c2e8

**Timing provenance blocks performance conclusions.** If the resource report covers this run, the eight Brotli medians alone require at least 0.88 CPU seconds. Each column has 36 samples, so at least 18 meet or exceed its median. The report shows 0.51 seconds including system time. Identify the measured process, verify the clock, and retain raw paired rounds and memory by variant.

**Ownership evidence is incomplete.** Both recursive `filled` calls write 37 throughout. Reusing the outer arena could pass. Keep both loans live, assert disjoint ranges and use distinct contents. Add rejection tests for growth and moves while a derived arena window remains live. Run the 32-bit size guard.

**Boolean equality misses observable effects.** Record predicate order and counts, inject failures before and after a hit, and verify Brotli error propagation and raw-only skips. Tree timings exercise only misses.

**Keep Rust.** At capacities 32 and 1024, K trails counted Rust by 39–48% despite beating shipping. Batch runs Rust’s loop and still trails inline Rust. Compression and parallel intervals allow regressions. Compare traversal alone to isolate the crossing costs. Try hoisting proven redundant bounds checks and unrolling pure equality scans while retaining fuel, trap order and callback sequencing.
