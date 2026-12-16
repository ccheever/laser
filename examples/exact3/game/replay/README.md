# Confirmed recordings and rollback

This experimental port of exact-game-replay still needs game/core to
construct a playable world. [Coverage](coverage.csv) tracks the 34 files
at the Exact3 pin. [Evidence](evidence.json) records the actual compiler,
Rust toolchain, vector counts, negative controls and integration scope.
[Audit response](AUDIT-RESPONSE.md) covers all three independent reports.

## Interface and ownership

[modules](modules) is the build order and export list for the crate root.
[types.lsrk](types.lsrk) holds the shared replay records. The table names
the actual K operations that serve each Rust interface. Function names
in the middle column omit their common `gr_` prefix. A group of calls
can implement one operation through a request and a completion.

A K state value is replaced only after accepting its reply. A nonzero
refusal ends the current request unless the state explicitly permits
retry. Sticky refusals survive the return. A trap discards unpublished
work with unknown charge. Caller-owned slices lend capacity for one call.
Indices and lengths are u32, while ticks, work and byte charges use u64.
A handle belongs to its publisher until commit or explicit retirement.

| Public Rust items, including lib.rs reexports | K operations or records | Ownership and remaining host work |
|---|---|---|
| Error, code, refusal, into_fragment, Display, std::error::Error | GrDeclaration, GrReceipt, GrCause, declaration, receipt, refusal, cause | K selects the code, typed payload, child and message. Rust transports game/data Fragment and formats external errors. |
| Frame::Arguments, Messages, Player, tick, ordinal, events | GrFrameView, frame_view, frame_bytes, frame_validate, category | K computes tags, spans and validation. Rust retains typed InputEvent slices. |
| Header fields identity, schema, input_shapes, tick_rate, seed, chance, initial_arguments, start_tick, end_tick, hash_every, checkpoint_every, chain_version | GrCapsule, schema, header_at, emit_next, replay_contract, shape_match | K selects fields and compares the contract. The adapter holds the original typed header and core description. |
| Record fields tick, frames, hash, emitted, chain | GrRecordView, chain, record_order, interval_facts | K computes the chain and checks boundary facts. Rust retains the record graph. |
| Capsule, header, records, end_tick, pending, crashed | GrCapsule, lookup, lookup_answer, pending_gate, input_gate, inspect_slot, validation, validate_record, validate_end, folded | K checks reserved topics, orders save inspections and checks sparse lookup and folds. Rust owns original bytes, payloads and core save inspection. |
| Capsule::encode, decode, decode_trusting_counts in debug | GrParts, GrEmit, next, count, part, frame_open, GrBatch, GrEventRow, payload, checkpoints, write_part, emit_start, emit_next, encode | K selects parsing and emission actions, validates spans, sorts saves and seals the output. K reads event variants, scalars and spans. Rust constructs typed events and records and still reads typed header fields. |
| Capsule::to_text, from_text | GrLine, GrTextPart, write_line, line, text_header, text_span, text_frame, identity, escape, unescape | K owns line syntax and budgets. The event walker uses fingerprint for the two input configurations and consumes the enum index and numeric atoms. The bridge supplies typed field conversions and event labels. |
| HASH_INTERVAL_CEILING, MAX_CAPSULE_BYTES, MAX_CAPSULE_TEXT | GR_HASH_INTERVAL_CEILING, GR_MAX_CAPSULE_BYTES, GR_MAX_CAPSULE_TEXT | Immutable protocol limits. |
| Recorder::start, under, hash_work, checkpoints_every, seed_unaccounted in debug | GrGrowth, record_period, record_length, measure, policy, grow | K decides period and charges. The core guard and debug counters remain in the Rust owner. |
| Recorder::input, before, observe, detach, attach, crashed, finish | GrQueue, GrCommit, log, recording_status, recorder_observe, queued, take, taken, commit, roll_keep, measure | K controls queue order, publication and log actions. Rust holds Lifetime, InputRecording, simulation effects and capsule materialization. |
| Policy::History, Claim, Rolling, claim, POLICY_HASH_EVERY | GrRule, policy, claim_field, claim_start, rule_new, rule_check, rule_store, GR_POLICY_HASH_EVERY | K selects the pause field and argument updates. Core supplies the game description and the caller lends byte storage. |
| Supply::new, input, before, after | GrSupply, supply_new, supply_input, supply_before, feed, supply_after | K retains the last fed tick and drives frame and event positions. The host performs core calls. |
| Sink::write, read, Vec implementation | sink_read, sink_write, history_spill, history_completed | K validates offsets and completion. Storage is external and failure retains unpublished bytes. |
| Held fields checkpoints, archive, spilled, copied, log, over | GrHeld, history_after, history_keep | K charges retention. The bridge projects live checkpoint and log usage. |
| History::start, input, before, detach, attach, after | history_start, history_after, history_spill, publish_chunk, log, take, taken | K controls hold limits, chunk publication and latch decisions. Recorder handles admission. |
| History::at, capsule, crashed, held, spacing, hash_work, kept | history_at, chunk, play, play_result, history_export, GrHeld, GrKeeperState, pin | K selects intersecting chunks, play requests, retained pins and export range. The host supplies real snapshots and effects. |
| CHECKPOINT_BYTES, HISTORY_CAP, SPILL_BYTES | GR_CHECKPOINT_BYTES, GR_HISTORY_CAP, GR_SPILL_BYTES | Fixed history limits. |
| Replay::open, open_with, sim, deliver, take_over | GrRun, replay_contract, checkpoint_contract, open_mode, restore | Rust constructs and transfers the game, performs delivery and reopens the chosen checkpoint. K selects admission and restoration actions. |
| Replay::step_to, step_pending, seek, replay_recording | replay_request, replay_step, run, run_result, recovery, boundary, nearest, restore | K drives tick requests, progress, refusal latching and recovery decisions. Rust supplies the simulation, source, checkpoints and composed recorder. |
| CHECKPOINT_CAP, CHECKPOINT_INTERVAL | GR_CHECKPOINT_CAP, GR_CHECKPOINT_INTERVAL, GrKeeperState, keeper_new, keep, offer, before, release | K controls the sorted directory, thinning, handle allocation and retirement. The bridge lends words and opaque checkpoint references. |
| Rollback::new, with_window, recording, sim, checkpoint, retained_frames, frontier, window | slot, oldest, prior, GrAttempt, timeline_find, timeline_change | K owns both ordered indices and selects handle retirement. Rust lends storage and retains the typed frame vectors and forkable worlds. |
| Rollback::advance, receive, confirm, deliver, into_capsule | receive, duplicate, rollback_advance, attempt, attempt_result, confirmation, confirmed, rollback_finish | K orders speculative work, staging, budget and release. Rust performs checkpoint and delivery effects. |
| RollbackReport fields resimulated_ticks, paused_behind, pages_copied, bytes_copied | GrRollbackReport, report | K returns counter deltas for a call. |
| Probe::cadence, range, fold, chain, save, frames, ticks_stepped, ticks_folded and test hooks ignore_cadence, skip_start, all_frames | GrProbe, probe, search_at, search_answer, frames_begin, frames_next | K requests observations and accounts for work. The bridge invokes each supplied Probe and projects test switches. |
| first_divergence, first_divergence_against, Divergence fields tick, difference, frames, chain_comparisons, ticks_stepped, ticks_folded | GrSearch, GrFrames, search, answer, frames_equal | K owns search bounds, changed-frame selection and work totals. Core computes the saved-world Difference. |
| Example replay_cases, replay_case_expected, replay_case_text, replay_case, replay_legacy, replay_legacy_code, replay_names, replay_limit, replay_start_limit | GrExample, example, example_reply, example_field, wasm_case, wasm_number, wasm_limit, wasm_legacy | K drives each export. A separate comparison binary supplies fixtures and invokes the stock library for requested effects. |
| Root test fault switch and nine public limits | fault, limit | The limit selector follows the order in lib.lsrk. A closed tag comparison. Production disables the switch. |

