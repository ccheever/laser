# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode354.txt, SHA-256 d3e9843e1ebfde066a6acbd81a5c0b17970c92894cf58d3b22d92ed7ab0f9a20

**Defects & Validation Gaps**
1. **Name collisions**: `results` deduplicates by `RecordId`, not `r.name`. Distinct records sharing a name (e.g., across imports) or colliding with `module.sums` will emit duplicate Rust/C definitions.
2. **Unchecked mapped fields**: The RFC forbids duplicate labels after mapping, but `check_result` never checks `rust_field`/`c_field` collisions.
3. **Incomplete private/generated exclusion**: `message(id).is_none()` only filters *this* owner’s messages; compiler-generated or another owner’s `Copy` scalar records can pass `check_result`.
4. **Inconsistent inlining**: Read-only `&self` wrappers omit `#[inline]` on the out-pointer path (unlike the packed scalar path).

**Unnecessary Costs & Faster K**
- **Dead zero-init**: `let mut value = {raw}::default()` zero-fills on every call. Because C writes initialized fields before returning `0`, `MaybeUninit` + `assume_init()` after `status(...)?` preserves soundness and `bool` invariants without dead stores.
- **Stack out-pointer**: Returning small records (≤8–16B) in registers—or packing ≤4B records with status—avoids stack spills.
- **Rust comparison**: Comparing K-over-C-FFI against inlined native Rust conflates ABI boundary cost with K’s model. Benchmark against `extern "C"` poison-checked Rust, and use cross-language ThinLTO or batched reads to preserve guarantees while matching speed.
