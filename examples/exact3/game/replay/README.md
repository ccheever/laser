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

The build joins declarations once so the slice edits and contracts see
the same types on both targets. [Catalog](catalog.lsrk) handles lookup,
deduplication, totals and timeline ranges. [Encoding](encoding.lsrk)
uses the published data codec and core save inspector. Its event inputs
are GrEventRow values and borrowed label and payload bytes. No host
pointer or Rust enum layout crosses the boundary.

A K state value is replaced only after accepting its reply. A nonzero
refusal ends the current request unless the state explicitly permits
retry. Sticky refusals survive the return. A trap discards unpublished
work with unknown charge. Caller-owned slices lend capacity for one call.
Indices and lengths are u32, while ticks, work and byte charges use u64.
A handle belongs to its publisher until commit or explicit retirement.

| Public Rust items, including lib.rs reexports | K operations or records | Ownership and remaining host work |
|---|---|---|
| Error, code, refusal, into_fragment, Display, std::error::Error | GrDeclaration, GrReceipt, GrCause, declaration, receipt, refusal, cause | K selects the code, typed payload, child and message. Rust transports game/data Fragment and formats external errors. |
| Frame::Arguments, Messages, Player, tick, ordinal, events | GrFrameView, GrEventRow, frame_view, pack_event, frame_bytes, frame_validate, category | K computes tags, spans and validation. Rust retains typed InputEvent slices. |
| Header fields identity, schema, input_shapes, tick_rate, seed, chance, initial_arguments, start_tick, end_tick, hash_every, checkpoint_every, chain_version | GrCapsule, GrHeaderSpan, schema, header_at, scalar_read, scalar_write, emit_next, replay_contract, shape_match | K selects fields and compares the contract. The adapter holds the original typed header and core description. |
| Record fields tick, frames, hash, emitted, chain | GrRecordView, chain, record_order, interval_facts | K computes the chain and checks boundary facts. Rust retains the record graph. |
| Capsule, header, records, end_tick, pending, crashed | GrCapsule, lookup, lookup_answer, pending_gate, input_gate, inspect_slot, saved, validation, validate_record, validate_end, folded | K checks reserved topics, inspects saves in order and checks sparse lookup and folds. Rust owns the graph, original bytes and typed descriptions. |
| Capsule::encode, decode, decode_trusting_counts in debug | GrParts, GrEmit, GrPartWindow, next, part_rows, count, part, frame_open, GrBatch, GrEventRow, payload, pack_event, block, scalar_read, scalar_write, saved, checkpoints, write_part, emit_start, emit_next, encode | K selects parsing and emission actions, validates spans, sorts saves and seals the output. K fills part rows and indexes the header spans into the original input. Rust constructs typed events, records and the public header. |
| Capsule::to_text, from_text | GrLine, GrTextCursor, GrTextPart, write_line, finish_line, line, text_update, text_header, text_span, text_frame, part_size, hex_size, event_offset, identity, escape, unescape | K owns text syntax, escaping, line state, offsets, sizes and emission. The bridge lends buffers, invokes the events and codec operations requested by K and converts output to String. |
| HASH_INTERVAL_CEILING, MAX_CAPSULE_BYTES, MAX_CAPSULE_TEXT | GR_HASH_INTERVAL_CEILING, GR_MAX_CAPSULE_BYTES, GR_MAX_CAPSULE_TEXT | Immutable protocol limits. |
| Recorder::start, under, hash_work, checkpoints_every, seed_unaccounted in debug | GrGrowth, record_period, record_length, total, measure, policy, grow | K decides period and charges. The core guard and debug counters remain in the Rust owner. |
| Recorder::input, before, observe, detach, attach, crashed, finish | GrQueue, GrCommit, log, recording_status, recorder_observe, queued, take, taken, commit, roll_keep, measure | K controls queue order, publication and log actions. Rust holds Lifetime, InputRecording, simulation effects and capsule materialization. |
| Policy::History, Claim, Rolling, claim, POLICY_HASH_EVERY | GrRule, policy, claim_field, claim_start, rule_new, rule_check, rule_store, GR_POLICY_HASH_EVERY | K selects the pause field and argument updates. Core supplies the game description and the caller lends byte storage. |
| Supply::new, input, before, after | GrSupply, supply_new, supply_input, supply_before, feed, supply_after | K retains the last fed tick and drives frame and event positions. The host performs core calls. |
| Sink::write, read, Vec implementation | sink_read, sink_write, history_spill, history_completed | K validates offsets and completion. Storage is external and failure retains unpublished bytes. |
| Held fields checkpoints, archive, spilled, copied, log, over | GrHeld, history_after, history_keep | K charges retention. The bridge projects live checkpoint and log usage. |
| History::start, input, before, detach, attach, after | history_start, history_after, history_spill, publish_chunk, log, take, taken | K controls hold limits, chunk publication and latch decisions. Recorder handles admission. |
| History::at, capsule, crashed, held, spacing, hash_work, kept | history_at, chunk, play, play_result, history_export, total, block, saved, GrHeld, GrKeeperState, pin | K selects intersecting chunks, play requests, retained pins and export range. The host supplies real snapshots and effects. |
| CHECKPOINT_BYTES, HISTORY_CAP, SPILL_BYTES | GR_CHECKPOINT_BYTES, GR_HISTORY_CAP, GR_SPILL_BYTES | Fixed history limits. |
| Replay::open, open_with, sim, deliver, take_over | GrRun, GrVariantKey, first_key, match_key, replay_contract, checkpoint_contract, open_mode, restore | Rust constructs and transfers the game, performs delivery and reopens the chosen checkpoint. K selects admission and restoration actions. |
| Replay::step_to, step_pending, seek, replay_recording | replay_request, replay_step, run, run_result, recovery, boundary, nearest, restore | K drives tick requests, progress, refusal latching and recovery decisions. Rust supplies the simulation, source, checkpoints and composed recorder. |
| CHECKPOINT_CAP, CHECKPOINT_INTERVAL | GR_CHECKPOINT_CAP, GR_CHECKPOINT_INTERVAL, GrKeeperState, keeper_new, keep, offer, before, release | K controls the sorted directory, thinning, handle allocation and retirement. The bridge lends words and opaque checkpoint references. |
| Rollback::new, with_window, recording, sim, checkpoint, retained_frames, frontier, window | slot, oldest, prior, GrAttempt, timeline_find, timeline_change | K owns both ordered indices and selects handle retirement. Rust lends storage and retains the typed frame vectors and forkable worlds. |
| Rollback::advance, receive, confirm, deliver, into_capsule | receive, duplicate, rollback_advance, attempt, attempt_result, confirmation, confirmed, confirmed_rows, rollback_finish | K orders speculative work, staging, budget and release. Rust performs checkpoint and delivery effects. |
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
* `python3 repro/check.py` checks provider names and visibility,
  the nested-sum ABI limit and the two test-scope reductions. Revisit
  the missing names when a provider lands. See [research](research.md) for limitations and earlier runs.

