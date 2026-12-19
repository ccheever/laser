# LLP 0049.017.012.000, Four word registers at the cut — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/quadfinal232.txt, SHA-256 37145697c16e7308c53e57dae7f2a725877f1cbe73892a02944848c895b61a0c

**Grade: Approve** (compiler change only; no ratification).

**Correctness & Regressions:**
No correctness issues or must-fix regression gaps remain. Folding `f.index` in `Frame.next` via `Sums.simplify` is sound (`Sums.simplified` preserves `eval`) while keeping the 256-node and depth budgets intact. The added tests cover prior gaps: `SUB` (W/X) operand reads in helpers, post-`specialize` preflight budgets, and `SpanOK` at `2^32 - 1`. `Facts` are checked before substitution at entry and every backedge, and derived addresses are erased on use.

**Challenging Rust Comparisons:**
Timing is still running and no shipping Rust counterpart is in this packet, so performance parity is unproven. `intrinsic_score` is only a 2-accumulator (8-word) control; comparing K’s 16-word (4-accumulator) schedule against it is apples-to-oranges. Compare against unrestricted iterator Rust and a 4-accumulator control across short-tail, hot, and streaming inputs, inspecting emitted assembly for post-index `ldp` and vectorized tails.

**Speed Improvement (Same Guarantees):**
Eliminate the scalar-tail `keep` tax. Currently, each scalar tail step in `visit` updates all four vector index registers (`v1, v16, v22, v23`) solely to satisfy reentry `Holds`. Supporting a peeled scalar tail that exits directly to `done` removes those wasted vector ops with identical soundness guarantees.
