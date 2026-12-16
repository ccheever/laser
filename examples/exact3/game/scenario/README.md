# Hostless game scenarios in Laser K

Experimental port of exact-game-scenario at fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
Ten implementation files are complete, including the example.
Five source files are partial. The Rust facade in lib.rs remains untouched.
The table below is the interface plan. [Coverage](coverage.csv) distinguishes delivered
operations from planned ones. K uses u32 for individual slice lengths and wire counts. Absolute wire
offsets, sweep indices, tick counts, hashes and drive plan cursors use u64. Text crosses as validated UTF-8 bytes.
A record reference in this table denotes the same named fields and alternatives
as the Rust item, with spans for variable data and indices for opaque payloads.
The public modules feedback, shrink, sweep and why and the lib.rs reexports
share this interface. No independent copy of game types is permitted.

| Rust surface, including inherent methods | K counterpart | Publication and lifetime |
|---|---|---|
| Scenario named, new, renderer, prove_scratch, inject, step, expect, line, run | ScLine, sc_add_line, sc_line_at, sc_preflight, sc_ticks, sc_clock, sc_origin, sc_initialize, sc_execute, sc_validate, sc_stop, sc_transfer, sc_after, sc_enqueue, sc_cue_name | Builder freezes the start, name, renderer token, flags and ordered lines. One runner owns progress, journal and samples, stops on failure, releases temporary views and publishes the stopping save. |
| ScenarioFault | ScFault | Debug caller selects one injected fault, never saved. |
| Condition new, name and ConditionValue new | sc_payload, sc_condition | Builder stores name and callback index. Host supplies each read-only observation. |
| JournalRange, BudgetKind (Display), Budget | sc_range, sc_budget_name, ScTickSample, sc_sample_put, sc_sample_values, sc_budget | Observer borrows tick samples and journal, never advances. |
| LookTarget instance, instance_parts, Display and Look entity, inside_view, inside_safe_area, at_least | ScTarget, sc_target, sc_target_matches, sc_look_edit, sc_look, sc_observe_value, sc_observe_text | Builder owns key bytes, query reads renderer results. |
| Pin, RollbackInput new | sc_payload, sc_pin, sc_rollback, sc_resim_tick | Builder owns expected save and dated event. Runner owns speculative captures until restore, publishes confirmed output once. |
| Step press, release, hold, pointer, message, axis, advance, wait, checkpoint_restore, rollback, rollback_with, save_load, record_replay | ScStored, ScAuthored, sc_shape, sc_payload, sc_store_line, sc_step | Each step owns input payloads. Runner charges only ticks advanced, collects even after a failed advance. |
| Expect world, cue, message, look, budget, pin and Line | sc_payload, ScLine, sc_caption, sc_look, sc_matches, sc_pin | Scenario stores expectations. Observer publishes one verdict and optional pin per line. |
| Anchor and ViewStart new, safe_area, anchor | ScScreen, ScAnchor, sc_keep_anchor, sc_keep_bytes, sc_screen_put, sc_view_data, sc_view_request, sc_unit, sc_dimensions, sc_point | Start holds sizes, scale, insets and ordered named rectangles. |
| PersonSettings, From for Settings | sc_settings | Start stores preferences. Runner supplies proof settings. |
| PlayerStart new, from_bindings | sc_actions, sc_binding, sc_has_action, sc_next_player | Player owns sorted unique names. Bindings are borrowed. |
| Origin and Start new, save, save_with, capsule, view, player, settings | ScOrigin, ScSource, sc_stage_source, sc_freeze, sc_blob, sc_origin | Start owns argument, save, content or capsule bytes and views and players. Sim and renderer own their resources. |
| Status, LineReport new, Summary new | ScVerdict, sc_verdict_put, sc_count, sc_header, sc_publish | Report owns text, counts and ordered lines. |
| PinEvidence new, PinReport new | ScPinFacts, sc_stage_pin, sc_profile, sc_triple | K chooses profile and target from host facts. Report retains hashes and evidence. |
| RunOutcome opened, refused, refusal and JournalEntry message, cue, tick | sc_header, sc_entry_tick | Report retains refusal and delivered values in delivery order. |
| Report opened, refused, name, lines, outcome, journal, bytes, passed, assert, Display | sc_begin_report, sc_publish, sc_passed, sc_format | Report owner publishes bytes, caller asserts and drops. First failure precedes header unless opening was refused. |
| DriveInput, DrivePin, DriveHash and Drive encode, Scenario drive | ScInput, ScDrivePin, ScHash, ScDrive, ScDriveItem, sc_drive_item, sc_plan, sc_emit, sc_encode, sc_decode, sc_decode_window, sc_decode_error, sc_read_pin | Plan accumulates enqueue ticks and per-pin input prefixes. Codec owns output bytes. |
| History ALL, name, named | sc_history, sc_history_name | Static tags in order 0 uninterrupted, 1 loaded, 2 restarted. Unknown is a value. |
| drive, drive_history, drive_history_with, drive_from_save | sc_open_drive, sc_drive_rows, sc_drive | One continuation owns next input and pin indices, requests start, load, simulation and hash, discards first restarted run. |
| drive_command, drive_program | sc_cli, sc_command, sc_print_pin, sc_cli_message, sc_exit | Command chooses operation and formats pins. Host owns OS strings, file operations and streams. K supplies the exit code. |
| DriveBuffer new, history, input, run and drive_exports! | sc_session, sc_buffer, sc_pack | Buffer retains input, pins and last refusal until release. Host exports exact_scenario_drive_{buffer,release,history,input,run,pins,refusal,refusal_len} and owns pointer loans. |
| FeedbackChannel, EventCoverage, UnansweredEvent, FeedbackCoverage default, new, record_event, record_event_for, record_response, record_response_for, report, check | sc_cause, sc_insert, sc_record, sc_feedback, sc_feedback_debug, sc_channels, sc_policy, sc_missing | Log retains causes, event strings and responses. Ordered report deduplicates channels. Policy gaps preserve required order. |
| ScheduledInput, ShrinkReport, shrink_schedule | sc_minimize, sc_shrink, sc_shrink_error | Shrinker owns stable permutation, proposals and evaluation budget. Each probe borrows a fresh fork, only failures replace the best schedule. |
| FeelTrace capture, FeelTarget error, satisfied, SweepOutcome, sweep_forks, sweep_forks_parallel | sc_worker, sc_sample, sc_capture, sc_fold, sc_trace, sc_error, sc_satisfied, sc_merge_rank, sc_rank | Worker owns child and samples. Parent merges by total error then candidate order. Host supplies threads and game callbacks. |
| ClipEdges, VisibilityVerdict, why_invisible | ScVisibility, sc_why | Borrow renderer rows, return selected and covering indices, clipping flags, area or depth delta. |
| Example Count, Counter Game implementation, scenario_drive_len, scenario_drive_byte | sc_count_init, sc_counter, sc_example, sc_example_byte | Fixture owns one counter, requests encoded drive and lends bytes to host. |

