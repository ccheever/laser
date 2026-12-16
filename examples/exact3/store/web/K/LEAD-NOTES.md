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
| store/web/src/native/runs/mod.rs | `files.read`, `files.layout` and `files.run_extent` of open and first use | runs/mod.rs stays partial: session tables, observation projections and job storage also wait. |

No row is freed by this seam alone except `values.rs` (group I), which
the lead carried to complete with it and `shared/pointer.lsrk`. Its K
is `I/valuing.lsrk` and its adapter `oracle/adapter/values.py`: a
worked example of the turn loop, with K tests in
`oracle/valuing_tests.lsrk` that play the host row by row.

## Seam: Job job storage (published)

Import: `from "job.lsrk" import SwJob, SwJobStage, sw_job_none, sw_job_flush, sw_job_merge, sw_job_valid, sw_job_takes, sw_job_inputs, sw_job_after, sw_job_stage_new, sw_job_stage_next` (only the names the file uses).
See `EXPORTS.md`. Tests: `shared/job_tests.lsrk`; `./check.sh shared`.

| Row | Rust this replaces | Freed |
|---|---|---|
| store/web/src/native/runs/mod.rs | `runs::Job` (the observed kind) and the `maintenance::Job` values `Maintenance` carries: `SwJob.kind` is the reference's `from_kind`. | mod.rs stays partial: I/O, file maps and counts also wait. |
