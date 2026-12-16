# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode334.txt, SHA-256 bff5e5462dfa25a6f12b1edc184a2142714ecdc5e7d1ae24753ec583b8905463

No code-level soundness defects appear in `farkas.rs`. The diff adds mod-2⁶⁴ coefficient screening (falling back outside `±floor(i128::MAX/3)`), an empty-relevance return, and `LazyCell` prefix deferral. Existing relevance caps, search order, `close_with_bound` budgets, saturating RHS/replay checks, and pre-existing debug overflow panics on extreme inputs remain unchanged. Evidence is solid: 153,747 replayed queries, byte-identical 19.2 MB witnesses, and −89.2% paired check CPU.

Remaining blockers:
1. **Incomplete run:** Workspace build/tests have not finished to confirm the revised `cfg(test)` suite.
2. **Test gap:** The doc claims triple-pass fallback coverage, but `extreme_coefficients_turn_off_screening_for_the_entire_query` only hits fallback in the pair pass (`a=0, b=0`); its triple cases stay at `±limit` (screened).

**Rust comparisons & next speedups:** Benchmarks only compare pre/post Rust compiler builds on a contended host (unisolated wall time; zero-query startup noise unresolved) and do not establish K-vs-Rust runtime parity. Next, K can speed up checking while preserving guarantees by replacing `BTreeMap` in `LinIneq` with sorted inline arrays to remove tree allocations.
