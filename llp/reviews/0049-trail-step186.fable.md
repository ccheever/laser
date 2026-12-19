# LLP 0046.048 and 0049.017.010.003, Trail and store steps — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/step186.txt, SHA-256 91068ad50dede0860dc93d8e907a2ce177bbe76ed43448e4f32e60babf0b8b61

**Verdict:** the shared step is sound and locally sufficient (`consume`, `covers`, `noChange`, `step_iff`). The repair is undemonstrated.

**Lean**
- `execute` carries no `SlotFor 8`; `checkOne 400` shows the checker accepts the upper-word alias.
- Examples are toys: none runs the Ibex3 schedule through `execute`, or pair and post stores through the shared step.

**Benchmark**
- Each input repeats 16–3072 times, so "irregular" is predictor-trained; rotate inputs.
- Samples are sub-millisecond after three warm-up reps. A 5% A/A gate cannot support ≤1.00; the 25% control is too coarse.
- Oracle lacks guard pages, dirty upper register halves and more wrong controls. ASan cannot see assembly.
- Capacity stop skips the last quarter; immediate retrace never exceeds depth 1.
- A 14-minute tuned Rust is not binding; add frozen C as a floor.

**Faster K:** forward layout, mask 0, top ID kept in a register. Fare is `used` plus low bytes via `loadQQ`, `table`, `vectorAdd`, several accumulators, one `sum`. A branchless feed needs a scratch store that enters the edit log, so guarantees differ.
