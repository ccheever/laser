# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode328.txt, SHA-256 b9a452f8cbd5a0f1fee69311ec6ae00688f6c143aecc4b2d01792a1cfd2eaf02

Reproducible blockers introduced by this revision: none.

Checked nested arguments, emitted lowering, `checked_view` module selection, operand/trap ordering, and fail-closed paths (`record_conflicts`, `capture_field`, `check_arg`, `indexed_write`, `sequence_before`); no reproducible counterexample breaks the revised scope.

Rust comparison challenge and performance opportunities:
- Comparing staged copy-back against idiomatic Rust `&mut` field borrows conflates trap-atomicity with general mutation cost; benchmarks should separate trap-atomic staging from direct writes.
- `indexed_write` performs two bounds checks and a full-row copy/writeback. Because the initial bounds check precedes a call-free RHS, K can elide the second bounds check and emit an in-place field store after RHS evaluation, preserving trap atomicity while avoiding whole-row copies (especially on 96-byte rows).
- For internal non-`@export_abi` calls, `record_conflicts` already guarantees non-aliasing; for `no_trap`-certified callees, K can pass direct field pointers and skip conservative parameter-alias sequencing without weakening guarantees.
