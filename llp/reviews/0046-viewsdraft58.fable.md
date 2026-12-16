# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/viewsdraft58.txt, SHA-256 04c68e103da9f78c1ec179a716e0e809902fce165d49416f2fe0be03cbb1ff34

**Verdict: revise before implementing.** Based on the packet alone; nothing was run and nothing is ratified.

**Semantics**
- `exc` is never borrowable, because each handler's `exc_reg` is removed before the union. `normal` is borrowable only with one successor. The four-view call therefore forces up to two temporaries into memory, and `Transfer` forces a reload for both change tests. Inlined Rust does neither, so run the successor and handler census first.
- `uses` is constant, so after pass one `lin` changes only when `after` does. Measure four results plus one caller OR against 0046.033.
- "Retain update order" is stricter than output equality needs. The transfer is monotone from empty, so any fair order reaches the same least fixed point. Prove that once.

**Proof completeness (0046.031)**
- The model is singular throughout: `base : Option Nat`, one `loads` mask, `registers.length == 1`, flat `.input imm` and `.word i` in `pairStep`, the `disagrees` width, and `address()`. Specify the per-parameter state for the scalar and vector paths, not only the checks.
- Counting one guard per view misses a guard bound to another view's length when extents are equal. Add that mutation.
- State whether the output record may overlap an input; a self-loop row makes this real.

**0046.032 and .033**
- The four encodings are correct.
- Sixteen loads, eight UMOVs, eight GPRs and bridge stores is a longer path than Clang likely emits for portable K (BIC, vector stores). Inspect the linked portable code first.
- The missing feature is vector result placement, not two more GPRs.

**Measurement**
- Liveness's share of emission is not given. On whole emission an identical arm fails "upper ≤ 1". Gate on traces, with a stated end-to-end non-inferiority margin.
- "Equal memory behavior" forbids improvements; require no increase.
- Add an optimized Rust arm: worklist, shared handler sets, no `Vec<Vec>` or `BTreeMap`.

**Beating Rust**
- Statically sized four-word borrows would discharge the guards at compile time, as `[u64; 4]` does.
- With the fixed-point proof, K could fold straight-line runs in one call with `live` held in registers. That needs engine-owned word storage and checked write-back, which 0046.031 excludes. Price that, not BIC.
