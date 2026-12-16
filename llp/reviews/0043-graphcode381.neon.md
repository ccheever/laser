# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode381.txt, SHA-256 7047d66cac08b3347a6dd66a7ae33d5530f3fdb93459ba8b74453a5b3811ab54

**Review (No Ratification)**

**Blocker & Gaps**
- **Verifier/Lean divergence (blocker):** Unfixed from prior reviews. `exec_stmts_flow` joins `IrStmt::Match` from `bottom`, while `build_module_lsrw` seeds `joined_oct` with `oct.clone()` when any arm binds payloads. If every arm sets `d=1` before `1/d`, analysis elides the check while the Lean witness loses `d=1`.
- **Test gaps:** Missing tests for this join divergence and RFC-required C-keyword field names.

**Rust Comparison Critique**
The 8–11 string corpus saturates L1 and branch predictors. Matched Rust skips K’s checked arithmetic and C-ABI out-param/status marshaling; K’s `owned` wrapper trails stock Rust on names (111–115 vs 102 ns) largely due to 128B scratch-buffer copying, not equivalent work.

**Safe Speedups**
1. Replace `capture_bound` with `sequence_before` in `labelled_constructor` to cut locals and save 32-slot octagon capacity.
2. Alignment-sort private sum fields with `u8` tags and scalar-replace non-escaping sums.
3. Hoist bounds via octagon invariants for ASCII identifier fast paths.
