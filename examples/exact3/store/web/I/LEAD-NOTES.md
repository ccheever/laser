# Notes from the lead

## Seam: RunFiles and FileLayer I/O calls (published)

Import: `from "io.lsrk" import SwIo, sw_io_new, sw_io_ask, sw_io_answer, sw_io_holds, sw_io_take`.
The check copies `shared/*.lsrk` beside every program it writes and
hoists each group file's imports to the top of the joined program. See `EXPORTS.md` for the record and each function.

The form: each Rust function below becomes a loop in the adapter,
`loop { match k::sw_<name>_turn(&mut state, &mut io, reply) { ... } }`.
K fills `io` with `sw_io_ask` and returns the operation; the adapter
performs exactly that row against the host's files and answers it with
`sw_io_answer` (2 done, 3 short, 4 refused, with the host's number);
the next turn takes the answer with `sw_io_take`. The adapter keeps the
error value of a refused row and returns it when K says so. It never
chooses an operation, a file, an offset or a length.

| Row | Rust this replaces | Freed |
|---|---|---|
| store/web/src/native/runs/values.rs | `files.check`, `files.read` and `files.free` in `value`; `files.read_into`, `files.advise` and the meter in `values`, `plan_reads` and `advise`; the extent read in `resolve`; `apart` and `account` | Complete. `I/valuing.lsrk` imports `SwIo` and `SwPointer`; `oracle/adapter/values.py` runs each function as a turn loop. With only `sw_value_gather` skipped (its answer replaced by the stub's 0), `values_checks_file_length_before_allocating_value_buffers` fails: the host has no row to perform (check.sh, `negative_control.rows`). |

`values.rs` (597 lines) is freed by this seam with `shared/pointer.lsrk`.
Its `Gather` keeps only host storage: the bytes the host read for each
extent, and the rows K ordered. The six other rows waiting on this seam are in groups G, H, J and K
(SEAMS.tsv).

## Seam: Pointer and Change payloads (published)

Import: `from "pointer.lsrk" import SwPointer, sw_pointer_new, sw_pointer_decode, sw_pointer_encode, sw_pointer_bit`.
`store/web/src/native/runs/relocate.rs` (group J) can replace its own
use of `Pointer` fields with the shared record; `values.rs` already has.

## Seam: PageCache and run::Page page pins and loans (published)

Import: `from "pins.lsrk" import SwPins, SwPin, sw_pins_new, sw_pins_at, sw_pins_find, sw_pins_bytes, sw_pins_touch, sw_pins_drop, sw_pins_put`.

| Row | Rust this replaces | Freed |
|---|---|---|
| store/web/src/native/runs/read.rs | not yet: `PageCache`'s `Vec<Slot>`, `decoded` and `tick` | read.rs stays partial. The shared table's least recently used policy is the reference's, but the reference's unit tests in `tests/native_parts/cache.rs` push `Slot`s into `cache.entries` and add to `cache.decoded` directly, then read `cache.bytes()`. Those fields must stay the host's for the tests to compile and mean what they say. K already makes every decision of the cache (I/cache.lsrk); only the rows stay in Rust. |
| store/web/src/native/runs/read/chain.rs | nothing: its loans are part images and row buffers | chain.rs stays partial on Held and RowsOfPart row vectors. |

