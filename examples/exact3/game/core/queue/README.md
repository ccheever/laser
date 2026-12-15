# Input queue and recordings

The group join follows base, delivery, events and content. Run
`./check.sh` here with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR and RUST_TREE as in PORTING.md. Use `build` for the
two portable builds and `bench` for the paired workload.

## Interface and ownership

| Rust | K | State and publication |
|---|---|---|
| InputRecording, new, Drop | GcQueueGuard, gc_queue_new_guard, gc_queue_begin, gc_queue_stop | A guard holds the unique lease. Drop retires only its own root. |
| InputRecording::is_attached | gc_input_recording_is_attached | Inspect the guard without reading another owner's live state. |
| InputRecording::detach | gc_queue_park, gc_input_recording_detach | Move generation, capsule bit and retained log into the guard. |
| InputRecording::attach | gc_queue_resume, gc_input_recording_attach | Restore the saved lease only if free. Serial and generation high water marks belong to the simulation. |
| Sim::check_capsule_inputs | gc_sim_check_capsule_inputs | Inspect the events owner's pending list. |
| Sim::record_capsule_inputs | gc_sim_record_capsule_inputs | Check pending development messages before claiming the lease. |
| Sim::record_inputs | gc_sim_record_inputs | Allocate the next generation or refuse without spending it. |
| Sim::input, trace_input | gc_sim_input, gc_queue_finish, gc_queue_publish, gc_queue_trace | Queue selects validation, stable pending position, argument rank and trace publication. Events supplies payloads and press limits, content resolves replacements. |
| Sim::set_args | gc_queue_args_request, gc_sim_set_args | Check the game type and target player zero at the current tick. The game's decoder supplies the normalized argument and pause value. |
| Sim::send | gc_sim_send | Frame a message for the current tick and use ordinary admission. |
| Sim::is_paused | gc_sim_is_paused | Read the cached pause bit owned by history. |
| Sim::inject_input_fault | gc_sim_inject_input_fault | Route a debug fault to volatile presses, backlog or events. |
| Sim::input_cursor | gc_sim_input_cursor | Read the last published serial or zero. |
| Sim::input_log_usage | gc_sim_input_log_usage, gc_queue_charge | Count retained rows and canonical bytes including enqueue ticks. |
| Sim::inputs_queued | gc_sim_inputs_queued, gc_queue_page, gc_queue_end | Validate the cursor and lend the following rows in enqueue order. |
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

## Reproduction and limits

Use the pinned Rust toolchain, Node, Python 3 and the game workspace's
Bun. The version comes from the Rust workspace packageManager. The
check follows the workspace convention for a versioned Bun under HOME
if installed and otherwise uses PATH. The final line names a fresh
evidence.json under CARGO_TARGET_DIR. To refresh the committed receipt,
review the run and copy that file here separately. No command in the
check writes into the checkout. Run `./check.sh mutate` for the additional automatic fault search
with kmutate on each production file. The ordinary check uses a fixed
set of targeted changes. The extra sweep prints all survivors and
returns kmutate's failure status even for equivalent changes. See
[the documented equivalents](mutation-survivors.tsv). Both the build and automatic fault search
work without RUST_TREE. The lead supplies the actual Events and Content
providers. The group check selects the declarations it consumes. The
combined build appends [join](join) unchanged.

### Provider boundary

K owns the live and parked generation, lease and capsule state. The
history adapter supplies the physical shared pins and follows K's move
and retirement requests. K writes packed rows, sizes each frame, walks
the cursor, accumulates bytes in u64 and selects pages to release. Each
page contains one event. The whole history can exceed a single 32-bit
loan. Each individual event, pending wire loan and handle table must fit
the portable interface.

A game supplies its encoder, decoder, pause accessor and content editor.
Those operations belong to the registered game and other core modules.
Queue returns requests for argument decoding and content replacement.
The adapter calls the requested provider and returns its completion.
K chooses acceptance, debug bypass, refresh, trace and the entire order
of both pending tables. Every index refers to a value in the loan or
to the new value. The adapter moves Rust objects into the slots listed
by K. The provider owns the typed values and physical allocations,
including Rc references. No erased Rust pointer enters K. There is no
closed list of games in this interface.

### Audit probes

The debug overlay includes test-only early returns. The bypass probe
links the same public caller to stock and to the overlay, compares their
ordinary answers, and then omits one adapter operation per process.
Every omission must change the answer. It also checks diagnostic text.
The generated comparison links stock Rust and the K archive into one
native probe. A fixed seed covers all event tags, pointer slots, optional
rays, UTF-8, malformed lengths, stale cursors and torn pages. This group
transports raw axis words. It computes no floating-point results. The
save codec canonicalizes NaNs and the trace preserves supplied words,
including both signs of zero.

The four production files contain 451 K lines. Rust scaffolding in
oracle consists of 280 lines for guard, trace, admission and normalization
probes, 317 for generated comparisons, 108 for the bypass caller, 71 for
timing and 400 for the two adapter files. The scratch installer generates
the archive import, debug controls and checkpoint glue in tree.py.
None of this scaffolding contributes to coverage.
