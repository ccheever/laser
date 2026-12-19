# LLP 0046.048 and 0049.017.010.003, Trail and store steps — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/code186.txt, SHA-256 a9781d768798b7d364c706b660f50b2a8c3fdb9386598db38d4f7c2ca12dbfde

### 1. Linked Programs & Trial (`first0` + layouts)

- **Medium — Unfair / uneven algorithmic controls:** `rain` and `gale` both use 4-word lookahead with NEON block-append and a 2-pair skip (`q0==q1 && q2==q3`) tailored to the `append`/`pairs` families, whereas handwritten `gold_feed` is scalar (2x unrolled when `cap - used >= len`). `elm` (K) is purely scalar in both `feed` and `fare`.
- **Medium — Measurement realism (`time.c`):** `measure` repeats the exact same `src`/`dst` buffers `reps` times (up to 3072×), keeping data L1-hot and letting branch predictors memorize `irregular` patterns for `n=17, 257`.
- **Low — Codegen & ABI:** All 8 targets obey Darwin arm64 C ABI, zero-extend 32-bit inputs, write `out` once, and return `0`. `rain_feed`/`gale_feed`'s 2-pair fast path legally writes `q[2]` to `trail[used]` (last append at that slot). `gale_fare`'s 336B vs 332B extent in `first*` vs `last*` is just trailing `udf` padding.
- **Speeding up K (`elm`) with its guarantees:** Keep `top = trail[n-1]` in a register (avoiding the per-step `ldur` store-forwarding stall), hoist `cap - used >= edges.len` to drop per-element capacity checks, and vectorize `fare` with NEON (`and.16b` + `add.4s`, adding `used` once).

### 2. Post-Freeze Shared Lean Repair

- **Legal edits:** Covered. `Path.change` + `Path.covers` account for `pairStore`, `pairStoreW`, `storePost`, and non-output `store`, and `Trace.step` decides `Path.step` directly.
- **Wide slot separation:** Covered. `Path.change` only checks `p = e.output`, but `Inputs.reserves` (`Edit.SlotFor 8`) enforces 8-byte alignment and disjointness from both words (`p+4 ≤ out ∨ out+8 ≤ p`).
- **Masks:** Sound for covered ops (`Inputs.reads`/`Same.follow`), though `.loadByte` is rejected (`false`).
