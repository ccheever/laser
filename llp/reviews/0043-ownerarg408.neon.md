# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/ownerarg408.txt, SHA-256 be93115f27ee32b808b4df2ed2df7046a75770afc0fc3938c0e7d3907b522e6d

Demand is thin: only one of 21 mapped owners (`CorePagedColumn`, 343 lines) hits the plain-record input refusal, and splitting `CoreSlotId` removes it completely while `GcBreakPage` already passes scalars. Widening the ABI now risks premature complexity.

The proposed boundaries leave gaps. Passing records via Wasm exchange offsets adds span, alignment, aliasing, padding, and bool/u8 validation on every call. Register-level scalar expansion avoids exchange memory and disjointness checks, but needs strict arity caps, deterministic field ordering, and proof that `LayoutKind::Default` cannot drift from `ReprC` or leak private owner messages.

The Rust comparison is also misframed: replaying single-row calls measures FFI marshaling and per-call session/poison checks rather than column speed, and `CorePagedColumn` currently wastes work (`remove` calls `core_pages_get` twice; `ensure` pushes cells one by one; `CoreColumnCell` carries padding).

To beat Rust while preserving generation, route, and poisoning guarantees, K should pack small value inputs into registers (e.g., two `u32`s in one `u64`), fuse double lookups and page growth, adopt compact/SoA cell storage, and benchmark batched protocols—separating ABI cost from algorithmic cost—before deciding.
