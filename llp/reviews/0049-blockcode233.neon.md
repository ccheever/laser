# LLP 0049.017.012.000, Independently checked labels — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/blockcode233.txt, SHA-256 58b69630131c2618b4bdcc4474f4348cb096cd86d5ee796412581f63d692cf17

**Verdict: Conditional Pass (bounded research path only; no ratification, Rust remains in production).**

**Correctness & Soundness:**
No soundness regressions found in the multi-label verifier (`blocks.lean`, `group.lean`, `iterate.lean`) or legacy single-label route (`uses_blocks()`). Termination is soundly proved via strong induction on `n * period + phase` with `fuel = len * period + period`, rejecting zero-progress cycles and unjustified intervals. `choice.lean` guards `d = e` on edge joins, and `check_paths` discovers headers only via reachable edges without seeding disconnected cycles.

**Reproducible Blockers / Gaps:**
1. **Diagnostics (`blockcheck.lean.in`):** `explainEdge` logs the specific failure reason (`no progress`, `keep fact`, interval mismatch) via `dbgTrace` rather than returning it in `explain`'s `String`; `throwError` surfaces only generic block failure text unless trace output is captured.
2. **Caller composition (`composed`):** Hardcoded to a two-function `Writer`→`Reader` ABI (`x1` length, `x2` bias) rather than general proof/caller composition.

**Tests to Add:**
- Single-label `iterate` with an explicit `in LO..<HI` interval (exercises `uses_blocks()` when `iterations.len() == 1`).
- Select/value-replay branch joining `.again` edges with mismatched destinations (`d ≠ e`) to verify `choice.lean` rejection.
- Global 1024-step and 256-word budget exhaustion split across multiple labels.

**Challenging Rust Comparisons & How K Could Beat Rust:**
Comparing hand-written Arm64 NEON against optimized/shipping Rust is only credible when Rust uses matching `-C target-cpu`, identical bounds/aliasing invariants, and reports short-input (`n < 8`), steady-state, and proof time/memory costs. With the same guarantees, K can beat Rust by using interval-gated labels to skip vector setup on short inputs, drop vector live-ranges before scalar tails, and schedule multi-accumulator `ldp` pipelines LLVM fails to emit.
