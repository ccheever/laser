# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/loopcode262.txt, SHA-256 9e90d85bde9712e98eaf3f5a487c17874e83039ace4868abdde8b349c03927fd

**Substantive blockers (no ratification):**
1. **`diag_table` asymmetry (`witness.rs:680-687`):** Attempt 1 mutates `&mut diag_table` in `serialize_body`, while retry writes to a discarded `WitnessDiagTable::default()`, risking stale entries from attempt 1 and lost diagnostics from attempt 2. Use a fresh table per attempt and commit only the winner.
2. **Retry/endpoint gaps (`witness_ctrl.rs:134-156`):** Only `end` locals/lengths (not `start` or compound bounds) populate `missing_bounds`, and one retry fails if a second loop surfaces new missing bounds.
3. **Second-jump replay:** Mutating only the second jump's assignment properly triggers `cutpoints_ok:false`, though `split_at(1)` string patching is brittle.

**Rust comparison & K speedups:**
`checked_add` + `overflow-checks` handicaps Rust versus idiomatic iterator/SIMD code, and wall ratio `0.597–1.348` on 4096-byte L1 data is noisy. K can be faster while keeping guarantees by lowering Lean-proved facts to LLVM `nuw`/`nsw`/`assume` (enabling SIMD scan and closed-form `n += i` folding) and pre-seeding loop bounds to avoid full re-lowering.
