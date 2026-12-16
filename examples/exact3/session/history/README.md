# Session history

The reader borrows a single resident generation. It cannot run a turn or
advance a checkpoint. Payload references are one-based within that loan.
A zero optional reference means absent, even when the underlying ticket,
generation, arrival or node has value zero. See [the lead plan](../PLAN.md).

| Rust surface | K interface | State, publication and release |
|---|---|---|
| Between::Call, Resize, ResetPresentation | SesBetween, ses_between_new | The resident appends the descriptor with its op, optional arrival and edit references. It drops the suffix on restore. |
| SourceEdit::Declaration, Argument | ses_history_source, SesResult | An edit owns the place and optional argument replacement together until retirement. |
| Between::call, edit | ses_between_call, ses_between_edit | The reader lends the selected reference for this call only. |
| State::layout | ses_history_find, ses_history_layout | Resolve and absorb each find before reading the scene. Stage measurements privately, publish all after the last success. |
| State::answer_report | ses_history_report, ses_history_match | Search only new turns, taking the first matching delivery. Engine owns detail. |
| State::answer, land | ses_history_answer, ses_history_land | State owns authorization, outstanding work, journal and admission callback. Charge admitted replies once. A refused delivery can still advance the engine. |
| State::test_delivery | ses_test_delivery | Lend held work, publish it after an admitted verdict. |
| State::record, edited, recorded, input | ses_record, ses_history_input, ses_history_commit | Scan journal and between-turn rows in order. Resolve provenance only for selected rows and borrow prior turn context for edits. |
| State::abandoned_requests | ses_history_abandoned | Project omitted releases before the resident transfers them to archive. |
| State::why, abandoned_reference | ses_why, ses_history_reference | Classify a subject before querying archive or current provenance. An exact qualified test ID can shadow an archived generation. |
| shown_node, State::node, absent, state | ses_history_shown, ses_history_mount, ses_history_write, ses_history_state | Keep scene order, latest mount and reverse turn order for writes. Exclusion reads borrow the same record. |
| request, is_edit, declared_target | ses_history_request, ses_history_is_edit, ses_history_declared | A door refusal can be superseded. A completion or cancellation closes the request. |

The table names the intended interface. [Coverage](coverage.csv) records
what has run. No shipping Rust changes. Use `./check.sh` for a fresh
oracle and integration, `./check.sh replay` for frozen tests and
`./check.sh bench` for paired samples. Build products go to CARGO_TARGET_DIR.

## Measured coverage

[Evidence](evidence.json) supports four partial source files and four
replayed test files at rung 2, covering 1,588 assigned lines. The two
remaining test files total 613 lines. The strict check exits 1. Stock
and linked session runs each had 432 passes, 11 failures and 76 ignored
tests. Four failures are in record_cli. The cfg-only dialogs fail to
compile at the pin. The dependent passed all 14 tests in both runs.
See [the joined build](joined.json) for the sibling boundary checks.

## Reader boundaries

The four source paths are partial. K constructs and selects between-turn
descriptors, stages layout values, chooses delivery actions, locates
record boundaries, chooses inputs and commits, parses subjects, orders
archive decisions and resolves request settlements. `ses_history_state`
selects the launch or last write and all prior citations. Record ranks
keep entries with the same turn distinct. K writes the selection into
a caller loan and returns its initialized length. Discard the loan on a
capacity error. A nonempty selection uses zero-based ranks.

The scratch adapter still owns typed Rust projections, allocation of the
loan buffers, diagnostic text and payload formatting. It uses the resident
engine, held work, checkpoint, mount and journal collections, scene
producer, declaration and detail lookups, archive and admission callback.
No reference survives its reader. The projection of writes keeps the
exact UTF-8 bytes in one pool. The public Rust API still owns the returned
strings, nested lists and errors. The joined trials call the sibling K
archive and sources modules directly. The isolated Cargo trial uses the
stock owners of both. A full replacement still needs those live loans
from the resident and the typed session API.

## Checks

Use the pinned Laser and Rust toolchains in the environment described in
[PORTING.md](../../PORTING.md). Set `RUST_TREE` to the reference checkout,
`EXACT3_PIN` and `K_PIN` to the two revisions, `LASER` and `LASER_LEAN_CHECK`
to the binaries, and `LASER_CACHE_DIR` and `CARGO_TARGET_DIR` to private
scratch locations. Use a short parent directory for Cargo's target so
the CLI socket names fit. The check keeps generated bindings and its
workspace under that target. It never installs an adapter into the pin.

| Command | Scope |
|---|---|
| `./check.sh` | Compare vendored bytes, verify with Lean on both targets, rebuild, harvest and compare frozen observations, test all arms and seed faults. Run stock, linked, the dependent, conditional dialogs and bypass probes. Write evidence and return nonzero on any failed gate. |
| `./check.sh replay` | Use only the frozen vectors and the three laser test arms. |
| `./check.sh sweep` | Run the same cases as Wasm for a mutation copy. Set SES_TYPES to the absolute path to the lead's types.lsrk when copying this directory alone. |
| `./check.sh k-only` | Verify, build, run the four arms and directed mutations without the Rust tree. |
| `./check.sh joined` | Assemble the lead's published groups with history in scratch and exercise this group's cases and two boundary probes. |
| `./check.sh bench` | Time the paired between-turn read and write bench.json. |
| `./check.sh freeze` | Authoring only. Replace the frozen observations from the pinned Rust code and rerun portable checks. |

Run `python3 oracle/audit.py` to check the reported row totals, test attribution,
mutation count, bypass markers and the failed record text.
See [research.md](research.md) for the measured outcomes and limitations.
The adapter directory has 1,044 handwritten lines including 65 lines of
test probes. Other oracle sources have 1,587 lines plus the 14-line
launcher. These counts exclude vectors, reports, TSV data and generated
bindings. None count as ported source.
