# LLP 0049.017.013, Checking callers — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/schedule248.txt, SHA-256 ad24ccff6a4dc4e1bad9daec9d9b662f7cdb0e69f7470e3ad837ccf703237c99

**Independent review, not ratified.** I read only this packet, which is truncated; the page/split proofs, the "existing rule" and the decoder body are not in it.

## Blockers

1. **The model gap is larger than multiplication.** The short path's tail mask needs 64-bit `lsr` (mod-64 shift), `fmov`, byte→half→word `sxtl/sxtl2` and `addp`. Other paths need `ext` and `ldur/stur`. The four-word `Quad` cannot express sub-word lanes.
2. **Preconditions are unstated.** Byte-misaligned roots (x0=0x1002, x2=0x2005) reach `LFloSlide2` with x6 trailing by 10 bytes, giving in-bounds but wrong widths. Require 4-byte alignment at `@export_abi` and pairwise disjointness of widths, changes and result slot. `fuel` has no counterpart in the expert.
3. **Loops have no visible proof mechanism.** `Trace` is loop-free, but the expert has eight loops and lengths up to 2³²−1. A 4,096 replay never enters `LFloBulk`.
4. **The primary diagnostic cannot show a Rust win.** At 4,096, fastest held Rust already matches expert (1.159 vs 1.160; about 2% in placement 1). No shipping Rust exists, so that comparison is vacuous.

## Semantics

- The slide distance, `EXT` immediate and x6 offset are path-correlated, and `join` → `Unset` discards that.
- Equivalence must be on final state. Overlapping rewrites and the `ldur` read-back break trace equality.

## Beating Rust

Identical words tie by construction, and Rust can link the same assembly. K's possible win is guarantee class: safe Rust will not vectorize the carried scan, and intrinsics need `unsafe`.

- **Controls:** stratify into safe Rust, an intrinsics transliteration and linked assembly. Match the result-slot ABI.
- **Claim:** expert speed at safe-Rust guarantees.
- **Generalize:** replace the Flowline-specific body with three checked combinators: a wrapping lane scan, an idempotent overlapping tail, and a delayed aligned store parameterized by d.
- **Then exceed expert:** tune the 8/64/32,768 thresholds per target.

## Tests

- **Lengths:** 0, 7, 8, 9, 63, 64, 65, 32,767, 32,768, and 2³²−1 symbolically.
- **Alignment:** every word-aligned offset pair mod 16, plus byte-misaligned roots refused.
- **Aliasing:** changes = widths, changes = widths+4, slot inside changes.
- **Mutants refused:** tail load after the loop, ascending lane order, swapped `EXT` immediates, omitted flush, `w`-width mask shift, `.4h` MLA with Rm>15.
- **A/A timing:** reproduction versus expert must be 1.000 within the floor, or the harness has placement bias.
