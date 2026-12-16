# Stable K in `shared/`

Records and functions other groups and crates may import. A published
record keeps its name, fields and field order; a change is a new record.
Each module's tests are `shared/M_tests.lsrk`; `./check.sh shared` runs
them on both targets, verifies both with Lean and sweeps every fault
`kmutate` seeds into the module. Results are in `shared/evidence.json`.

Import from a group file as `from "io.lsrk" import SwIo, ...`: K
imports only a sibling file, so the check copies every module in
`shared/` beside each program it writes and hoists each group file's
imports to the top of the joined program, one line per module. An
unused imported name is an error (LSR0202), so import only what the
file calls. A group file must not declare a record of the same name.

## `shared/io.lsrk`: one request K makes of the host's files

Seam: RunFiles and FileLayer I/O calls (callback). State: adopted by
`store/web/src/native/runs/values.rs` (I/valuing.lsrk).

| Item | Form | Meaning |
|---|---|---|
| `SwIo` | `pub record` | `op: u32, file: u32, offset: u64, length: u64, answer: u64, tag: u32, count: u32, state: u32`. 48 bytes on both targets. |
| `sw_io_new() -> SwIo` | create | A free row. |
| `sw_io_ask(edit r: SwIo, op, file: u32, offset, length: u64, tag, count: u32) -> bool` | edit | Asks for one operation. False and no edit for op 0 or a row still asked. |
| `sw_io_answer(edit r: SwIo, state: u32, answer: u64) -> bool` | edit | The host's answer: 2 done, 3 short, 4 refused. False and no edit for any other state or a row not asked. |
| `sw_io_holds(r: SwIo, op, tag: u32) -> bool` | find | Whether the row is asked or answered for `op` at `tag`. |
| `sw_io_take(edit r: SwIo) -> u32` | edit | The answered state, freeing the row; 0 for a row asked or free. |

States: 0 free, 1 asked, 2 done, 3 short, 4 refused. Operation codes
belong to the module that asks. The host performs exactly the row: it
never chooses an operation, a file, an offset or a length.

Rows cross to the host one at a time (`edit r: SwIo`) or as a
`Slice[SwIo]` the host holds. Under 335a4d45 K cannot build an editable
`Slice[SwIo]` of its own (BLOCKERS.md, "Slices of a shared record"), so
every function here takes a single row and is tested in K.

## `shared/pointer.lsrk`: where a value kept apart lies

Seam: Pointer and Change value pointers (payload). State: adopted by
`store/web/src/native/runs/values.rs`, whose Rust `Pointer` is now
`pub(crate) type Pointer = k::SwPointer`.

| Item | Form | Meaning |
|---|---|---|
| `SwPointer` | `pub record` | `file: u32, offset: u64, length: u32, checksum: u32`. Rust gets `#[repr(C)]` with derives Copy, Clone, Debug, Default, PartialEq. |
| `sw_pointer_new() -> SwPointer` | create | All fields zero. |
| `sw_pointer_decode(b: Slice[u8], edit p: SwPointer) -> bool` | edit | Decodes exactly 20 bytes, each field little-endian in field order. False and no edit for any other length. |
| `sw_pointer_encode(p: SwPointer, edit b: Slice[u8]) -> bool` | find | Writes the same 20 bytes. False and nothing written for any other length. |
| `sw_pointer_bit(p: SwPointer) -> u64` | find | The value file's bit in a part's set of value files, `1 << (file & 63)`. |

A record passed by value to an export arrives in Rust as `&SwPointer`.
The referenced-byte `Change` stays a host container of what K decided
(file and signed byte count, from `sw_value_change`) and its key bytes.

## `shared/pins.lsrk`: pinned pages in rows K keeps

Seam: PageCache and run::Page page pins and loans (storage). State:
adopted by `store/web/src/run.rs` (D/cache.lsrk, a run's index pages
under the clock).

The host lends a `Slice[u64]`; row i is words 4i to 4i+3: file,
offset, bytes charged and mark, in (file, offset) order. The host
keeps each page's loan at its row's index and moves loans only as a
turn says. A turn returns `(op << 32) | index`: 0 ready, 1 remove the
loan at index, 2 insert the page's loan at index, 3 refused (the page
is not kept), 4 lend more words and call `sw_pins_grow`, 5 the clock
passed the row at index: call again.

| Item | Form | Meaning |
|---|---|---|
| `SwPins` | `pub record` | `count, slots, allocated, hand: u32; width, held, limit, tick, steps: u64`. The table's header. |
| `SwPin` | `pub record` | `file: u32, offset, bytes, mark: u64`. One row read out. |
| `sw_pins_new(slots: u32, width, limit: u64) -> SwPins` | create | Empty. Once the first page is put under the least recently used policy, the table charges `slots*width` bytes for its room. |
| `sw_pins_at(h, t, i) -> SwPin` | find | Row i, or a zero row past the last. |
| `sw_pins_place(h, t, file, offset) -> u32` | find | The first row at or after the place. |
| `sw_pins_find(h, t, file, offset) -> u32` | find | The row of the place, or 4294967295. |
| `sw_pins_bytes(h) -> u64` | find | `allocated*width + held`. |
| `sw_pins_oldest(h, t) -> u32` | find | The first row of the smallest mark. |
| `sw_pins_touch(edit h, edit t, i) -> bool` | edit | Least recently used: the next tick (wrapping to 0 after the last) marks row i. |
| `sw_pins_use(h, edit t, i) -> bool` | edit | Clock: marks row i. |
| `sw_pins_drop(edit h, edit t, i) -> bool` | edit | Removes row i. |
| `sw_pins_put(edit h, edit t, file, offset, bytes) -> u64` | edit, turn | Least recently used: removes a row at the same place, then the oldest while full or over the limit, a turn each; refuses a page that does not fit an empty table; inserts with the next tick. |
| `sw_pins_trim(edit h, edit t, bytes, limit) -> u64` | edit, turn | Clock: until `bytes` more fit under `limit`, the hand looks at one row a turn, a step: a marked row is cleared and passed (5), a clear one removed (1). |
| `sw_pins_clock(edit h, edit t, file, offset, bytes, limit) -> u64` | edit, turn | Clock: trims, asks for room when every row is taken, inserts marked; the hand stays on the row it had reached. |
| `sw_pins_limit(edit h, limit) -> bool` | edit | Sets the limit. |
| `sw_pins_grow(edit h, t, slots) -> bool` | edit | Rows the words now lent hold; never fewer than the table has. |

Every function refuses (false, 0, 4294967295 or turn 3) when the
words lent hold fewer than `slots` rows or the table has more rows
than slots. The lookup is a linear scan: a binary search's split is
an equivalent fault to kmutate (any split in range finds the same
row), so the published form keeps the scan until a measurement says
otherwise.
