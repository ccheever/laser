# LLP 0038, Visual cells — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the first visual cell port, the proposed clipping revision and Rust comparisons. See LLP 0038 for the final changes and measurements.
**Input:** Laser-Cells.bFeIfa/panel/cells.txt, SHA-256 3af8c62266f9da3754c70709c10929eb9e36fa3f76e4553d4a035aaaccd34b6d

**Disposition: revise.** Batching earns its keep (−6 to −13% against prior on justify and refit in every operation), but nothing here is a K win. All pipeline comparisons against aligned and call are open, and the kernel loses to matched Rust in all 12 section rows. Read only; nothing run.

**What the data says**
- Section medians decompose roughly as: K pays ~4.5 ns fixed per call over inline Rust (~1 ns over `inline(never)`), matches Rust's marginal cost per cell in the simple and text columns, and pays ~2.3 ns extra per corrected singleton. That supports the conversion hypothesis. Section excludes gathering, so it cannot test wide rows.
- Hyphen's +11% against prior is self-inflicted: `hyphen_end.is_none()` blocks fusion while every cell still pays for a window.
- K trends slower than solo wherever windows hold one cell (hyphen +3 to +5.5%, shallow, nested). Likely cause: zeroing 768 bytes of `input` per call.
- 441–587 of 617–647 captured windows end on a plain empty cell.

**Correctness**
- Step accounting, cursor-dependent `justification_end`, same-credit panics and free order match the original.
- Signed zero: K's `start<lo` keeps `+0.0` where Rust `min` on arm64 returns `-0.0`. Tests compare with `==`, hiding it.
- `find_ends` now runs once per window; nothing asserts it is inert during Emit.
- The `step()` shim passes zero remaining, so those tests never fuse.
- The three carry branches are exclusive only through earlier validation.

**Rust comparisons**
- Section ship and prior are the same `matched.rs` as aligned: one comparison tallied three times.
- Single-cell K against solo is identical work yet reads +3.4 to +6.1%, so the repeat floor understates build bias.
- Method says widths differ per cell; `section.rs` holds them constant and has no atomic, non-text empty or multi-glyph tail.
- The attached `select.sh` builds from `final/`; record source hashes.
- Capture coverage has zero text, hanging, atomic and snapped rows; boxes has none.

**Final revision**
Removing the gate is right. It still makes one K call per singleton and re-derives the hyphen index, byte and source start each time; hoist them per line.

**Adoption blockers**
- No primary row has rank 14 ≤ 0 against both controls at both links. Single–end rows are up to +32% against ship from earlier stages.
- Shared host, no stack high-water, no arithmetic postcondition.

**Tests**
1. Bit-exact fuzz of K, matched and the original per-cell path: ±0, NaN per field, saturation, every split and row mode.
2. Entry `remaining` 0–24: identical spent, poll results and allocator event order against prior.
3. Hyphen: ligature across the hyphen, RTL, snapped justified hyphen, boxed, discontinuous sources.
4. Assert `find_ends` false in Emit; poll-driven `step()` tests.
5. Independently rebuilt K as A/A; correction-path disassembly; boxes coverage.

**Beating both controls**
- Fuse plain empties as one-step interior rows.
- Bypass the arrays for one-row windows.
- Halve the row: one flag word, with `share` and snap edges as scalars.
- Replace the correction's float round trip with saturating integer subtraction.

**Language**
- Propose `else if` now.
- Propose saturating `f64→i32` and `i32` subtraction intrinsics once disassembly confirms the cause.
- Defer flag fields and zipped columns.
