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
| store/web/src/native/runs/hold.rs | `files.write`, `files.flush`, `files.run_extent`, `files.reserve_runs` and `files.publish_layout` of held writes and root sync | hold.rs stays partial: buffers and the part writer also wait. |
| store/web/src/native/runs/relocate.rs | the copy I/O a relocation issues through the writer | relocate.rs stays partial: file maps, the part encoder and changes also wait. |
| store/web/src/native/runs/clean.rs | the copy and page reads a cleaning slice issues | clean.rs stays partial: part loans and page callbacks also wait. |

No row is freed by this seam alone except `values.rs` (group I), which
the lead carried to complete with it and `shared/pointer.lsrk`. Its K
is `I/valuing.lsrk` and its adapter `oracle/adapter/values.py`: a
worked example of the turn loop, with K tests in
`oracle/valuing_tests.lsrk` that play the host row by row.

## Seam: Pointer and Change payloads (published)

Import: `from "pointer.lsrk" import SwPointer, sw_pointer_new, sw_pointer_decode, sw_pointer_encode, sw_pointer_bit`.

| Row | Rust this replaces | Freed |
|---|---|---|
| store/web/src/native/runs/relocate.rs | Adopted. `Pointer::decode`, `Pointer::encode` and the field reads of a moved value's pointer: `J/transfer.lsrk` decodes each row's pointer into an `SwPointer` the adapter lends (`edit p`), and `sw_transfer_copied` moves it to the copy's file and offset and writes its 20 bytes. The adapter passes K's `p` to the copy unchanged and builds no pointer of its own outside the test seeds. The state words fell from 8 to 4. | relocate.rs stays partial: file maps, the part encoder and copy I/O also wait. `Change` stays a host container of the file and signed byte count. |

## Seam: Job job storage (published)

Import: `from "job.lsrk" import SwJob, SwJobStage, sw_job_none, sw_job_flush, sw_job_merge, sw_job_valid, sw_job_takes, sw_job_inputs, sw_job_after, sw_job_stage_new, sw_job_stage_next` (only the names the file uses).
See `EXPORTS.md`. Tests: `shared/job_tests.lsrk`; `./check.sh shared`.

| Row | Rust this replaces | Freed |
|---|---|---|
| store/web/src/native/runs/write.rs | the published `Job` of a finished job and the job a holder carries | write.rs stays partial: pins, buffers and the part writer also wait. |
| store/web/src/native/runs/walk.rs | the job a walk runs for | walk.rs stays partial: the part writer and row vectors also wait. |
| store/web/src/native/runs/slice.rs | `merging()`'s job | slice.rs stays partial: the part writer also waits. |