On ordinary refusal the caller receives a value with the committed prefix.
On a trap discard unpublished storage and treat the last charge as unknown.
See LLP 0041#parallel-handoff and LLP 0041.004#one-decision-before-verification.
The integration target is the scenario suite plus exact-game-playtest.
The named baseline is history parsing on a fixed mix of successes, prefixes
and unknown words, alternating optimized calls and comparing checksums.
Record raw times and memory, with no adoption decision on this shared machine.

## What runs today

The source list in [modules](modules) is authoritative. Shared public K
record declarations are in [types.lsrk](types.lsrk). Capitalized design
names in the table are planned interfaces. The actual ABI uses scalars,
tagged words and length-checked byte frames. No reference to a Rust
allocation is retained across calls.

* K stores ordered scenario lines as tags and indices into separate
  step and expectation stores. The 19 variants use numeric words, byte
  ranges and a host table of predicates. K schedules the four origin paths, view
  creation, preflight checks, waits, save/load transfer, rollback, replay
  and post-tick work. A host failure returns to the relevant continuation.
* K owns the two scenario decode sites and Drive::encode, pin prefixes, command
  sequencing, exit status, Wasm session state, feedback policy matching,
  minimization, worker schedules and ranking. Core Data reads the individual
  events and game arguments. Real Sim, delivery, renderer and game callbacks
  remain visible host operations.
