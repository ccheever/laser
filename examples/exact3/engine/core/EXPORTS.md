# Published K of engine/core

The stable records and functions in [`shared/`](shared). Each unit that
joins `types.lsrk` gets them first, once (`oracle/join.py`, `SHARED`).
A standalone module imports them with `from "style.lsrk" import ...`
from the `shared` directory. `shared/check.sh` checks every module: three
native arms, wasm32, and Lean on native64 and wasm32.

A published record keeps its name and field layout. A change is a new
record with a new name. Functions keep their names, parameters and
meaning. New functions may be added.

## `shared/style.lsrk`: the computed style (`style_ir.rs`, `ComputedStyle`)

A computed style is one row of 232 u32 words. The header of
[`style.lsrk`](shared/style.lsrk) gives the word layout and the box
property numbers. The box numbers are `StylePropId` values.

### Records

| Record | Fields | Stands for |
| --- | --- | --- |
| `CoreStyleValue` | `tag, a, b, c: u32` | `StyleValue` as the portable style wire's words (`style/oracle/values.rs`, `words`) |
| `CoreTextStyle` | 20 u32 fields, words 0..19 of a row | `ComputedStyle` text, ink, direction, appearance, opacity and flags |

### Functions

| Function | Rust it replaces |
| --- | --- |
| `core_computed_words() -> u32` (232) | the row size, `CORE_COMPUTED_WORDS` in `style/computed.lsrk` |
| `core_computed_last_box() -> u32` (52) | the last box property, `MARGIN_LEFT` |
| `core_computed_text(row) -> CoreTextStyle` | reads of `font_size`, `text`, `color`, `dark`, `direction`, `appearance`, `opacity_u8`, `named`, `inset_hidden` |
| `core_computed_set_text(edit row, t) -> bool` | writes of the same fields |
| `core_computed_box(row, p) -> CoreStyleValue` | reads of a box field (`width`, `limits`, `padding`, `border_style`, ...) |
| `core_computed_set_box(edit row, p, v) -> bool` | writes of a box field |
| `core_computed_default_box(p) -> CoreStyleValue` | box `p` of `ComputedStyle::default()` |
| `core_computed_begin(edit row) -> bool` (ABI) | `ComputedStyle::default()` |
| `core_computed_painted(row, side) -> u32` (ABI) | `ComputedStyle::painted_border()[side]`, as f32 bits |
| `core_computed_marked(row, p, implied) -> bool` | the `written` mask and the implied bits |
| `core_computed_same(a, b) -> bool` | `ComputedStyle == ComputedStyle` on the row (the caller compares token entries) |
| `core_computed_copy(src, edit dst) -> bool` | `ComputedStyle::clone` of the row |

(ABI) marks a function the host may call. The others are reachable from K only.

### Adopted by

- geometry: `geometry/box_style.lsrk` holds `BoxStyle`'s style as a row
  (`layout_seam/eligibility.rs`). See [LEAD-NOTES.md](LEAD-NOTES.md#geometry).