## Running the checks

Use the shared port environment. It supplies LASER, LASER_LEAN_CHECK,
K_PIN (or LASER_PIN), EXACT3_PIN and RUSTUP_TOOLCHAIN. Set RUST_TREE to
the pinned Exact3 root. Use the disposable Rust copy when working in
a lane. Without RUST_TREE the reference defaults to EXACT3_BASE. LASER_CACHE_DIR and
CARGO_TARGET_DIR can point to empty directories.
Use Rust 1.100.1 with locked dependencies cached for offline use.
Node runs Wasm. Each invocation prints its unique output directory
under CARGO_TARGET_DIR/replay-work. The complete check writes a fresh
evidence.json and cases.tsv there. The checked-in evidence is a reviewed
copy. No mode writes to tracked files.

* `./check.sh build` joins the K modules and verifies native64 and wasm32
  with Lean, then builds the native static library and ABI. This mode
  works with RUST_TREE and EXACT3_BASE unset.
* `./check.sh` also regenerates and byte-compares stock answers, runs
  optimized, sanitizer, Pilot and Wasm tests, rejects seeded mutations
  and runs replay and scenario in both profiles. An isolated overlay
  replaces selected Rust bodies at run time. The 21 original test and
  fixture files are checked byte for byte. The example has a separate
  comparison because Cargo excludes it from tests. A third release run
  enables exact_game_two_contacts for the replay library. The harness
  matches test names to the original sources and writes cases.tsv in
  the scratch directory. Use `python3 oracle/cases.py FILE` to read a
  new evidence file or omit FILE for the committed one.
