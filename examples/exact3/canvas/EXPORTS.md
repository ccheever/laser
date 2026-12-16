# Shared canvas K interfaces

Copy the listed file unchanged into the importing directory as a sibling
and import its public names directly. The file is self-contained: it
imports nothing. Names, field order and field types below are fixed once
published. A future layout change gets a new record name.

## List records: `list::Op`, `list::Record`

Vendor [shared/list.lsrk](shared/list.lsrk). Needed by `apple`
(`apple/canvas/commands.rs`, `session.rs`, `session_inputs_tests.rs`).
[Client tests](shared/list_tests.lsrk) import it as a sibling.

The caller owns the EC2D list bytes and the row arena. A row names its
operation and where its operands are in those bytes, so the ordered,
typed operands and the text are read in place: nothing is copied. Rows
stay valid until the list bytes are edited or released (in `apple`, until
the frame row that holds the list is consumed). A row read against other
or shorter bytes reads NaN, nothing, or `false`; it never reads outside
the bytes.

| Public item | Contract |
| --- | --- |
| `CanvasListRecord` | `op: u32, count: u32, at: u32`: Rust's `Record { op, raw }`, with `raw` the `8*count` bytes at byte offset `at` |
| `canvas_shared_records(bytes, edit rows: Arena[CanvasListRecord]) -> u64` | `list::records`. Appends one row per record in list order. Low word 0 and high word the record count when the list is well formed. Otherwise the low word is the refusal (1 shorter than the header, 2 not a canvas list, 3 version, 4 record header truncated, 5 unknown opcode, 6 wrong operand count, 7 operands truncated) and the high word the failing record's byte offset (0 for 1 to 3). 8 means the arena is full, which Rust never refuses. On any failure the rows already pushed are not to be used. |
| `canvas_shared_records_error(bytes, status: u64, edit dst: Slice[u8]) -> u32` | `Malformed`'s `to_string()`, `malformed canvas list: …`, for the status above on the same bytes. The byte count; 0 for status 0 or 8; `u32::MAX` when `dst` is short. 128 bytes always suffice. |
| `canvas_shared_op_arity(code: u32) -> u32` | `Op::arity`: the fixed operand count, 254 when variable, 255 when `Op::from_code` is `None`. |
| `canvas_shared_op_name(code: u32, edit dst: Slice[u8]) -> u32` | `Op::name`. The byte count, or 0 for a non-operation or a short `dst`. 16 bytes always suffice. |
| `canvas_shared_operand(bytes, row, i: u32) -> f64` | `Record::at(i)`. Quiet NaN when `i >= row.count` or the row does not fit `bytes`. |
| `canvas_shared_operands(bytes, row, edit dst: Slice[f64]) -> u32` | `Record::operands()` in order, as many as fit in `dst`; the number written. |
| `canvas_shared_finite(bytes, row) -> bool` | `record.operands().all(f64::is_finite)`. |
| `canvas_shared_text(bytes, row, from: u32, edit dst: Slice[u32]) -> u32` | `list::text_at(record, from)` as Unicode scalar values: each operand converted as Rust's `f64 as u32` (NaN and negatives give 0, saturating at `u32::MAX`) and kept when it is a scalar value. Writes as many as fit; returns the full scalar count, so a caller can grow `dst` and repeat. |

Operation codes are Rust's `#[repr(u32)]` discriminants of `Op` and do not
change: for example `SetTransform` 4, `FillColor` 10, `StrokeColor` 12,
`LineWidth` 14, `BeginPath` 40, `MoveTo` 41, `LineTo` 42, `QuadTo` 43,
`CubicTo` 44, `ClosePath` 45, `Fill` 50, `Stroke` 51, `FillRect` 53,
`StrokeRect` 54, `ClearRect` 55, `Font` 60, `FillText` 61, `StrokeText` 62.
A text record's string starts at operand 4 (`FillText`, `StrokeText`).

Evidence: the canvas check replays the `lend` family, one vector per
harvested list (every `list` vector), comparing each row's opcode, count
and offset, `text_at(record, 0)`, finiteness and the `Malformed` text
with Rust, and every operand read in place with the bytes at the Rust
offset. `shared/list_tests.lsrk` runs on native O3, ASan/UBSan and Pilot.
