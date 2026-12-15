# Stable K in `shared/`

Records and functions other groups and crates may import. A published
record keeps its name, fields and field order; a change is a new record.
Each module's tests are `shared/M_tests.lsrk`; `./check.sh shared` runs
them on both targets, verifies both with Lean and sweeps every fault
`kmutate` seeds into the module. Results are in `shared/evidence.json`.

Import from a group file as `from "../shared/io.lsrk" import SwIo, ...`.

## `shared/io.lsrk`: one request K makes of the host's files

Seam: RunFiles and FileLayer I/O calls (callback). State: published.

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
