# LLP 0049.017.010.001, Typed edit equations — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/typedcheck175.txt, SHA-256 f4ec78c7aaa966d8d46020d63caddea6dad896ca4a04df2229757130479d7579

**Substantive correctness concerns & fixes:**
1. **Disjoint `Bytes`/`Heap` model:** `EditProduct.lean` separates `Bytes` and `Heap`, so out-of-bounds word stores can never corrupt byte views in Lean even without `separate`. *Fix:* Project both from one unified memory so `separate` is semantically load-bearing, not just a side condition in `preserve`.
2. **Unscoped ROM bindings:** `body.rs` records `S::Let` ROMs in a flat `BTreeMap`; branch-local bindings or reused `LocalId`s could misbind reads. *Fix:* Require top-level ROM `Let`s or scope `tables` per block.
3. **Shift masking:** `shl`/`K.shr` mask `y % 32`, silently erasing shift-count traps if native codegen diverges from `eval_pure.rs`. *Fix:* Add a pilot+native control for `y >= 32`, or trap on `y >= 32` in Lean.
4. **Callee event erasure:** `invoke` discards `o.events`, hiding callee store histories from callers. *Fix:* Keep explicitly frame-local or append `o.events`.

**Rust comparison challenge:**
`advancing_last`'s gain over `decode_pcs`+`last_pc` is algorithmic (fusing, `min` bound, 256-byte `WIDTHS`). Against matching Rust `limited`/`limit_abi`, K `advancing_last` remains 9–14% slower across all four workloads (`1.092–1.141x`), confirming Rust should stay in production.
