# LLP 0049.014.000, Modular lanes — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/areacode133.txt, SHA-256 07c66d3154dd877fe937f5e700f390213f70ee8f1f716ff0f3d742607c213dbb

**Summary:** No silent semantic regressions or false proof claims were found in the `ModularLanes` implementation (`modular.rs`, `machine.rs`, `lanes.rs`, `isa.rs`, `RegionCredits.lean`, `RegionBlocks.lean`), the submitted K/Rust/C arms, or the `tree.lsrm`/`slide.lsrm` replays. `machine.rs` still restricts fixed blocks to full-width `ADD` on `v0..v7`, and `RegionCredits.lean` independently decodes bit 29 while rejecting `1D` and `v8..v15`. Four concrete testing, proof-model, and evidence gaps should be addressed:

1. **`saturated()` misses 32-bit wrap inside 4-pixel vector bodies (`check.c:154-179`)**
   - *Issue:* Despite the comment `Cross the carry on vector bodies and tails`, testing `n ∈ {16843009, 16843010, 16843011}` never wraps the running accumulator inside a 4-pixel (or 8-pixel) vector loop. Because `16843008 = 4 × 4210752` (`16843008 × 255 = 0xFFFF_FF00`), every 4-pixel body (`opal`, `jade`, `tuned`, `grouped`, `libyuv`, `tree.lsrm`) exits before `2^32`, so the carry at pixel `16843010` executes only in the scalar tail.
   - *Remedy:* Extend `saturated()` to include `n = 16843012` and `n = 16843016` so 4- and 8-pixel vector bodies cross `2^32`, alongside the tail widths.

2. **`extend` u32 length-overflow shapes are untested (`check.c:78-84`)**
   - *Issue:* `shapes()` checks `w*h` overflow for `construct` and `query`, but `extend` failure cases only perturb `n = 3` by `+1`. An `extend` implementation checking `dst.len == row.len *% 4` without rejecting `row.len > 0x3fffffff` would pass `check.c`.
   - *Remedy:* Add `row.len ∈ {0x40000000, 0x40000001, UINT32_MAX}` with wrapped `4 * row.len` lengths (`0`, `4`, `0xfffffffc`) to `shapes()`.

3. **Proof-model assumptions in `Table.lean` (`Table.lean:16-36, 44-46`)**
   - *Issue:* Consistent with the scoped claim, `Table.lean` covers only words `10..22` of `tree.lsrm`, leaving loads/stores, loop control, `v1 = 0` initialization, and the `single` tail outside the theorem. Its local `step` models registers as untyped `Nat → Nat` lane functions (implicitly assuming writer/reader lane-width agreement) and uses saturating `Nat` subtraction `(2^n + r a i - r b i) % 2^n` for `.modular` `sub`, which requires `r b i ≤ 2^n + r a i`.
   - *Remedy:* Keep these boundaries explicit; before reusing `Table.lean` on schedules using `sub` or width reinterpretation, model registers as `BitVec 128` with `BitVec` arithmetic.

4. **Minor hardware-test and reporting gaps (`vector_tests.rs:395`, `results.py` excerpt)**
   - *Issue:* `modular_vector_shapes` tests tied `Rn` (`v0, v0, v1`) on hardware but not tied `Rm` (`v0, v1, v0`) for non-commutative `sub`. Additionally, the included timing excerpt omits the `last` link order and `jade/*` ratio intervals required by LLP 0049.014.
   - *Remedy:* Add a hardware `sub v0.2s, v1.2s, v0.2s` probe (covering tied `Rm` and upper-half clearing), and publish full `first` + `last` outputs with all `jade/*` bounds.
