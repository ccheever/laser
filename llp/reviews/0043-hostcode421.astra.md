# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/hostcode421.txt, SHA-256 cf77606ced62001a87957317f51ad834f8c2d1c55bc8af17b6514d4891ffcd07

**Remaining release blockers**

None identified for the experimental compiler feature from the supplied packet.

**Changes since .420**

- Graph shadowing and target-specific signature failures now retain operation declaration lines. Standalone diagnostics remain unchanged.
- The redirected diamond correctly fails before emission because K requires explicit leaf imports. Both previous outputs survive. The fixed-entry field-type mutation independently demonstrates stale-binding rejection on native and Wasm.
- The ordinary IR comparison, 512-helper graph, owner artifacts and proof counts, and normalized native and Wasm comparisons address the outstanding regression gates.

**Nonblocking test improvement**

Add the missing direct-leaf import case to `host_records.rs`, asserting `LSR0203` and preservation of previous outputs on both targets.

**Rust comparison**

The host reader remains 2.0–2.7% slower than shipping Rust. Zero pending replies limit conclusions about polling workloads. Compare against optimized Rust with equivalent callback and error semantics. Investigate scalar replacement of nonescaping records, local wrapper inlining, and redundant state-transfer elimination while preserving ownership, trap order, callback visibility and early stopping. Driver adoption remains unsupported.
