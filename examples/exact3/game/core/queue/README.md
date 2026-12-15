# Input queue and recordings

The group join follows base, delivery, events and content. Run
`./check.sh` here with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR and RUST_TREE as in PORTING.md. Use `build` for the
two portable builds and `bench` for the paired workload.

## Interface and ownership

| Rust | K | State and publication |
|---|---|---|
| InputRecording, new, Drop | GcInputRecording, gc_sim_record_inputs, gc_input_recording_drop | A guard holds the unique lease. Drop retires only its own root. |
| InputRecording::is_attached | gc_input_recording_is_attached | Inspect the guard without reading another owner's live state. |
| InputRecording::detach | gc_input_recording_detach | Move generation, capsule bit and retained log into the guard. |
| InputRecording::attach | gc_input_recording_attach | Restore the saved lease only if free. Serial and generation high water marks belong to the simulation. |
| Sim::check_capsule_inputs | gc_sim_check_capsule_inputs | Inspect the events owner's pending list. |
| Sim::record_capsule_inputs | gc_sim_record_capsule_inputs | Check pending development messages before claiming the lease. |
| Sim::record_inputs | gc_sim_record_inputs | Allocate the next generation or refuse without spending it. |
| Sim::input, trace_input | gc_sim_input, gc_queue_trace | Queue selects validation, stable pending position, argument rank and trace publication. Events supplies payloads and press limits, content resolves replacements. |
| Sim::set_args | gc_sim_set_args | Check the game type and target player zero at the current tick. The game's decoder supplies the normalized argument and pause value. |
| Sim::send | gc_sim_send | Frame a message for the current tick and use ordinary admission. |
| Sim::is_paused | gc_sim_is_paused | Read the cached pause bit owned by history. |
| Sim::inject_input_fault | gc_sim_inject_input_fault | Route a debug fault to volatile presses, backlog or events. |
| Sim::input_cursor | gc_sim_input_cursor | Read the last published serial or zero. |
| Sim::input_log_usage | gc_sim_input_log_usage | Count retained rows and canonical bytes including enqueue ticks. |
| Sim::inputs_queued | gc_sim_inputs_queued | Validate the cursor and lend the following rows in enqueue order. |
| Sim::release_inputs | gc_sim_release_inputs | Validate confirmation before releasing the enqueue prefix. |

History owns checkpoints and poison. Checkpoint roots are shared until
a write. K decides when to move or release a root and where to store
each row in a loan. The adapter must keep the original Rust test surface
including Rc identity, arbitrary game types and panic diagnostics.

## Baseline protocol

Measure recording a batch of the same pressed events into a fresh log,
reading its cursor and consuming the log. Alternate optimized Rust/K
order after warmup. Compare counts, order, bytes and cursors. Keep raw
elapsed nanoseconds and storage sizes. This experiment makes no shipping
performance claim.
