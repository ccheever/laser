# exact-loop CLI

The group interface below follows [PLAN](../PLAN.md). Each invocation owns
its words and output loans until it publishes a response or releases them
on refusal. Text lives in a validated UTF-8 pool. A packed span carries
start in the upper 32 bits and length in the lower 32. OS paths stay opaque.

| Rust at the pin | K interface | Owner |
| --- | --- | --- |
| measure::measure (public) | lo_cli_project, lo_cli_step operation 2, lo_cli_pending, lo_cli_batch | Measurement job owns the requested and deduplicated rows, blocking reader, five samples, budgets, write decision and publication order. |
| measure::selections (public) | lo_cli_step operation 3 | Selection job requests the catalog and budget report. |
| measure::selection_report | lo_cli_margin, lo_cli_selections | K validates and publishes the margin, then orders path indices. Units owns the catalog and report rows. |
| measure::reading | lo_cli_reading | Reading job selects prepare, build and checks, accounts CPU and elapsed time and stops on failure. |
| measure::format_drift | lo_cli_drift | K counts unique file names, checks errors and writes the suffix. |
| measure::FIELDS | lo_cli_field | Row editor orders keys and preserves decoration. |
| main::execute, USAGE | lo_cli_step operations 1 and 5 | Invocation owns option values, operation selection, callback order and refusals. |
| main::UnitCost, largest_unit_costs | lo_cli_rank | K combines attempts in invocation scratch and publishes three or fewer ranked entries. |
| main::report_landing | lo_cli_landing | Invocation owns duration arithmetic, ordering and diagnostic bytes. |
| main::main | lo_cli_finish | K selects diagnostic, stdout and exit status. Host performs I/O. |

The binary has no public Rust functions. The two test files stay in Rust.
The table identifies responsibilities by entry point. [Coverage](coverage.csv) records
which parts have executable evidence. Queue and dispatch are separate
producers. The adapter calls their pinned Rust operations.

## Invocation and scratch

Stage the seventeen [fragments](order) as one module. Keep the base sources
and the lead's declarations separate from the CLI. In a standalone build
[stage.py](oracle/stage.py) joins the four unchanged base files into one
provider. The combined driver uses the same names and a larger provider.
The standalone build also stages unchanged copies of the shared types
and unit catalog. Its check compares them with the lead's current files.
There is no dependency on exact-piece-table in these four Rust files.

Pass the same input, operation and state allocation through a call. Action
0 starts, 1 resumes and 2 cancels. The first 16 words are the request and
progress from [PLAN](../PLAN.md). Each operation issues at most one request
at a time. Match sequence, handle and generation in the six completion
words. A mismatch leaves the pending request in place. Inspect word 11 on
a zero return. Status 4 still needs the original completion. Word 13 counts
issued attempts, 12 counts bytes acknowledged by successful writes and 15
retains the first refusal. Cancel discards unpublished scratch. The host
finishes synchronous effects and owns their OS handles, including cleanup
of children in process and dispatch. K holds no borrowed pointers across a
return. The all-ones u64 is a missing private span. Writers count through
short loans and publish only on fit. The largest supported output is
0xfffffffe bytes, reserving 0xffffffff for overflow.

| Operation | Input and private state | Host requests |
| --- | --- | --- |
| 1 parse, 5 execute | UTF-8 arguments, each terminated by NUL. Reserve 42 words plus one per argument. Words 16–22 hold phase, command, cursor, operation span, two budgets and mode flag. Words 23–33 hold root, cache, deny, base, range, remeasure, branch, owner, override, message and message file. Words 34–38 hold pruning, tier and presence, margin and presence. Word 39 counts list spans at 42. Words 40–41 hold the current key and value. | Execute requests current directory (17). Both request message reads (3) and tier lookup (20, tag 12). Execute requests one final callback (20, tags 1–11 in parse.lsrk). |
| 2 measure | Little-endian u64 flags (check bit 0 and overflow checking bit 1), ID count and catalog count, ID spans, then five words per unit for ID, prepare, check, source and gate. Text follows. Words 16–20 track phase and cursors, 21–27 hold readings, maximum and budget. Words 28–35 track failures, recipient and file cursors, unique commands, current ID and overflow policy. Reserve one index per requested ID and one per catalog row at word 36. | Callback tags 20–23 request dependency setup, load, reading and implicit publication. Completion words 1 and 5 supply processor ms and success. Read tag 24 edits a row. Write tag 25 acknowledges the file byte count in word 5. |
| 3 selections | Three u64 words give presence, requested and configured margin. Word 16 publishes the checked margin. | Tag 26 requests the unit budget projection. K orders row indices and renders selection JSON. |
| 4 landing | Pure functions. Rank rows carry a span and three costs. Lend at least one hash slot and three total words per attempt, plus twelve output words. | No step call. K returns up to three indices with totals. The host looks up verdict data and prints the diagnostic bytes. |