[Generated inputs](oracle/generated.rs) exercise Capsule::decode and
Capsule::from_text a million times each. The same driver checks a
million inputs apiece to unhex, unname, the frame decoder, the pending-input gate and save inspection. Each
pending list runs with delivery enabled and disabled. The frame probe
compares re-encoded bytes or the precise Data error against Rust. Two
65-event inputs also cross multiple windows, one ending inside an event. The harness compares serialised
bytes, full debug representation and the result of rendering accepted
capsules. Inspection compares tick and argument bytes or the full Rust
debug error. Each axis component crosses nine raw bit patterns with all
nine patterns of the other component. The wire check compares every byte,
including the canonical encoding of NaN. For errors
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
original changed-frame test must fail on each forced answer. Three more
successful calls are corrupted in the text round trip. The comparison
must catch a dropped tick, a shortened line and a flipped scalar byte.

[Stock controls](oracle/adapter/stock_controls.py) require the original
Rust test to pass and then reject its result for each ABI entry required
by that test. A single stock build serves all entries in a profile.
A separate [source manifest](oracle/reviewed.tsv) covers the constructed
overlay, example and binding wrapper. Even a call that still appears in
the trace cannot acquire an unreviewed Rust fallback silently. Review the
affected source before updating a digest. A matching digest alone says
nothing about the correctness of a K answer.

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
kmutate history.lsrk --root . --timeout 600 --seed 1 --max 40 --jobs 2 \
  --fast '. "$LANE_ROOT/lane-env.sh" && python3 oracle/probe.py history.lsrk --run' \
  --run '. "$LANE_ROOT/lane-env.sh" && python3 oracle/probe.py history.lsrk'
```

For codec the full command also runs `python3 oracle/codec_probe.py`
after `python3 oracle/probe.py codec.lsrk`. This checks the size bound
and invalid slice contracts through the actual generated ABI.
The probe joins the copy under test and runs the reachable committed
vector batches using the native entry point. The [results](oracle/independent.tsv)
cover 40 mutations per implementation file, including partial files.
[Equivalent changes](mutation-survivors.tsv) also include earlier samples.
[Compiler versions](oracle/sweep-pins.tsv) accompany the independent sample.
Only changed modules and modules with new vector tests are resampled.
[New sweep inputs](oracle/sweep-inputs.tsv) bind the compiler, module,
generated test probe including vector bytes, and vendor tree by SHA-256.
The 640 retained results are historical samples from the recorded pins.
The [current manifest](oracle/sweep-manifest.json) covers text and codec.
The check recomputes hashes of every joined file, the tests, vectors,
probe scripts and result ledgers. Each survivor needs an explanation.
The 184 targeted controls require a failure in the named three-arm batch.
For the two audit mutations the check runs all 83 batches. It also rebuilds
the generated comparison with leading plus disabled, checks two capsule
inputs and requires the normal generator to fail at the plus-sign edge.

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

The differential harness has 5,474 lines (2,905 Rust, 1,685 K tests,
677 Python, 12 C, 11 JavaScript and 184 mutation specifications). The
adapter has 3,453 lines (2,410 Rust and 1,043 Python). check.sh adds 32
lines. The 1,996 vector rows, manifests, mutation outcomes, generated
bindings, overlay and harness are excluded from the port count. Replay
has 3,664 lines of its own K. The 28 provider files are shared.
