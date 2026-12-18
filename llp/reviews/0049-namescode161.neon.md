# LLP 0049.019.004, Block facts — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/namescode161.txt, SHA-256 746a7ddc479726f1bf6ca9e4bde7e4d470d1e01857d5fbf4ec00a1550dd497fe

1. **Correctness (Solid core, brittle step-count assumptions):** `Names.lean` soundly encodes bindings as byte lists, enforces uniqueness via `unique?`, restricts loop anchors to top-level continuations, and `walk`/`transfer` faithfully preserves stores, traps, and budgets. However, `headSteps` assumes straight-line preambles; `Line.Edit` still hardcodes `pre+2` for the `used != 0` branch, reintroducing fragility under control-flow edits.

2. **Ergonomics:** Proof scripts rely on manual `conv ... => cbv`, `resolve_slots`, and high limits (`maxHeartbeats 3000000`, `maxRecDepth 16384`). Symbolic stepping via `simp` lemmas over `Definition` would reduce boilerplate and kernel cost.

3. **Negative-result robustness & scope:** `replay.rs` covers shifted slots, trapping unused bindings, altered guards/bounds, and ambiguous/nested anchors. Weaknesses: negative assertions match broad compiler errors (`Invalid `, `Application type mismatch`), risking false positives; duplicate companion names are untested; and `fit` remains portable-only with no Arm64 refinement.

4. **Rust comparison & speedups:** Unchanged code yields no parity claim—keep Rust in production until paired benchmarks test optimized, fused, SIMD, and inlined Rust (`partition_point`, short-input fast paths). While retaining store/overflow guarantees, hoist `min(adv.len, line.len - used)` in `fit` post-validation to drop the per-iteration capacity branch, and use branchless `CSEL` / unrolled small-N paths in `hit`.