* `./check.sh slice` records only the differential checks and mutations.
  `./check.sh bench` prints raw paired samples and writes bench.csv in scratch.
* `python3 repro/check.py` checks the six open provider names against
  game/core. It should fail when a provider lands so its use can be
  reviewed. See [research](research.md) for limitations and earlier runs.

[Generated inputs](oracle/generated.rs) exercise Capsule::decode and
Capsule::from_text a million times each. The same driver checks a
million inputs apiece to unhex, unname, the frame decoder and the pending-input gate. Each
pending list runs with delivery enabled and disabled. The frame probe
compares re-encoded bytes or the precise Data error against Rust. Two
65-event inputs also cross multiple windows, one ending inside an event. The harness compares serialised
bytes and the full debug representation of accepted capsules. For errors
it compares both displayed text and the complete Fragment, including
nested arguments. It also probes a capsule at the binary limit and one
byte over it. The seed is fixed and the first mismatch reports the input.

[Negative controls](oracle/adapter/controls.py) rerun a passing test or
the example with one binding returning an error before calling K. Each
run must fail with the injected error. The required list prevents a
missing call from disappearing from both the trace and the controls.
The overlay also has a manifest of calls by Rust function. Each private
text helper must reach its K function during the specific invocation
under test. Returning the stock answer in that invocation must fail.
The guard refuses the audit's discarded frame comparison. Two additional
runs force successful frame comparisons to return true or false. The
original changed-frame test must fail on each forced answer.

The integration trace records successful entry points once per test
thread. Neither the fault switch nor generic width conversion counts
as per-test evidence. The inventory records actual ABI calls for each
implementation file, including a separate trace for the example. K calls
inside another K function do not cross that ABI. Calls made
under another thread name cannot be attributed by this trace. A call to
a helper alone cannot establish that the whole operation ran in K.

For the independent mutation sample, run from this directory. For example,
after sourcing the lane environment, run the following for history.

```sh
kmutate history.lsrk --root . --timeout 120 --run '. "$LANE_ROOT/lane-env.sh" && python3 oracle/probe.py history.lsrk --run'
```

The probe joins the copy under test and runs the reachable committed
vector batches using the native entry point. The [results](oracle/independent.tsv)
cover 40 mutations per implementation file, including partial files.
[Equivalent changes](mutation-survivors.tsv) also include earlier samples.
[Compiler versions](oracle/sweep-pins.tsv) accompany the independent sample.
Only changed modules and modules with new vector tests are resampled.
The separate 144 targeted controls in check.sh
require a failed assertion in the named three-arm batch.

## Portability and scope

The base files are unchanged copies from snapshot 007. Every mode
checks them against the published snapshots in the checkout and the
other vendors against game/core and game/data. Use the enclosing
repository checkout so the original providers are available. The example
driver compares base_whitespace with the running Rust toolchain for
all 1,112,064 Unicode scalars. Replay does not use the case tables or
platform math. Parsed NaNs compare by class. All other parsed float
bits must agree, including signed zeros. Emitted wire bytes and rendered
text must match exactly. Cargo supplies its own artifact paths as JSON.

The differential harness has 4,748 lines (2,518 Rust, 1,493 K tests,
570 Python, 12 C, 11 JavaScript and 144 mutation specifications). The
adapter has 2,892 lines (2,052 Rust and 840 Python). check.sh adds 31
lines. The 1,682 vector rows, call manifests, mutation outcomes,
generated bindings, overlay and harness are excluded from the port
count. Only the 3,438 lines of replay K at this directory level are
included. The provider files are shared.
