# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/loopcode272.txt, SHA-256 929bad8a234cb4e65e5fddf56fecfd0090ba52202c557cca7d1856f23e3d4b3e

**Recommendation: Revise** (keep core changes; tighten `transferable` and complete evidence).

**Wrong outcomes & argument evaluation:**
- `transferable` accepts `PureExpr::SliceLen { .. }` without constraining its operand or verifying a runtime `Val::Slice`. If that suffix expression traps (e.g., trapping subexpression or non-slice value) while the moved `RowEdit` is malformed, deferring `cross_record` changes the trap outcome.
- Omitted fast paths (trace mode, arenas, multiple edits, non-param/projected locals, and non-trivial suffixes) safely fall back to copying, preserving evaluation order.

**Unwind:**
- Sound under current unrecoverable traps: `eval_fn` clones public `args`, traps skip writeback through `run_frame` and `exec_builtin_call`, and `Fail` restores caller tags before writeback. Recoverable traps would break the swapped `Val::Unit` slot.

**Performance & K speedup:**
- `.005` cuts large-case time ~55–68% and RSS >50%, improving small-case ~17–25%; `.004` adds ~8–12% on nested rows.
- Missing required allocation counts and `meter.lsrk`, plus noisy wall outliers (`flat walk` max `2.501`).
- K could avoid per-hop row walks by tracking validated module/layout epochs on slices while preserving identical tag guarantees.
