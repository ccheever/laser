# Notes from the lead

## Seam: RunFiles and FileLayer I/O calls (published)

Import: `from "../shared/io.lsrk" import SwIo, sw_io_new, sw_io_ask, sw_io_answer, sw_io_holds, sw_io_take`.
The join hoists each group file's imports to the top of the joined
program. See `EXPORTS.md` for the record and each function.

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
| store/web/src/native/runs/hold.rs | `files.write`, `files.flush`, `files.run_extent`, `files.reserve_runs` and `files.publish_layout` of held writes and root sync | hold.rs stays partial: buffers and the part writer also wait. |
| store/web/src/native/runs/relocate.rs | the copy I/O a relocation issues through the writer | relocate.rs stays partial: file maps, the part encoder and changes also wait. |
| store/web/src/native/runs/clean.rs | the copy and page reads a cleaning slice issues | clean.rs stays partial: part loans and page callbacks also wait. |

No row is freed by this seam alone except `values.rs`, whose other
waits are its own `Gather` storage and `Pointer` and `Change` payloads.
