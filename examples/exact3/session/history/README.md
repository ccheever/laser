# Session history

The reader borrows a single resident generation. It cannot run a turn or
advance a checkpoint. Payload references are one-based within that loan.
A zero optional reference means absent, even when the underlying ticket,
generation, arrival or node has value zero. See [the lead plan](../PLAN.md).

| Rust surface | K interface | State, publication and release |
|---|---|---|
| Between::Call, Resize, ResetPresentation | SesBetween, ses_history_capture, ses_between_new | K writes a row at the supplied rank. The resident owns the op, optional arrival and edit. It drops the suffix on restore. |
| SourceEdit::Declaration, Argument | ses_history_source, SesResult | An edit owns the place and optional argument replacement together until retirement. |
| Between::call, edit | ses_between_call, ses_between_edit | The reader lends the selected reference for this call only. |
| State::layout | ses_history_measure, ses_history_find, ses_history_layout | Resolve and absorb each find before reading the scene. Stage measurements privately, publish all after the last success. |
| State::answer_report | ses_history_report, ses_history_refusal | Search only new turns, taking the first matching delivery. Engine owns detail. |
| State::answer, land | ses_history_answer, ses_history_begin, ses_history_admit, ses_history_finish | K consumes the one-shot reply slot. State supplies authorization and applies the selected action. A refused delivery can still advance the engine. |
| State::test_delivery | ses_test_delivery | Lend held work, publish it after an admitted verdict. |
| State::record, edited, recorded, input | ses_record, ses_history_window, ses_history_input, ses_history_commit, ses_history_message | Scan journal and between-turn rows in order. Resolve provenance only for selected rows and borrow prior turn context for edits. |
| State::abandoned_requests | ses_history_restore, ses_history_release, ses_history_abandoned | Merge held tickets and resolve omitted releases before the resident transfers them to archive. |
| State::why, abandoned_reference | ses_why, ses_history_reference | Classify a subject before querying archive or current provenance. An exact qualified test ID can shadow an archived generation. |
| shown_node, State::node, absent, state | ses_history_shown, ses_history_mount, ses_history_write, ses_history_state | Keep scene order, latest mount and reverse turn order for writes. Exclusion reads borrow the same record. |
| request, is_edit, declared_target | ses_history_request, ses_history_event, ses_history_is_edit, ses_history_declared | A door refusal can be superseded. A completion or cancellation closes the request. |

The table names the reader entry points. [Coverage](coverage.csv) records
what has run. No shipping Rust changes. Use `./check.sh` for a fresh
oracle and integration, `./check.sh replay` for frozen tests and
`./check.sh bench` for paired samples. Build products go to CARGO_TARGET_DIR.

## Measured coverage

[Evidence](evidence.json) supports four partial source files and four
replayed test files at rung 2, covering 1,588 assigned lines. The two
remaining test files total 613 lines. The parity gate accepts matching stock failures. Stock
and linked session runs each had 432 passes, 11 failures and 76 ignored
tests. Four failures are in record_cli. The cfg-only dialogs fail to
compile at the pin. The dependent passed all 14 tests in both runs.
See [the audit response](AUDIT-RESPONSE.md) and the [direct provider
build](providers.json). The strict integration flag remains false.
The [16-group join](joined.failure.json) stopped at a mismatched
syntax file in checks before compiling history. The older eight-group
result is available in commit 24c438f076.

## Reader boundaries

History reads one generation at a time. It fills a table of SesBetween
rows, merges omitted tickets with their first release positions, and
selects turns, inputs, commits, mounts, request settlements and previous
writes. The order of record ranks distinguishes multiple edits on the
same turn. A capacity refusal leaves the caller responsible for
discarding unpublished scratch.

K writes 68 forms of labels, settlements, input text and errors. Its
Unicode escape boundaries are checked against rustc on every full run.
The Rust projection allocates a larger byte loan on demand. A failed
layout measure can repeat the last diagnostic without repeating a Find
or reading a new scene. K tracks the admitted reply independently of the
engine verdict and selects the first matching refusal turn.

All four source files remain partial. Rust constructs the typed Recorded
and Why values, lends the resident's journal and Between payloads, and
clones the engine's borrowed Reply before the callback ends. The adapter
calls the resident and exact-scene producer with live resolved tables
and forwards their errors. It also supplies allocation for caller-owned
loans. Journal positions, release origins and query ranks are u64.
The adapter lends at most 256 entries per page. It streams releases
individually and splits large write paths and request fields into
64 KiB byte segments. A single subject, message buffer or layout
string must still fit its individual ABI loan.
See [the lead requests](NOTES.md) for the live interfaces. The isolated
Cargo suite uses the stock archive and sources. The joined probes use
both sibling K implementations.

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
| `./check.sh` | Compare vendored bytes, verify with Lean on both targets, rebuild, harvest and compare frozen observations, test all arms and seed faults. Run stock, linked, the dependent, conditional dialogs and bypass probes. Audit before replacing evidence. Exit zero on stock parity with all controls passing. A mismatch exits nonzero. |
| `./check.sh parity` | Audit the saved comparison, counts, bypass controls and coverage. See rung3.ok for the independent all-green requirement. |
| `./check.sh focus record` | Compare 4,096 generated examples and run selected linked tests. Other choices are `replies`, `layout` and `between`. |
| `./check.sh replay` | Run frozen vectors on all four arms and reject directed mutations. |
| `./check.sh sweep` | Run the same cases as Wasm for a mutation copy. Set SES_TYPES to the absolute path to the lead's types.lsrk when copying this directory alone. |
| `./check.sh k-only` | Verify, build, run the four arms and directed mutations without the Rust tree. |
| `./check.sh joined` | Assemble the lead's published groups with history in scratch and exercise this group's cases and two boundary probes. |
| `python3 oracle/join.py providers` | Use the direct archive and sources dependencies and the same boundary probes. |
| `./check.sh bench` | Time the paired between-turn read and write bench.json. |
| `./check.sh freeze` | Authoring only. Replace the frozen observations from the pinned Rust code and rerun portable checks. |

The generated oracle compares one million cases per entry. NaNs
compare by class. Every other float, including signed zero, compares
by bits. The [mutation index](oracle/sweeps.tsv) identifies the source
and compiler used for each sample. See [research.md](research.md) for
the measurements and the two surviving fast-path mutations.

The adapter directory has 1,395 handwritten lines including 107 lines of
test probes. Other oracle sources have 3,813 lines plus the 12-line
launcher. These counts exclude vectors, reports, TSV data and generated
bindings. None count as ported source.