## Paths and verdicts

`lo_cli_paths` takes cwd, HOME, EXACT3_GATE_CACHE and EXACT3_PRIVACY_DENY
as opaque Unix bytes. Presence bits 1, 2 and 4 distinguish absent and
empty environment values. Four local LoSpan rows publish root, cache,
deny and base in one backing loan. A short loan publishes no spans.
`lo_cli_queue` takes wall ms, run and reuse counts, raw ref_update bits,
three words per miss and five per attempt. K converts LoUnitTime values,
aggregates repeated names, ranks costs and emits the entire stderr stream.
The test-only Rust UnitCost struct remains for the original binary test.

## Measurement storage

The Rust reader lends the same five-count catalog transport as the units
group. The adapter borrows its unchanged report_data.rs in the disposable
budget module. K loads LoCatalogUnit, package, copy, label and number
arenas, validates request spans and writes the five columns used by the job.
The CLI uses K's gate test and keeps the same row indices as the reader.

* `lo_cli_pending` keeps one span per first file occurrence. Index words
  0 and 1 publish bytes used and the current write span. Words 2–6 ask
  for draft, decoded text, event, pending file and index capacity. K
  rechecks fresh file bytes on each read and applies repeated edits to
  the retained draft. It compacts other drafts on replacement.
* `lo_cli_batch` validates and trims loads, retains the five load spans,
  collects measurement and failure rows and writes the final JSON.
  Book words 0–2 hold used bytes and two counts, 3–7 hold load spans
  and 8–10 request storage for bytes, rendering and the book. The
  remaining words reserve one measurement per unit and five failures
  per requested ID. Status 3 on either entry requests growth and retry.
* `lo_cli_selections` builds sort keys from price rows and emits the
  ordered report in one call. A nonzero upper word asks for a larger
  scratch loan. The lower word gives the required report length.

## Remaining Rust

Rust still loads Units and supplies its budget report, gate and artifact
classification, environment, child processes, OS handles, file I/O and
clocks. It performs the calls to the missing queue, dispatch and checks
providers. Rust builds GateOptions and SubmitOptions, maps Tier and
Pruning and serializes upstream verdicts, including summary filtering
and the hourly record path. K writes measurement, selection and CLI
error JSON. The Rust public APIs still require serde_json::Value.
See [research](research.md) for the TOML limitations. The test-only
historical reader compares K priority with the original Rust helper.
The two ignored workloads still require real dispatch.

The 1,525 production K lines exclude 708 handwritten Rust adapter lines
and the oracle. The oracle contains 1,230 other Rust lines, 1,007 Python
lines, 1,089 K fixture and test lines and 14 JavaScript lines. These physical
counts omit generated bindings, captured data and vendored base and shared code, the borrowed units transport and reproducers.

## Reproduction

Run `bash check.sh` with LASER, LASER_LEAN_CHECK, K_PIN, EXACT3_PIN,
RUST_TREE, CARGO_TARGET_DIR and LASER_CACHE_DIR set. Use the pinned Rust
toolchain. The check builds Lean native and Wasm artifacts, regenerates
the Rust answers in scratch, compares them to the committed vectors, tests
all three arms and Wasm, verifies the mutation records and runs the binding
controls and focused Rust suites. The sweep archive records the
compiler pin of each run. The check verifies hashes of the replay driver,
applicable K, vectors, vendor files and results before reusing a sweep. See [evidence](evidence.json).

`bash check.sh full` also runs the whole non-ignored exact-loop suite
on indexed disposable stock and adapter copies. It records exit codes
and failures in oracle/full.json and compares the failure sets. This
expensive comparison is separate from the focused differential gate.
There is no dependent at the pin. Neither suite establishes rung 3.

`bash check.sh bench` times the 32-attempt confirmation case in main.rs
including adapter allocation. Runs alternate optimized Rust and K in
one process. Separate child runs supply peak process memory.
