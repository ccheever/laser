# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode334.txt, SHA-256 bff5e5462dfa25a6f12b1edc184a2142714ecdc5e7d1ae24753ec583b8905463

**No new correctness blocker identified.** Modular screening preserves necessary coefficient equality, and collisions still require exact comparison and checked replay. Lazy prefixes preserve enumeration, bound-attempt order and fallback evaluation. Extreme-coefficient panics predate this change.

One test weakness remains. On native64, `usize::MAX` produces zero weight, so the final fallback triple test cannot distinguish screening from universal collisions. Add the same oversized-goal case with variable zero and a nonzero weight.

The reported 153,747 matching queries, 132,193 identical bound attempts and byte-identical witnesses provide strong differential evidence. The workspace run remains incomplete.

The 89.2% CPU reduction compares two Rust compiler implementations. It establishes no K runtime advantage. The incremental prefix savings are convincing for CPU, while wall-time uncertainty remains substantial.

Next, benchmark bounded relevance collection that stops once 128 prioritized rows are selected, preserving original indices and ordering. For K runtime comparisons, measure equivalent optimized and shipping Rust workloads with paired uncertainty, memory costs and unchanged ownership guarantees.
