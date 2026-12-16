# LLP 0036.002 private calls, revised trial — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon, no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the grapheme research, RFCs, comparison and source excerpts. Dispositions are in LLP 0036.002.
**Input:** Laser-Private.Zey2z5/panel/selection.txt, SHA-256 b8a1be2166ff01e2a94f5cd75d0a7bb67b6034e698bbc8e310dff154ca706ce6

**Verdict: Conditional approve (diagnostic experiment only).** Deferring `@inline` syntax is the right ergonomic call, and the statistical gate is rigorous, but `--inline-records` is overfitted to `grapheme` and leaves K trailing optimized Rust.

**Blockers**
1. **Recursion gap:** Limiting helpers to "at most one ordinary call" does not explicitly forbid self-recursion; add an explicit non-recursive check before emitting `LASER_ALWAYS_INLINE`.
2. **Overfitted heuristic:** In `survey/sizes.txt`, the record-return rule changes only `grapheme` (plus a 64B shrink in `fragment_batch`). Treat `--inline-records` strictly as a throwaway diagnostic, not a compiler feature.

**Review Challenges**
- **Rust comparison & cost attribution:** `screen/summary.txt` already disproves ABI overhead (`abi/one` is −2% to +3%) as the culprit. Even with both helpers inlined, K trails same-ABI validating Rust (`k/abi`) by +9–16% on non-ASCII offsets and `rust` by +36% on ASCII. Inlining does not explain or close this gap.
- **Correctness & ownership:** Semantics and the caller-discards-scratch contract hold, and testing checked-failure-after-write is good. However, 21 unproved runtime checks still fire inside the hot loop.
- **Ergonomics & performance:** Avoiding surface syntax is good, but patching around the C emitter's `*out_ret` + status-code ABI with a narrow CLI flag is brittle and cannot meet the Rust parity bar.

**Highest-Value Changes**
1. Add an assembly/check attribution step comparing `k` against `abi` to isolate how much of the remaining 9–16% is bounds/fuel checks versus status propagation.
2. Keep the experiment strictly uncached/diagnostic; do not generalize the heuristic without wins on unrelated benchmarks.

**Beating Optimized Rust Safely**
Keep K's guarantees while beating Rust by: (1) discharging the 21 remaining bounds checks in Lean; (2) lowering proved-total helpers (`advance`, `breaks`, `property`) to direct C value returns instead of `*out_ret` so Clang inlines naturally; and (3) SWAR-scanning ASCII high bits instead of a byte loop.
