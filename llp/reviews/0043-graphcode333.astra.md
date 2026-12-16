# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode333.txt, SHA-256 445c9258278ba0226d0329baf1fd08e4f29efaa724ea33bba507407de6b62028

**Correctness.** I found no new certificate soundness defect. Wrapping signatures are additive, collisions still require exact comparison and checked replay, and `LazyCell` preserves bound-search priority, enumeration and prefix reuse.

**Fallback coverage is incomplete.** The extreme-coefficient test returns on the first ordinary pair. The `-3 * limit` goal itself disables screening, so that assertion never exercises the filtered boundary. Add a screened triple using `(limit, 1)` and `(-limit, -2)` as coefficient/RHS rows with goal `(limit, 0)`. Compare fallback against frozen Rust on a repeated `limit + 1` coefficient that overflows only during triple construction, including debug panic behavior and release results. Confirm the workspace supports `LazyCell`.

**Performance evidence remains incomplete.** Seven pairs with 15.5% combined savings do not establish seven individual wins, the isolated query threshold, or full-sweep gains against `b72099719`. Report per-workload paired changes, uncertainty, check versus verify costs, fallback frequency, collision rates and peak RSS.

**K opportunity.** Use bounded, ownership-checked scratch storage for relevance indices and signatures. Stop relevance collection once 128 prioritized entries are selected. Compare sorted sparse coefficient streams directly for surviving candidates, avoiding temporary tree clones while preserving cancellation, RHS association and independent replay. Benchmark equivalent optimized Rust implementing these changes alongside shipping Rust.

No ratification.
