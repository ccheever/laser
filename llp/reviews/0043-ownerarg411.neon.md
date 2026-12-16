# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/ownerarg411.txt, SHA-256 b8772b4f8f2b713b6ec3f26d46ebf47cb69dcb1af5c0c8270300be91ecec3832

**Assessment:** The revised gate is sound: one real refusal (343 lines) cannot justify a new public ABI, schema version, or export prefix. Measuring an external Rust adapter first, prototyping scalar grouping strictly in isolation, and defaulting to withdrawal plus an actionable compiler diagnostic (naming method, argument, type, and splittable scalar fields) is the right outcome. Tighten the stopping rule: require multiple independent refusals rather than subjective K-edit savings, and never promote prototype ABI changes.

**Comparison & correctness gaps:**
- Benchmarking shipping `PagedColumn` (`&self`, register `Option<&u64>`) against K's owner FFI (`&mut self`, session/poison checks, out-pointer) conflates boundary overhead with algorithm cost; isolate both.
- The 2,064-op trace grows `directory` upfront (`SLOT_LIMIT-1`) then hammers `slot%138` (3 L1-hot pages), masking sparse paging and leaving `core_pages_discard_page` unexercised.
- Wasm still loses field-order type safety across the host boundary.

**Safe K speedups:**
- Reuse the checked cell index in `insert` and `remove`, eliminating duplicate `core_pages_get` lookups.
- Reorder `CoreColumnCell` (`generation`, `present`, `value`) from 24 to 16 bytes, cutting cell bandwidth 33%.
- Use `MaybeUninit` in Rust out-pointer wrappers instead of `Default` zero-initialization.
