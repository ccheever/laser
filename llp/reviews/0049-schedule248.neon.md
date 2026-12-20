# LLP 0049.017.013, Checking callers — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/schedule248.txt, SHA-256 ad24ccff6a4dc4e1bad9daec9d9b662f7cdb0e69f7470e3ad837ccf703237c99

### Blockers

1. **Unproved extent obligations on alignment-down and negative offsets:** `LFloBulk` computes `and x6, x0, #-16` and accesses `[x0, #-16]`. `Val::View(usize, Root)` tracks only root and kind, not offset or extent. Without a path-sensitive offset invariant proving `LFloHead` advanced `x0` by 4–7 words (within `len ≥ 32,768`), the checker cannot prove in-bounds safety.
2. **Dirty upper-bit soundness bug:** `upper()` marks `Op::And(..)` as `observes = false`. A 64-bit `AND`/`ANDS` (e.g., `tst x2, #12`) or variable shift (`lsr x10, x10, x9`) on a dirty scalar can observe unspecified upper bits.
3. **Aliasing soundness:** `LFloShort` pre-loads the tail and `LFloBulk` delays `widths` stores. If `edit widths` and `edit changes` can alias at the raw ABI, `expert.s` diverges from the portable loop. Disjointness must be an explicit ABI/checker precondition.
4. **Incomplete formal model:** `Quad` lacks `mla` (indexed), `ext`, `sxtl`/`sxtl2`, `addp`, `fmov`, vector `and`, and post-index/negative-offset loads/stores; `MathOp` lacks wrapping `mul`.

### More General Solution

Hand-authoring 239 raw instructions does not scale. Instead, formalize reusable, proof-carrying schedule combinators—indexed-MLA prefix scan, overlapping-tail epilogue, and aligned store-sliding—that lower to checked AArch64 with automated extent and alignment obligations.

### Rust Comparisons & How K Can Beat Rust

No shipping Flowline exists, and comparing hand-tuned K assembly against portable or "matched tree" Rust is asymmetric unless Rust is also given `core::arch::aarch64` or `asm!`. However, Rust’s `asm!` is `unsafe` and unverified, while safe Rust relies on LLVM heuristics that miss this MLA + delayed-store schedule. K can beat **safe** Rust with the same memory-safety guarantees by using verified, proof-carrying schedules to reach expert performance without an `unsafe` trust gap.

### Concrete Tests

- **Lengths:** `0, 1, 7, 8, 9, 16, 63, 64, 32767, 32768, 32769`, and `widths.len > changes.len`.
- **Alignments:** All 16 `(x0 % 16, x2 % 16)` pairs across `LFloOrdinary` and `LFloSlide1/2/3`.
- **Arithmetic:** `u32::MAX` wraparound; non-`{0,1}` MLA coefficients with destination-lane aliasing.
- **Negative checker:** Dirty upper bits into `ANDS`/`LSR`; `and x6, x0, #-16` without `LFloHead`; overlapping views.
