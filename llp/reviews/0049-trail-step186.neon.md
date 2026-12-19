# LLP 0046.048 and 0049.017.010.003, Trail and store steps — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/step186.txt, SHA-256 91068ad50dede0860dc93d8e907a2ce177bbe76ed43448e4f32e60babf0b8b61

**Design & Examples:** The unified `Path.change`/`Path.step`/`Trace.step` decision is sufficient for local step agreement: `step_iff`, `noChange`, and `covers` eliminate checker drift against `Edit.Runs`. `StoreTests` are meaningful, covering `0xb9000449`, publication vs. edit, upper-word alias (`SlotFor 8`), misalignment, post-publication, repeated-address readback, order, and mask bits (`r` base, `w` data).

**Preservation & Risks:** `Same.follow` preserves masked transport; `storePost` keeps `written = m` safely since base and offset are known. `covers` is strictly local—fuel, cuts, and `output64` remain outside it. Risk: `Inputs.check` does not enforce `SlotFor 8` on `log`, so callers must supply disjointness explicitly or risk upper-word aliasing.

**Benchmark & Faster K:** `measure()` replays the identical `Task` `reps` times in hot L1, letting the branch predictor memorize `family 2` at 17/257 IDs. Tuned Rust will likely win `fare` via NEON unless K vectorizes. For faster K at equal guarantees: use forward layout with zero XOR mask; cache top-of-stack in a register during `feed` (reload only on pop); vectorize `fare` (`AND #255` + NEON accumulation) and add `used` once at the end.
