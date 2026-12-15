# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode249.txt, SHA-256 9eafd45f68291975480f21e2243170085974bdf139e92e278414e3ee2b74ba39

**High — Missing descriptors bypass validation.** `shared_records::check` skips interfaces with `native_slots == None`, while `seed_imports` explicitly accepts that case. A malformed native function interface can therefore evade structural comparison. Require descriptors for every imported K record or record-bearing signature. Add a missing-table case to the stale-interface test.

**High — Nested header guards are bypassed.** Both C emission paths exclude records in `nested` from `shared_guard` and typedef protection. Repeated declarations taking that branch can produce conflicting anonymous typedefs even for identical providers. Test compatible headers in both orders and incompatible same-size schemas. Apply origin and schema checks consistently.

**Medium — Private bool coverage is incomplete.** A standalone private record without views or nesting misses the new bool assertions. The private-control test computes interface bytes without compiling or exercising the ABI. Emit assertions wherever bool fields are defined and run the private round trip.

**Performance — Rust parity remains unmeasured.** The Rust caller exercises K through FFI without an equivalent optimized Rust implementation. Compare paired native workloads with identical layouts, checks and call boundaries. K could eliminate redundant aggregate copies through destination forwarding when ownership and alias analysis permit. Cache Pilot’s validated slot mappings while retaining per-occurrence tag and scalar checks.
