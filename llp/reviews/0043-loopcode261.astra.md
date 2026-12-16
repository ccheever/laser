# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/loopcode261.txt, SHA-256 d14e2a2c8b01c3e90f0d0a1df69b5b1c3cf015a926f61fb2430450674e35fc04

**High — Retry success is too narrow.** `serialize_body` accepts a retry solely when `missing_bounds` clears. Reordering candidates can lose other certificates or declared invariants. Check diagnostic changes and replay the complete witness. Lean remains the acceptance boundary.

**Medium — Endpoint coverage is incomplete.** Retry detection handles mapped `Local` endpoints only. `SliceLen` and `ContainerLen` also require direct variable bounds. Test both after joins, alongside `MAX_PACK` exhaustion and mixed-width endpoints.

**Medium — Shared jump coverage is insufficient.** Corrupting a shared certificate does not establish that every incoming edge was checked. Construct two continues or breaks where the original certificate succeeds on the first edge and fails only on the second. Test nested fixed-point rollback and unsuccessful retry diagnostics too.

**Medium — Avoidable serialization cost.** `has_local_end` is computed before packing. Eligible functions clone the builder, hypotheses and octagon even when no retry occurs. Global bound insertion also adds unrelated proof obligations. Measure clone costs and retry frequency, then restrict candidate promotion to relevant cuts while retaining every edge check.

**Performance evidence is inconclusive.** The scan measurements lack clear pairing and uncertainty definitions. No equivalent optimized or shipping Rust runtime comparison is shown. Benchmark identical workloads, including integrated execution and memory. K could outperform Rust by eliminating independently certified bounds checks while preserving fallback checks wherever approval is absent.
