# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/ownerdiag413.txt, SHA-256 d91508eba92c5d4889cd1f2331ab2998971946df4e4816a6f87ea871b118d351

**Diagnostic check:** The diagnostic diff addresses earlier issues: `read_source` enforces `pub` records in `records_only` sibling imports, backing constructor accessibility; `row.fields.len() <= 4` and the 64-slot cap (safe from underflow inside `params[fields.len()..]`) avoid unwieldy or Wasm-invalid hints. `owner_targets.rs` now covers 5-field, `edit`, private-message, local, imported, nested, and split cases across both targets while preserving the original error. Remaining minor gaps: empty records and the 64-slot cap are untested, and `check_result` still suppresses hints for reserved host names.

**Rust comparison:** Measuring adapter and column separately still conflates per-row K session/boundary checks with kernel codegen unless paired against layout- and policy-matched Rust (inlined and non-inlined) with paired uncertainty and physical capacity.

**Faster K:** Reuse checked page/cell indices in `insert`/`remove` to eliminate duplicate lookups, and batch rows over slices to amortize boundary checks without weakening guarantees.
