# LLP 0049.017.012.002, Consecutive ranges in one entry — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/rangescode234.txt, SHA-256 96af72a7124c0dfbb7a25337ed8efdf68cab73e2710f85764017442b1e2dfc5a

**Advisory Verdict:** Conditional pass: sound core Lean proof (`ranges.lean`/`passes.lean`), but fix two Rust front-end blockers before merging. Rust remains in production.

**Semantics & Proof Coverage:**
- **Soundness:** `Counted.foldWith`, `Rest.run`, `stageRun`, and `restored` induct cleanly on remaining ranges, count, and declaration phase, including empty loops (`len = 0`). `explore` enforces per-range `permit` (`writesView`), single-view provenance, and terminal offset-ordered output stores; `observed` proves `Answer.more` equality.
- **Blockers:**
  1. **Single-range record-return incompatibility (`entry.rs`, `source.rs`):** `uses_ranges()` requires an explicit `range N` token, contradicting "defaults to one." A single-range entry returning a two-`u32` record without `range 1` is falsely rejected.
  2. **Unverified `RecordLit` field order (`ranges.rs`):** `fields.iter().map(term)` assumes `PureExpr::RecordLit` is in ABI offset order (0, 4). If named fields (`Results(score: total, position: pos)`) retain source order, output slots silently swap.

**Tests to Add:**
1. Single-range record return omitting `range 1`.
2. `RecordLit` with reversed named fields (`score` before `position`).
3. Write attempt in a read-only range of an `edit` view (must fail).
4. `[]`, `[1]`, and `[1,1]` inputs checking full `Results` and memory.
5. Three-pass entry referencing an uncarried pre-range local in range 2 (must fail).

**Challenging Rust Comparisons & Beating Rust:**
Scalar, two-pass `traverse.lsrm` only beats two-call Rust on short-input call overhead; LLVM auto-vectorization or fusion in Rust will win on larger slices. K can beat Rust with identical guarantees by combining multi-range register handoff with proved `Quad`/NEON vectorization and proved cache-tiled fusion where event order permits.
