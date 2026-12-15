# Hostless game scenarios in Laser K

Experimental port of exact-game-scenario at fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
The crate is partial. Only the visibility file is classified complete.
The table below is the interface plan. [Coverage](coverage.csv) distinguishes delivered
operations from planned ones. K uses u32 for indices and lengths, u64 for
ticks, byte totals, hashes and cursors. Text crosses as validated UTF-8 bytes.
A record reference in this table denotes the same named fields and alternatives
as the Rust item, with spans for variable data and indices for opaque payloads.
The public modules feedback, shrink, sweep and why and the lib.rs reexports
share this interface. No independent copy of game types is permitted.

| Rust surface, including inherent methods | K counterpart | Publication and lifetime |
|---|---|---|
| Scenario named, new, renderer, prove_scratch, inject, step, expect, line, run | ScScenario, sc_run | Builder freezes the start, name, renderer token, flags and ordered lines. One runner owns progress, journal and samples, stops on failure, releases temporary views and publishes the stopping save. |
| ScenarioFault | ScFault | Debug caller selects one injected fault, never saved. |
| Condition new, name and ConditionValue new | ScCondition, ScConditionValue | Builder stores name and callback index. Host supplies each read-only observation. |
| JournalRange, BudgetKind (Display), Budget | sc_range, sc_budget_name, sc_budget | Observer borrows tick samples and journal, never advances. |
| LookTarget instance, instance_parts, Display and Look entity, inside_view, inside_safe_area, at_least | ScTarget, ScLook | Builder owns key bytes, query reads renderer results. |
| Pin, RollbackInput new | ScPin, ScRollbackInput | Builder owns expected save and dated event. Runner owns speculative captures until restore, publishes confirmed output once. |
| Step press, release, hold, pointer, message, axis, advance, wait, checkpoint_restore, rollback, rollback_with, save_load, record_replay | ScStep, sc_step | Each step owns input payloads. Runner charges only ticks advanced, collects even after a failed advance. |
| Expect world, cue, message, look, budget, pin and Line | ScExpect, ScLine, sc_caption, sc_look, sc_matches, sc_pin | Scenario stores expectations. Observer publishes one verdict and optional pin per line. |
| Anchor and ViewStart new, safe_area, anchor | ScAnchor, ScView, sc_unit, sc_dimensions, sc_point | Start holds sizes, scale, insets and ordered named rectangles. |
| PersonSettings, From for Settings | ScSettings | Start stores preferences. Runner supplies proof settings. |
| PlayerStart new, from_bindings | ScPlayer, sc_actions, sc_binding | Player owns sorted unique names. Bindings are borrowed. |
| Origin and Start new, save, save_with, capsule, view, player, settings | ScOrigin, ScStart | Start owns argument, save, content or capsule bytes and views and players. Sim and renderer own their resources. |
| Status, LineReport new, Summary new | ScStatus, ScLineReport, ScSummary, sc_count | Report owns text, counts and ordered lines. |
| PinEvidence new, PinReport new | ScEvidence, ScPinReport | Host supplies profile and target. Report retains hashes and evidence. |
| RunOutcome opened, refused, refusal and JournalEntry message, cue, tick | ScOutcome, ScEntry | Report retains refusal and delivered values in delivery order. |
| Report opened, refused, name, lines, outcome, journal, bytes, passed, assert, Display | ScReport, sc_passed, sc_format | Report owner publishes bytes, caller asserts and drops. First failure precedes header unless opening was refused. |
| DriveInput, DrivePin, DriveHash and Drive encode, Scenario drive | ScInput, ScDrivePin, ScHash, ScDrive, sc_plan, sc_encode | Plan accumulates enqueue ticks and per-pin input prefixes. Codec owns output bytes. |
| History ALL, name, named | sc_history, sc_history_name | Static tags in order 0 uninterrupted, 1 loaded, 2 restarted. Unknown is a value. |
| drive, drive_history, drive_history_with, drive_from_save | sc_drive | One continuation owns next input and pin indices, requests start, load, simulation and hash, discards first restarted run. |
| drive_command, drive_program | sc_command, sc_print_pin | Command chooses operation and formats pins. Host owns OS strings, file operations, streams and exit. |
| DriveBuffer new, history, input, run and drive_exports! | sc_buffer, sc_pack | Buffer retains input, pins and last refusal until release. Host exports exact_scenario_drive_{buffer,release,history,input,run,pins,refusal,refusal_len} and owns pointer loans. |
| FeedbackChannel, EventCoverage, UnansweredEvent, FeedbackCoverage default, new, record_event, record_event_for, record_response, record_response_for, report, check | ScFeedback, sc_feedback, sc_missing | Log retains causes, event strings and responses. Ordered report deduplicates channels. Policy gaps preserve required order. |
| ScheduledInput, ShrinkReport, shrink_schedule | ScShrink, sc_shrink | Shrinker owns stable permutation, proposals and evaluation budget. Each probe borrows a fresh fork, only failures replace the best schedule. |
| FeelTrace capture, FeelTarget error, satisfied, SweepOutcome, sweep_forks, sweep_forks_parallel | ScTrace, sc_trace, sc_error, sc_satisfied, sc_rank | Worker owns child and samples. Parent merges by total error then candidate order. Host supplies threads and game callbacks. |
| ClipEdges, VisibilityVerdict, why_invisible | ScVisibility, sc_why | Borrow renderer rows, return selected and covering indices, clipping flags, area or depth delta. |
| Example Count, Counter Game implementation, scenario_drive_len, scenario_drive_byte | sc_counter, sc_example | Fixture owns one counter, requests encoded drive and lends bytes to host. |

