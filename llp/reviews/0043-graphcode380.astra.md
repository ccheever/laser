# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode380.txt, SHA-256 2908afcebed121901c7bbd0aa1c49596fbf6eaf2636fe91a4e6115b376f34969

**Findings**

- **Syntax:** `S.V: return 0` bypasses `Choices::pattern` even for grouped payloads. IR catches the arity error later, losing the promised source-level missing-field diagnostic.
- **IR:** `S.V(a: move x, b: y)` in declaration order receives advice to use declaration order for ownership transfers. That cannot fix the error. Give grouped variants a mode-specific diagnostic.
- **IR robustness:** Duplicate declaration names collapse in `slots`. Inject `V(a: u32, a: u32)` and supply `a: 1`. The completion `expect` can panic. Compact syntax rejects this, but IR should defend its invariant.
- **Codegen:** No demonstrated regression. Test `V(switch: u8, wide: u64, flag: bool)` with `wide = 2^63+1` across native, Wasm and Pilot. Inspect alignment and active-field reads.
- **Verification:** Analysis joins actual arms while serialization includes an opaque alternative. Test every arm assigning `d = 1` before `1/d`, then compare proof residuals. Repeat through `continue` with a zero divisor and exhausted slots.
- **Observability:** No witness, cache or runtime evidence accompanies the patch.

**Performance:** Parity is unsupported. Pair optimized Rust and K on equivalent checked workloads, recording uncertainty and memory. Scalar-replace nonescaping sums and eliminate redundant captures only when evaluation order, traps and edits remain observable.