* K produces the report header, counts, verdicts, display, target triple
  and diagnostics. Rust retains public typed report collections, the
  registered runner, standalone Rust constructors and the public Start graph.
  During execution the adapter projects typed lines from K on demand.
  No Rust Line vector is retained by the scenario.
  Rust retains the public Data trait implementations of Drive, DriveInput,
  DrivePin and DriveHash. Generic calls through those traits use Rust.
  The Rust facade exports the public module graph. These are the six
  unresolved rows in [coverage.csv](coverage.csv).
* The physical loan belongs to the host. K determines order, row indices,
  sizes, admission and publication for completed operations. The host
  supplies bytes, threads, opaque resources, filesystem operations and
  Wasm addresses. No K function retains a slice across calls.

[The shared records](types.lsrk) and [row operations](rows.lsrk) hold
private runner state. K checks the view layout and copies scale, size
and insets as raw bits on opening. The runner reuses that geometry
through restore. ScAnchor retains name references and rectangle bits.
The host lends the resulting name and rectangle to View::with_anchor.
K reads both preflight and drive plans from the stored operands, keeps
absolute u64 offsets for keys and blobs, computes the
upload delta per tick, and selects the budget column. Pending verdicts
carry a position, status and two indices. ScPinFacts stores the evaluated
pin sequence. Publication constructs public pins and moves the original
strings into the editable report. Generated Rust bindings lend the
backing arrays for each call. A single content visit fills the frozen
source directory and store in 64 KiB byte loans.

All K record imports resolve to siblings. The compiler checks operations
against the unmodified types.lsrk as a separate module. The native ABI
and Wasm builds use the same declarations in a single source join.

Feedback uses an AVL tree in K. The adapter supplies comparisons of opaque
cause values as K requests them. K stores stable response bucket numbers,
rotates nodes and selects the in-order traversal for Debug. Rust stores
typed event and key values and uses the caller's Formatter for nested
Debug values and indentation. Reports inspect responses for the matching
cause only. As in Rust, many events sharing one large response bucket
can still be expensive. Each K slice uses a u32 element count. The tree
uses four words for its header and four per distinct response key. A
single response bucket uses three words per response. The generated
binding rejects lengths beyond u32::MAX and the adapter unwraps that
error. These limits were inspected in the ABI, without allocating
multi-gigabyte buffers.

## Reproduce

Run from this directory with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR
and CARGO_TARGET_DIR supplied by the environment. The default and bench
commands also need RUST_TREE pointing at the Exact3 checkout root and
EXACT3_PIN. Supply K_PIN or LASER_PIN for all builds. If both compiler variables are set
they must agree. The check records the environment commit, compiler
binary SHA-256 and the output of `rustc --version`. Use Rust 1.100.1
with the wasm32-unknown-unknown target, an offline Cargo cache, Python
3.9 or newer, Node, clang, llvm-ar and wasm-ld. NATIVE_CLANG and
WASM_CLANG can select separate drivers. Native macOS uses the stock linker.
The Wasm driver selects wasm-ld by absolute path when available. On a
Linux system without a linker on PATH, the check also looks alongside
rustc’s target libraries for its gcc-ld wrapper.

```sh
env -u RUST_TREE ./check.sh build
./check.sh
./check.sh bench
./check.sh sweep
./check.sh all
```

The check compares every vendored base source with the published snapshots
under ../../base/snapshot. Set BASE_SNAPSHOTS to that directory when
copying this crate away from the repository. An edited or outdated copy
fails. The reviewed copy is 007. Each file must match the latest
published bytes. An identical release with a new number passes. The build
also checks [the reviewed Lean counts](lean-baseline.json). A different
compiler requires a new explicit review of both targets.

