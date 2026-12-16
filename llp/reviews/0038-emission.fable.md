# LLP 0038, General glyph emission — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the draft general glyph port, RFC 0038.004 and Rust comparisons. See LLP 0038 for revisions.
**Input:** Laser-Emission.2x3evF/panel/emission.txt, SHA-256 dfbaf64175a1069a1ead6cf9c5b43edf699758db0d92026337f579e6ff181066

**Verdicts** (nothing was run): LLP 0038 extension — **revise**: retain as an experiment, not adoptable. RFC 0038.004 — **keep**, with spec fixes before adoption.

## LLP 0038 extension: revise

**Experiment blockers**
- **Glyphless slot.** Ship's exhaustion step recomputes the gap from the line's last glyph, or panics. The patch copies `gap_after`, initialised to 0. Some cells have no glyphs, yet charged shapers emit at least one. Test: a glyph cell, then a zero-glyph cell with a text range; compare the next `PlacedTextRange.gap`.
- **Contraction.** Banning fast-math does not ban FMA; clang defaults to `-ffp-contract=on`. `leading_width+share*count` is the one inexact product. Test: no `fmadd` in the object, and fuzz `snap_edges` against Rust with `mul_add` as the fused oracle.

**Adoption blockers**
- Ownership: `clip_hyphen` and `snap_edges` are scalar crossings; return them to Rust. Slots are per cell, usually one glyph, so the 16-window rarely amortises.
- Ergonomics: four adjacent f64s, two adjacent bools, an `edge=0` sentinel, results meaningless unless `finish`. Split `place` from `finish_slot`, generate named-argument bindings, add a 1/64 unit type.

## RFC 0038.004: keep

The emitted overflow boundary and tie handling are correct by inspection.

**Experiment blockers**
- Driver inputs are compile-time constants, so `-O3` can fold every case and the unforced runtime path may never execute. Make them `volatile`.
- Pilot holds f32 as f64. If f32 arithmetic type-checks, `f64_to_f32(16777216.0)+f64_to_f32(1.0)+f64_to_f32(1.0)` gives 16777216 in C and 16777218 in Pilot.

**Adoption blockers:** emit a `static inline` helper like the existing bit helpers and assert `FLT_EVAL_METHOD==0`; specify NaN results as quiet with sign and payload unspecified; retitle generically; add a Lean model.

## Benchmarks

- Section: K is +53% to +222% against direct Rust and +17% to +63% against out-of-line `call`. The deficit is generated code, not only the crossing.
- Zero-slowdown bar: 0 of 36 layout, one and full rows have rank 14 ≤ 0 against aligned; 23 of 36 separate slower against ship. Open is not parity.
- Controls fail. Walk emits no glyphs, yet K against aligned reads +4.2 [+2.5, +6.4] on preserve and −5.8 on rtl. Section ship and aligned share source, yet differ 29% on `right` in the default link and agree after relinking. Two links and a 3% floor cannot establish parity; randomise layouts on isolated hardware.
- Against prior and aligned, faster is 0 everywhere; wins against ship are inherited. The corpus bypasses emission.

## How K could beat both

1. Own the run: flatten per-slot `Vec<Glyph>` into one line slab with offset, expansion and edge columns, one call per charge. That removes crossings and per-slot allocations shipping Rust still pays.
2. NaN is sticky, so check the last pre-advance pen once. Replace `raw_trunc`'s branches and JS helper with a saturating-convert builtin, Lean-proved equal for non-NaN input. Conversion vectorises; the prefix sum stays sequential and bit-identical.
3. Give `certify no_trap` exports an infallible ABI and use cross-language LTO.
