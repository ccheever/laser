# Confirmed recordings and rollback

This is an experimental interface for exact-game-replay. The table is the
target contract. See [coverage](coverage.csv) for implementation and evidence.
Run `./check.sh` in a sourced lane. Use `./check.sh bench` for paired timings.

## Interface and ownership

Each operation in a family maps to its prefix plus the Rust spelling unless
shown explicitly. Rust facade values borrow or transport K state. Ticks,
chain values, byte charges and work counters use u64. Ranges are u32 offsets
and lengths into owner storage. A core handle identifies a single live object.
Only a committed transition transfers its ownership. Refusal drops staged
work unless a latch or retained queue is specified. A trap discards the
unpublished job with unknown charge.

| Public Rust surface including lib.rs reexports | K counterpart | Publisher and lifetime |
|---|---|---|
| Error, code, refusal, into_fragment, Display, std::error::Error | GrError, gr_code, gr_refusal, gr_into_fragment, gr_render | The refusing operation owns the ordered arguments and nested cause until transfer. |
| Frame (Arguments, Messages, Player), tick, ordinal, events | GrFrame, gr_frame_* | Capsule or rollback owns each ordered event span. A player tag encodes its player. |
| Header (identity, schema, input_shapes, tick_rate, seed, chance, initial_arguments, start_tick, end_tick, hash_every, checkpoint_every, chain_version) | GrHeader with corresponding fields | Capsule owns contract bytes and clocks. |
| Record (tick, frames, hash, emitted, chain) | GrRecord | Recorder publishes the frame span and optional boundary facts together. |
| Capsule, header, records, end_tick, pending, crashed | GrCapsule, gr_capsule_* | Capsule owns start, checkpoints, records, pending events and original bytes until release. |
| Capsule::encode, decode, decode_trusting_counts (debug), to_text, from_text | gr_encode, gr_decode, gr_decode_trusting_counts, gr_to_text, gr_from_text | Codec owns unpublished bytes and parsing state. Trusting counts is a test fault. |
| HASH_INTERVAL_CEILING, MAX_CAPSULE_BYTES, MAX_CAPSULE_TEXT | GR_HASH_INTERVAL_CEILING, GR_MAX_CAPSULE_BYTES, GR_MAX_CAPSULE_TEXT | Immutable protocol limits. |
| Recorder, start, under, input, before, observe, detach, attach, crashed, hash_work, checkpoints_every, finish, seed_unaccounted (debug) | GrRecorder, gr_recorder_* | Recorder owns log guard, cursor, queue, work, charge, rolling saves and sticky refusal. Commit measured growth before consuming log entries. Finish transfers the capsule. |
| Policy (History, Claim, Rolling), claim, POLICY_HASH_EVERY | GrPolicy, gr_claim, GR_POLICY_HASH_EVERY | Recorder owns the rule, pause field, argument bytes and spacing. |
| Supply, new, input, before, after | GrSupply, gr_supply_* | Supply consumes the capsule and owns the last fed tick. Core accepts each event and returns observed hashes. |
| Sink, write, read, Vec implementation | GrSink, gr_sink_* | History issues requests and checks completion. Host owns external storage. |
| Held (checkpoints, archive, spilled, copied, log, over) | GrHeld | Snapshot of history counters, no transferred checkpoints. |
| History, start, input, before, detach, attach, after, at, capsule, crashed, held, spacing, hash_work, kept | GrHistory, gr_history_* | History owns recorder, keeper, chunk directory and latched failures. Retire a chunk only on successful write. |
| CHECKPOINT_BYTES, HISTORY_CAP, SPILL_BYTES | GR_CHECKPOINT_BYTES, GR_HISTORY_CAP, GR_SPILL_BYTES | Immutable retention bounds. |
| Replay, open, open_with, sim, deliver, step_to, step_pending, seek, take_over | GrReplay, gr_replay_* | Replay owns capsule, simulation, source, last good checkpoint, keeper, counters and halt latch. Validated seek replaces the simulation. Takeover transfers a new history. |
| replay_recording, CHECKPOINT_CAP, CHECKPOINT_INTERVAL | gr_replay_recording, GR_CHECKPOINT_CAP, GR_CHECKPOINT_INTERVAL | A temporary replay drives a recorder. Each keeper owns its sorted pins, releases off-spacing pins on thinning and releases remaining pins at destruction. |
| Rollback, new, with_window, recording, sim, checkpoint, retained_frames, frontier, window, advance, receive, confirm, deliver, into_capsule | GrRollback, gr_rollback_* | Driver owns speculative checkpoints, ordered slots, simulation and optional recorder. Stage catch-up before replacing the frontier. Confirm after budgeting the whole prefix. |
| RollbackReport (resimulated_ticks, paused_behind, pages_copied, bytes_copied) | GrRollbackReport | Value deltas for one accepted call. |
| Probe, cadence, range, fold, chain, save, frames, ticks_stepped, ticks_folded, test hooks ignore_cadence, skip_start, all_frames | GrProbe, gr_probe_* | Probe owns cumulative work and supplies requested observations. Replay implements the local probe. Fault hooks belong to the test join. |
| first_divergence, first_divergence_against, Divergence (tick, difference, frames, chain_comparisons, ticks_stepped, ticks_folded) | gr_first_divergence, gr_first_divergence_against, GrDivergence | Search owns bisection, temporary saves and work baselines. Result owns changed frames and difference. |
| replay_cases, replay_case_expected, replay_case_text, replay_case, replay_legacy, replay_legacy_code, replay_names, replay_limit, replay_start_limit (example) | gr_wasm_* with replay_ removed | Example driver owns fixture bytes and calls the codec and replay. |