The build command verifies and builds native64 and wasm32 from the
committed K modules alone. The default command builds stock Rust,
harvests fresh vectors, tests both targets, builds private workspaces,
runs the JS example and its fault controls, and requires each manual
mutation to fail a named test. The driver checks Laser test report
version 2 for the complete list of names, path and verdicts. It rejects
invalidated entries and compiler errors. It compares a million generated inputs
per parser against Rust and seeds bypasses of the K bindings. See the
[audit response](AUDIT-RESPONSE.md) for inputs and result checks. Cargo's JSON messages supply artifact paths. Builds use
`--offline --locked`. The benchmark runs optimized paired samples.

Outputs go to `$CARGO_TARGET_DIR/scenario-port` and the compiler cache.
The driver writes evidence.json there even on a default-run failure.
The reviewed snapshots in this tree are [run evidence](evidence.json),
[vector bytes](oracle/vectors.txt), [paired samples](oracle/bench.txt)
and [sweep evidence](mutation-evidence.json). Check commands never update
them. Compare fresh results under the target directory before promoting
any snapshot. No build step transcribes Rust into production K.

The default and sweep commands check the saved input hashes. They
cover every module and vendored file, the test and vector bytes, the
sweep scripts and the compiler pin and binary. The recorded checkout
is separate from each historical batch. Twelve unchanged files retain
their earlier measurements, including the older compiler used for
plan and Wasm. Where an additional test now reaches an unchanged file,
the old result covers only the original tests. See the per-file
entries in [mutation evidence](mutation-evidence.json).

For an incremental run use the two commands in that evidence file
from the crate root. Supply the check environment, set TMPDIR to the
scenario-port output directory and give seed_report.py the prior crate
directory and any original archives needed for older pins. The first
migration used 8789edf266 and 2a0a13dbd3. Each kmutate job selects
reachable fixed cases, runs Wasm first and runs native tests only if
the cheap stage accepts a fault. The cap is 40 faults and two jobs.
SCENARIO_SHELL_INIT may name the shell initialization file. To run a
fresh full sweep at freeze use SCENARIO_FREEZE_SWEEP=1 ./check.sh sweep.
The named controls use the same early exit and verify their own receipts
against freshly harvested vectors. Any unexpected survivor, unexplained
change or failed baseline stops verification.

The source counts below exclude checked-in vectors, raw timings, mutation
data, the binding list and generated artifacts. Count each file once, including comments and
blank lines. The 2,564 lines of scenario K exclude every vendor and oracle
file. The harness in oracle/ is 4,262 lines, the adapter in oracle/adapter/
is 2,559 lines. The reference frame encoder lives with the harness.
All scaffolding is excluded from port credit.

## Reading the evidence

Each vector is a group name and hex bytes. The driver frames groups in
batches of up to 32 with u32 little-endian lengths. It also runs private
misuse and cleanup tests. Floating-point results are compared by bit
pattern, including signed zeros. NaNs compare by class because the sign
and payload can vary by host. Raw input bits used for ordering remain
part of the test input. Native optimization, forced sanitizer checks,
Pilot and standalone Wasm must all agree. The first_k_return table gives
a per-test runtime witness. A null means the test did not call K.
The returned_bindings table lists all distinct wrappers observed by suite.
A test replay row denotes a call during every case, not replacement of
every operation on every path. The compile-fail doctest has no runtime
witness. The named mutation receipts identify the first failing test and stage.
An unexpected failure aborts the check.

The separate native control inserts a flag at each scenario
function entry in the generated C for the same K suite. It fails on
any missing body and on any individual early return that leaves replay passing. See `function_coverage` for public and private names
by file. This covers the differential join. The adapter records actual
returns separately for Rust tests and CLI processes. Wasm runs the
original counter example and the K counter version with the same JS
assertions. A second comparison requires different pins when the K increment
is omitted. The five mixed source rows still have Rust owners listed
above.


The native binding inventory comes from the projected Rust call sites.
For each entry a fault returns before K. A second control calls K,
discards the scalar result and returns a recorded answer from Rust.
It must still pass its driver and fail the return check. Mutable loans
remain live in that control. Independent stock test results and the
reviewed projected sources are checked separately. Wasm builds each
of the four stock expressions back into the K example, requiring the
same pins and refusal text and a missing result bit for that entry.
