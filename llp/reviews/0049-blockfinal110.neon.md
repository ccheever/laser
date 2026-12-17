# LLP 0049.003, Machine block transfer — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/blockfinal110.txt, SHA-256 673e9f11836213ddc6dbdaab924b3820c53dfc7f73f3bd8bf35718dfc7fe1b73

**Code Review (Revised Experiment)**

- **Permission implication:** Changing `agree`/`next` to `s.ok → t.ok` under universal `Access` is sound. Because `step` monotonically conjoins `permit` from `True`, dead-load removal (`extra`→`moved`) passes while adding unpermitted loads (`mov`→`load`) fails under `False`.
- **Output binding inference:** Prepending `p.output` in `bindings` and excluding `out` from `atExit` fixes implicit `ret` reads (`bare`→`moved`). Both remain untrusted hints checked against `Evidence`, so inference errors fail safely.
- **Isolated link control:** Requiring `lr = .outside` in `agree` while leaving `saved` and `z` arbitrary soundly forbids cuts inside private calls and blocks reliance on stale flags or unsaved links.
- **New falsifiers:** `Refusals.lean` cleanly refutes bad programs (`stale`, `upper`, `link`) and bad hints (zero/higher cost, missing edges, dropped live operands, added loads, internal call cuts, `saved`/`z` reliance, mismatched `modes`/`source`/`layout`).
- **Blockers:** None for an opt-in proof-reuse experiment; per-span `after ≤ before` and `tests.rs` string-splicing are scope/ergonomic limits, not soundness blockers.

**Rust Comparison & K Path**
Comparing hand-scheduled scalar word kernels to shipping Rust/LLVM is asymmetric: Rust provides general safety and auto-vectorization without manual hints. K could beat Rust with equal guarantees by using caller-proven disjointness, alignment, and length invariants (`separate`, `EqualLengths`) to eliminate bounds/aliasing checks and verify SIMD/branchless schedules safe Rust cannot emit.