On ordinary refusal the caller receives a value with the committed prefix.
On a trap discard unpublished storage and treat the last charge as unknown.
See LLP 0041#parallel-handoff and LLP 0041.004#one-decision-before-verification.
The integration target is the scenario suite plus exact-game-playtest.
The named baseline is history parsing on a fixed mix of successes, prefixes
and unknown words, alternating optimized calls and comparing checksums.
Record raw times and memory, with no adoption decision on this shared machine.

## What runs today

The source list in [modules](modules) is authoritative. Shared private
record declarations are in [types.lsrk](types.lsrk). Capitalized design
names in the table are planned interfaces. The actual ABI uses scalars,
tagged words and length-checked byte frames. No reference to a Rust
allocation is retained across calls.

* The K continuation owns drive phase, pin and input cursors, plan tick
  and count, shrink candidates and credit, and speculative and committed
  rollback progress. The adapter lends exclusive working memory and
  performs the requested load, fork, tick, input, delivery and predicate
  operations. It discards unpublished storage on failure. K checks the
  operation sequence, comparison results and restoration order.
* K writes the Drive envelope, line captions and Report display. It
  computes visibility classifications, look bounds, journal matches,
  response masks, budget maxima, pin mismatches, sweep scores and
  stable permutations. It owns the buffer refusal strings and pin layout.
  The example uses that same Drive writer.
* Rust holds typed Step, Expect, Start, Report and core values, growth
  and destruction, callback lifetimes, threads, CLI IO and Wasm pointers.
  The host still opens and advances Sim, serializes individual core events,
  decodes Drive, performs saves, owns views and replay resources and writes
  contextual diagnostics. The Rust-only lib.rs reexports remain in place.
  See [coverage.csv](coverage.csv) for each file and [research.md](research.md)
  for the scope of the integration results.

## Reproduce

Use a sourced lane, or supply LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR and RUST_TREE pointing at the Exact3 checkout root.
The pins are recorded in [evidence.json](evidence.json). Outside a lane
set COMPILER_PIN when overriding the recorded compiler. Use the workspace
Rust toolchain with the wasm32-unknown-unknown target, an offline Cargo
cache, Python 3, Node, clang, llvm-ar and wasm-ld. NATIVE_CLANG and
WASM_CLANG can select separate drivers. The stock Apple linker is used
for native code on macOS.

```sh
./check.sh build
./check.sh
./check.sh bench
```

The build command verifies and builds the library for both targets with
no reference tree. The default command regenerates the oracle vectors,
tests both targets, builds private Rust workspaces, checks the JS host
including its two seeds and reruns mutation controls. It rewrites the
evidence file even on failure. The benchmark writes [paired samples](oracle/bench.txt).
All other output is under CARGO_TARGET_DIR and LASER_CACHE_DIR. No build
script copies an algorithm or table out of Rust into production K.

The source counts below exclude checked-in vectors, raw timings, mutation
data and generated artifacts. Count each file once, including comments and
blank lines. The 984 lines of scenario K exclude every vendor and oracle
file. The harness in oracle/ is 1,445 lines, the adapter in oracle/adapter/
is 877 lines. The two shared Rust frame helpers live with the harness.
All scaffolding is excluded from port credit.

## Reading the evidence

Each vector is a group name and hex bytes. The driver frames groups in
batches of up to 32 with u32 little-endian lengths. It also runs private
misuse and cleanup tests. Native optimization, forced sanitizer checks,
Pilot and standalone Wasm must all agree. The first_k_return table gives
a per-test runtime witness, with null for a test that did not call K.
A test replay row denotes a call during every case, not replacement of
every operation on every path. The compile-fail doctest has no runtime
witness. Commands with nonzero status in a successful run are intentional
single-mutant refusals. An unmatched failure aborts the check.
