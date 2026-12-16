# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/ownerdiag412.txt, SHA-256 6ca611edaa9e9b2b900d7d22777f51b0476cf36f68c6dc12263197213d96590b

**Construction rights & compatibility:** `emit_storage` guards the hint with `message(id).is_none()` and `check_result`; uppercase-start checks implicitly exclude `__ko`-prefixed owner messages, and Wasm rejects private messages earlier. Existing errors stay intact with no ABI, syntax, or schema changes.

**Accuracy, tests & blockers:** No hard blockers, though `check_result` lacks an arity cap, suggesting unwieldy splits for large records (risking Wasm parameter limits), and suppresses hints for valid records matching reserved host names (`Option`, `Error`). Tests cover local, imported, and nested records across targets, omitting `edit`-mode, empty, and high-arity inputs.

**Rust comparison:** Timing per-row K boundary calls (session/poison checks) against inlined Rust conflates FFI overhead with codegen; since the adapter and generated expansion share the same scalar call, separate boundary and kernel costs.

**Safe K speedup:** Return the checked cell index from `core_pages_ensure` and reuse it in `insert`/`remove`, eliminating duplicate `core_pages_get` lookups while preserving guarantees.
