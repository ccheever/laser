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

## `shared/journal.lsrk`: the journal's undo log (`journal.rs`, `TxnJournal`)

K keeps the log: the stamp of the turn and of its innermost scope, the
heads and keyed marks, and each record's tag, key, image word and the mark
it displaced. Each writer keeps its typed preimage (a ticket, a keyed
collection, a layout row) in its own stack at the record's index. The
header of [`journal.lsrk`](shared/journal.lsrk) gives the host words:

| Words | Layout |
| --- | --- |
| a touch stamp, 3 | turn low, turn high, watermark |
| the journal, 9 | the stamp, the heads mark, the keyed mark |
| a record, 7 | tag, key low, key high, image, previous stamp |

Tags 0..17 are the `Undo` variants in declaration order (ticket, keyed,
binding, demand, layout, layout page, body, named, insets, environment,
font viewport, inset reader, style, heads, meta page, meta, node page,
node). Tag 18 is a K layout row's state (the layout group's rows). A tag's
mark class is fixed:

| Class | Tags | The mark |
| --- | --- | --- |
| journal | heads, keyed | the journal's own, in its words |
| column | meta, node, layout | the slot's, three words the host passes |
| carried | demand, layout K | kept by its writer, passed with the record |
| none | the rest | none: every change is recorded |

### Records

| Record | Fields | Stands for |
| --- | --- | --- |
| `CoreDedupStamp` | `value: u64` | `DedupStamp` |
| `CoreTouchStamp` | `turn: CoreDedupStamp, watermark: u32` | `TouchStamp` |
| `CoreUndo` | `tag: u32, key: u64, image: u32, previous: CoreTouchStamp` | one `Undo` without its preimage |
| `CoreTxnJournal` | `stamp, head_mark, keyed_mark: CoreTouchStamp, limit: u32` | `TxnJournal`'s stamp and own marks; `limit` bounds a K arena |

`CoreDedupStamp` and `CoreTouchStamp` moved here from `types.lsrk`
unchanged. `CoreUndo` and `CoreTxnJournal` moved here from
`protocol/journal.lsrk` unchanged.

### Functions

| Function | Rust it replaces |
| --- | --- |
| `core_journal_begin(edit state, turn) -> bool` (ABI) | `TxnJournal::begin` |
| `core_journal_scope(edit state, watermark) -> u32` (ABI) | the stamp's watermark swap in `TurnScratch::mark` and `reset` |
| `core_journal_first_touch(state, mark, tag) -> bool` (ABI) | the first-touch tests of `before_heads`, `before_keyed` and `first` |
| `core_journal_note(edit state, edit mark, tag, key, image, edit record) -> bool` (ABI) | building each `Undo` and moving its mark (`record`, `before_*`) |
| `core_journal_undo(edit state, record, edit mark) -> u32` (ABI) | the mark restores and the tag dispatch of `replay_step` |
| `core_journal_touched(state, mark) -> bool` (ABI) | `TxnJournal::node_touched` |
| `core_journal_work(length, start, budget) -> u64` (ABI) | the bounds of `replay_step` |
| `core_journal_first(turn, mark, stored_turn, stored_mark) -> bool` (ABI) | `TouchStamp != TouchStamp` |
| `core_journal_class(tag) -> u32` | the mark class above |
| `core_journal_stamp`, `core_journal_new`, `core_journal_fresh` | `TouchStamp` construction, `TxnJournal::default` with `begin`, and inequality |
| `core_journal_read_stamp`, `core_journal_write_stamp`, `core_journal_read`, `core_journal_write`, `core_journal_record`, `core_journal_write_record` | the host words of a stamp, the journal and a record |

### Adopted by

- protocol: the adapter's `TxnJournal` keeps K's records and words beside
  each writer's preimage (`protocol/oracle/adapter/journal_impl.rs`). See
  [LEAD-NOTES.md](LEAD-NOTES.md#seams-the-journals-undo-log-sharedjournallsrk).
