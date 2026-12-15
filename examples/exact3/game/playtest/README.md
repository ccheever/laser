# Interactive playtest

This is the interface plan for exact-game-playtest at
fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f. See coverage.csv for what runs.
Names in the right column describe the intended K boundary. A grouped
row lists operations sharing the same representation. Public fields
travel with the named value. Numeric discriminants follow declaration
order unless the function documents a wire tag.

| Rust export or method | K counterpart and owner |
|---|---|
| DEFAULT_MAX_STEP_BUDGET, MAX_STOP_DEPTH, MAX_CHECKPOINTS, MAX_EVENTS_RETAINED, MAX_JSON_LINE_BYTES, MAX_JSON_DEPTH, MAX_GESTURE_ID_BYTES, MAX_RETIRED_GESTURES, MAX_LOOK_OWNERS_REPORTED | PT_ constants with the same suffix, compiled into the consumer |
| ErrorPhase, as_str, PlaytestError, code, default_phase, Display | pt_phase, pt_code, pt_default_phase and pt_message. K selects the tag, phase and UTF-8 message. Caller publishes the output prefix |
| FactValue, Cmp, StopOn, validate, StopReason, AdvanceOutcome | pt_validate and pt_stop over ordered predicate nodes and typed fact rows. Session holds the baseline and publishes the first match |
| ObserveMask, STATE, FACTS, FACTS_DELTA, EVENTS, LOOKS, AUDIO, SCREENSHOT, contains, union, is_destructive | pt_contains, pt_union and pt_destructive on u32 flags in bit order |
| LookFilter, LookSummary, LookSnapshot, OwnerActionability | pt_filter and pt_owners, borrowed provider rows and K grouping in first-seen order |
| ResetInputOutcome, FactsDelta, AudioSummary, Observation | pt_reset, pt_delta and pt_observe. Session drains events/audio and replaces only requested baselines |
| PlaytestAdapter, observe_facts, tick_events, build_id_scene, NoopAdapter | game callbacks requested by pt_observe, pt_advance and pt_pick. Host owns the concrete game adapter, default completes with no rows |
| LookProvider, on_reset, on_sync, snapshot, AudioProbe, drain_summary, FrameCapture, capture_png | pt_channels requests optional provider calls. Host owns provider handles and returns borrowed channel data |
| RecordedDrive, RecordedInput, RecordedPin | pt_drive, ordered enqueue tick/event history and final cursor. Session owns retained prefix, caller receives bytes |
| OrderedMap | vendored game/data ordered index. Caller owns key and value storage |
| PlaytestSession, new, with_look_provider, with_audio_probe, with_frame_capture | pt_session state, with external simulation and callback handles released by host on session drop |
| set_max_step_budget, set_max_checkpoints, max_step_budget | pt_limit and pt_budget, session owns nonzero limits |
| sim, tick, world_hash, is_paused, settings, set_settings | core Sim loans and pt_channels invalidation. Core owns the world and settings are checkpointed |
| step, run_until | pt_advance, session requests one core tick and delivery at a time. Post-tick predicates precede the next pause check |
| save_checkpoint, restore_checkpoint, export_checkpoint | pt_checkpoint, session owns names and snapshots. Core owns world captures. Open replaces delivery, clears events and invalidates observations |
| export_drive_bytes | pt_drive, session refuses while paused |
| active_gesture, reset_input | pt_lease and pt_reset, session owns per-player leases, pointer geometry and bounded retired list |
| press, press_leased, release, release_leased, release_all, release_all_leased, tap, tap_leased, axis, axis_leased, message, message_leased, set_args | pt_input, pt_admit. Unleased methods omit the id. Publish lease and history after all Sim admissions, restore on refusal |
| pointer, pointer_leased, drag, drag_leased, click_owner, click_owner_leased | pt_pointer, pt_gesture and pt_owners. K validates and converts positions before admission |
| flick_leased, detent_drag_leased, longpress_leased, longpress_owner_leased | pt_flick and pt_gesture. K schedules each phase including dwell and held end |
| observe | pt_observe, pt_channels, pt_delta. Session publishes selected channels |
| handle_json_line | pt_parse, pt_dispatch and pt_encode. Per-line scratch, ordered batch execution and partial failure reporting |
| run_stdio_jsonl | pt_line. K bounds retained bytes, host supplies BufRead, Write, flush and I/O errors |
| base64_encode, base64_decode | base_encode64 and pt_decode64. Borrowed source, publish caller buffer prefix only on success |
| ReloadOutcome, as_str, HeldSaveReport, verify_held_save, save_bytes | pt_reload and pt_held. Core owns save and isolated simulation, caller receives candidate bytes and diff |
| CapsuleReplayReport, export_capsule_bytes, replay_capsule_bytes, compare_capsule_bytes | pt_capsule. Replay owns recordings and replay worlds. Session selects input prefix, refusal, divergence and detail |
| PixelPickReport, pick_pixel | pt_pick. ID pass owns raster and producer table, session checks pixel and publishes optional hit |

UTF-8 crosses as byte slices. Indices use u32 and byte counts use u64.
Discard unpublished output after a trap. The host cannot recover the
charge from a trap. Only ordinary refusal permits a retry.

Run ./check.sh with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR and RUST_TREE pointing at the pinned tools, scratch
directories and Exact3 root. The bench argument selects paired samples.
Drift exercises the integration through its dev-dependency.
