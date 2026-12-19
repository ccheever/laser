# LLP 0049.017.012.002, Consecutive ranges in one entry — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/rangesrev234.txt, SHA-256 8689d546d790b69735098635eb729ceafe31e62212147682dddc825354dac4d2

**Verdict:** Sound to keep experimentally (no ratification; Rust stays in production).

**Blockers & Generalization:**
- **Fixed:** `source::uses_ranges` now routes single-range record returns without `range 1` to `ranges::program`, and constructor lowering restores declaration order into `RecordLit`.
- **Fresh `index=0` transfer (`Stage.initial`, `stageRun`):** Sound. `Stage.localEdge` restricts entry to `phase == g.period && !used`; combined with `start` (`total = len`), `spent.2` (`n = total`), and `i + n = len`, `i = 0` holds on every arrival, preserving progress and soundness.
- **Corrections:** `preflight` in `passes.lean` checks `specialize node.facts node.body` (and skips when `node.facts.isEmpty`), whereas `validNode` runs `specialize (withIndex ... node.facts) node.body`. Align `preflight` so `withIndex` cannot bypass the expression budget. Also verify empty/boundary cases (`[]`, `[1]`, `[1,1]`, three empty passes) and budget boundaries.

**Model vs. Image vs. Runtime:**
- **Model:** Lean proves `sourceRun` matches `machineRun` over abstract `words`.
- **Image:** `object` and `locate` verify exact linked instruction bytes and alignment against `entry.words` (substitution tests remain pending).
- **Runtime:** Hardware execution, ABI compliance, and caller-provided disjoint 8-byte output storage remain TCB assumptions.

**Challenging Rust & Beating Rust:**
No benchmark evidence is supplied yet. Do not compare 4-accumulator NEON K against scalar or two-call Rust; pair against inline, LLVM-autovectorized, and fused Rust controls with uncertainty and memory costs. With identical safety and ordering guarantees, K can beat Rust by pairing proved zero-overhead register handoffs with multi-accumulator NEON schedules that eliminate LLVM's conservative aliasing checks, epilogue bloat, and cross-pass spills.
