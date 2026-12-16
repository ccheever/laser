# Fields: node property records and carried columns

Run `./fields/check.sh` from the core directory with the environment in the
[crate README](../README.md). `./fields/check.sh vectors` stops after the Rust
harvest, `test` after the seeded mutations, `mutate` runs `kmutate` over the
three sources. Only a full run writes `evidence.json`.

The group ports `src/scene_delta_columns.rs`, `src/scene_delta_properties.rs`,
`src/scene_delta_styles.rs` and `tests/columns.rs` (1,477 Rust lines).

## What K owns

- `columns.lsrk`: the column value rule (`core_column_accept`): which operand a
  column of each kind takes, including the exact 64-bit integer test and the held
  float bits. A column set is one immutable K byte record in ordinal order:
  `u32` count, `u32` text bytes, 12-byte rows (`u16` ordinal, kind, zero, `u64`
  word) and the string bytes in row order. Fixed rows give the same binary search
  as Rust's `binary_search_by_key`, and the layout is canonical, so equal sets are
  equal bytes. `core_columns_write` builds the next set (or reports unchanged,
  none, short destination or malformed input). K also validates, looks up, reads
  rows and flags and encodes the wire, including Rust's `u16` cast of the count.
- `properties.lsrk`: a node's whole field record as K bytes: a 16-bit mask
  (role, level, 13 strings, sections), a section byte, the present words and
  strings, then the choice, carried-column and choice-pair sections.
  `core_fields_update` is `PropertyStorage::update` for every `PropertyWrite`:
  it keeps the current record for an equal write, gives no record when the last
  field goes, and otherwise builds the next record. Every reader (`role`,
  `heading_level`, `string`, `style_choice`, `style_choice_pair`, `flag`), the
  wire size and the encoding are K. The wire's section byte is the OR of the
  section bits 1, 2 and 3 as Rust writes it, so K keeps its own injective flag
  byte inside the record (see research below).
- `display.lsrk`: `navigation_mode`, `Field::border`, `unsets_on_refusal`, the
  role binding (Unicode `trim` blank test and the first ASCII-whitespace word
  equal to a product token ignoring ASCII case), the publication plan of
  `Field::publish_selected` (which write a binding makes for each operand, and the
  name index change after it), `authored_role`, the image source kind and symbol
  offset, the heading test of `display_fields` and `paint_position_for`.

## What Rust or the host still owns

- The session's shared text handles (`Text`) that a reader lends, and the pooled
  handle (`Pool<Retained>`) that shares one record between readers. K decides
  presence and content; the adapter keeps the handle beside the K bytes.
- The product link's callbacks: the number formatter, the journal line of a
  refused column and the text interner. K returns `CORE_COLUMN_FORMAT` or
  `CORE_COLUMN_INTERN` where Rust calls them.
- The session writes a publication plan names (`Turn::set_text`, `set_role`,
  `set_style_value` and so on), style literal resolution and typography. Those
  belong to the session, style and fonts groups.
- Memory for each record and set: the adapter sizes a buffer from K's reported
  length and K fills it.

## Public items and their K counterparts

| Rust | K |
|---|---|
| `columns::Kind`, `Value` | kind codes `CORE_COLUMN_*`, row kind and word |
| `columns::Set::{rows, get, same, bytes, encode}` | `core_columns_row`, `core_columns_find`, `core_columns_same`, `core_columns_wire_size`, `core_columns_encode` |
| `columns::link` value rule | `core_column_accept` |
| `columns::link` write | `core_columns_write` |
| `Staged::apply` | `core_columns_write` then `core_fields_update` op 7 |
| `Properties::{role, heading_level}` | `core_fields_word` |
| `Properties::{string, owned}` | `core_fields_string` |
| `Properties::{style_choice, style_choice_pair}` | `core_fields_choice`, `core_fields_choice_pair` |
| `Properties::{carried, flag}` | `core_fields_columns`, `core_columns_flag` |
| `Properties::{bytes, encode}` | `core_fields_wire_size`, `core_fields_encode` |
| `Properties::navigation_mode` | `core_fields_navigation_mode` |
| `PartialEq for Retained`, `Fields` | `core_fields_equal` |
| `PropertyStorage::update`, `Choice`, `ClearChoice`, `ChoicePair`, `ClearChoicePair` | `core_fields_update` ops 0 to 7 |
| `Field::{border, unsets_on_refusal}` | `core_field_border`, `core_field_unsets_on_refusal` |
| `Field::set_string`, `publish`, `publish_selected` | `core_field_publish`, `core_field_blank`, `core_field_role` |
| `DisplayFields::authored_role` | `core_fields_authored_role` |
| `TextNode::{display_fields (heading), image, paint_position_for}` | `core_fields_heading`, `core_fields_image_kind`, `core_fields_paint_position` |

## Evidence

`oracle/main.rs` links the unmodified crate and writes the public vectors: the
value rule over every kind and 430 operands (special floats and seeded bits),
151 sequences of column writes through the product link (the first is the law
test's own sequence), navigation modes, all 1,200 border property and written
pairs, every binding's refusal rule, the authored role grid, 621 role bindings
through a real session, and every binding with every operand and selection
through a real turn and name index. `oracle/probe.rs` is appended to a scratch
copy of the unmodified sources and drives `PropertyStorage::update` itself over
240 seeded sequences of every write kind, recording the encoded record and every
reader after each write. The K replay checks all of them on the three arms, and
the edge tests cover malformed records and sets, short destinations and both
sides of each guard. The adapter in `oracle/adapter/` is scaffolding (columns
232 lines, styles 178, properties 556, setup 13); the oracle is `main.rs`,
`probe.rs` and the `*tests.lsrk` replays. None of it is counted as ported.
