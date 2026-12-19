# LLP 0049.017.012.002, Consecutive ranges in one entry — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/rangesrev234.txt, SHA-256 8689d546d790b69735098635eb729ceafe31e62212147682dddc825354dac4d2

**Advisory verdict — retain experimentally.** No new model-level soundness blocker found. Keep Rust in production.

**Resolved blockers.** `uses_ranges` now dispatches implicit single-range record returns correctly. Constructor lowering captures arguments in source order and restores declaration order. The reversed-field kernel replay and swapped-value negative test address the earlier correspondence concern.

**SIMD and progress.** The zero-index generalization looks sound. `Stage.initial` supplies a hint. Every accepted arrival independently requires maximal phase and no consumed steps. `start`, `spent.2` and balance establish zero index. The decreasing count/phase rank and outer continuation cover empty passes. Unreachable incoming edges may conservatively reject valid schedules.

**Residual checks**

- `explore` passes no `permit` to `quad.apply`. Confirm every supported Quad operation is incapable of storing, or propagate permission explicitly.
- `preflight` bounds specialization with `node.facts`, while `validNode` adds `withIndex`. Bound the actual specialization too. Test reconverging branches that expand before preflight, replay exhaustion, and diagnostic retries. Require clean refusal.
- Recheck legacy scalar and multi-label paths, SIMD thresholds ±1, maximum symbolic extent, and all budget boundaries. Mutation results remain pending.

**Evidence boundaries.** Lean establishes modeled trace equivalence. `locate` compares linked bytes against requested words. Verify substitution rejection on the selected image. Runtime ABI, ownership, memory and complete results still need execution checks.

**Performance.** No optimized or shipping Rust comparison is established. Measure matched two-pass optimized and inline Rust, two exports, and separate fused controls using randomized paired timings, uncertainty and memory costs. Try offset-addressed paired loads and alternating index/count registers while preserving ordered events and ownership.
