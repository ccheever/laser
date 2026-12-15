# LLP 0036 grapheme boundaries — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon, no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the grapheme research, RFCs, comparison and source excerpts. Dispositions are in LLP 0036.
**Input:** Laser-Text.d2IiQh/panel/graphemes.txt, SHA-256 ca026a6c8a6417b1eaa2727bb32421d46f0874cc12595d9f46b1164c341a2914

**Verdict:** **Revise** LLP 0036’s benchmark controls before further optimization; **proceed** with RFC 0036.000.

**Rust comparison:** The controls confound variables. Shipping Rust has an `is_ascii()` fast path plus async checkpointing; same-table Rust exploits `&str::char_indices()`, skipping UTF-8 validation while K decodes raw `Slice[u8]`. To isolate K’s compiler and check overhead from decoding work, add a UTF-8-validating `&[u8]` Rust control and give both an ASCII fast path.

**Safety, ownership & correctness:** Differential testing is thorough, and caller-owned `edit` scratch discarded on failure is ownership-clean. However, `no_alloc` only covers K’s body while shifting worst-case allocation to Rust, Lean approved just 21/32 sites, and `table` is unauthenticated: bounds checks preserve memory safety, but corrupted property bits silently fall through to `true`.

**Syntax & ergonomics:** Named-argument punning (`advance(s:, flags:)`) reads cleanly, but hand-rolled UTF-8 decoding, integer-encoded classes (`const CONTROL: u32 = 0`, `indic == 2`), magic offsets (`4352`), and `as_u32`/`as_u64` casts are far more error-prone than Rust’s enums, `match`, and iterators.

**Speedups preserving checks:** Adding an ASCII fast path and inlining private helpers (`decode`, `property`, `advance`) should recover much of the gap without weakening checks. Still, mandatory UTF-8 re-validation, `fuel`, and 11 remaining check sites will likely keep K slower than `&str` Rust unless K adds a validated-UTF-8 type or better check elimination.

**Hidden costs:** Over-allocating `text.len() + 1` `u64`s (per byte, not scalar) raised peak live memory 2.1–2.5× on `mixed` (32KB→80KB) and `marks` (32KB→69KB). Keeping Exact3’s async path also duplicates table data (+33KB static table and binary growth).

**TypeScript direction:** Concatenating a 33KB table and UTF-8 into one `Uint8Array` frame for `count` is a workaround for the single-view ABI that forces extra copies. Practical script interop needs multiple borrowed parameters or module-owned static/ROM tables.

**RFC 0036.000 coherence:** Restricting the script bridge to `pub` while preserving non-`pub @export_abi` for native libraries is **coherent**. It prevents duplicating the scan across modules without adding grammar, and because bridged kernels must be closed modules, overloading `pub` avoids module-graph conflict while preserving whole-module verification. One minor asymmetry to document: `standalone`’s `select_entry` still accepts `f.is_pub || f.export_abi`, unlike the new bridge rule.
