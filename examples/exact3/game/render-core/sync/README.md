# Renderer synchronization

Run `./check.sh` with the Exact3 and compiler environment from the lane.
It verifies the portable join, runs the Rust differentials on native
optimized, sanitizer, Pilot and Wasm builds, and checks the native owner
bindings. It then builds the lead's ordered production join and runs
render-core and game-2d in an isolated Cargo overlay. The integration
traces entry points and repeats passing cases with one ABI call disabled
at a time. Evidence goes to `evidence.json`.

Use `./check.sh record` only to regenerate Rust answers after an oracle
change. Use `./check.sh bench` for matched page timings. To refresh stale
mutation evidence, use the printed Logs in and Owner checks directories
from the record run as `unit` and `owner`. Run
`python3 oracle/sweep.py FILE "$unit"` for a portable source or
`python3 oracle/sweep.py native/FILE "$owner"` for an arena helper.
For native/owner.lsrk run `python3 oracle/native_sweep.py`. The default
check verifies the exact joined inputs and survivor explanations.

A page has up to eight words. A dense scan packs up to 256 runs with
the start in the low half of each word and the exclusive end in the
high half. On dense pages, sparse removals precede runs of present rows. A restart restores
known owners if a producer unwinds. The clock commits the page revision
before the callback and the look serial and tick after success.

## Interface and ownership

This group continues the combined renderer port. The table covers Rust items
declared in the four renderer sources. The ledger records only tested behavior.

| Rust item | K entry or provider | State and publication |
|---|---|---|
| Renderer, new, for_post, empty | RcSyncSession, RcSyncClock, rc_renderer_new, rc_slots_new, rc_uniform_new, rc_device_epoch | K owns reservation slots and the clock. Device owns generations. Host holds external producers and capabilities. |
| Slot, add, try_add, add_boxed | rc_adding_add, rc_registration_new, rc_admit_producer, rc_slot_bind, rc_slot_commit, rc_deadline_admit, rc_uniform_publish | Commit the next dense producer after validation. The registrar borrows a candidate. Rust holds the callback object and backing storage for slot routes. |
| install_shader_keys | rc_renderer_prepare_shader_keys, rc_renderer_commit_shader_keys | Keys validates before replacing the session table. |
| selections, shader_table, shader_keys, shaders | rc_selected_words, rc_bundle_append, rc_keys_snapshot | Rust traverses live shaders, calls the supplied key function and returns owned copies. |
| set_target_format, target_format, msaa, capabilities | rc_target_change, rc_sample_change | Session fixes format on confirmation. GPU stores the actual format and sample count. Rust supplies capability bits. |
| set_zero_base_instance, light, lit | device zero_base, rc_lit | Device retains the addressing option. Passes owns lighting admission. |
| RenderFault, inject, fault, id | RcRenderFault, rc_fault_active, rc_view_key | Values supplies tags. Development host distributes faults to observers. |
| RenderCounters, counters, blended_work | RcRenderCounters | The renderer accumulates work. Rust snapshots the component counters and blended callbacks. |
| PoseMap, used, set, get, notify, update | rc_subscription_used, rc_subscription, rc_notify_order, rc_notify_extra, rc_sync_notice, rc_sync_route, rc_sync_filter, rc_sync_visits, RcSyncSession | Each map owns logical endpoints and per-slot memberships. Notify before overwriting the endpoint. Stores lend owner changes. |
| Seat, Seated::drop, read_view, read_seat | RcSeatSlot, rc_seat_take, rc_seat_finish, rc_seat_publish, rc_read_overlay, rc_seat_changed | Per-view reservation. Rust keeps the presentation alive through unwind. Publish serial only after completion. |
| sync, sync_view, read, starts_over, view_epoch | rc_sync_read, rc_renderer_sync, rc_sync_world, rc_sync_commit | One world cursor precedes the overlay reads. Host lends Sim and View. Missing presents refuse before work. |
| advance, advance_around | rc_advance_reset, rc_renderer_advance | Host steps Sim and invokes the supplied tape hook. K selects restart and pre-read. |
| write_pose, write_entity_pose, moved, observed, settle_breaks, break_search | rc_break_row, records rc_break_search, storage endpoints and pose map | Pose storage owns both upload generations. Renderer consumes each pending break once. |
| read_world, write_present_run | rc_dense_page, rc_page_runs, rc_sync_marks, rc_sync_run | Borrow changed pages. Write missing rows before dense runs. Host loans live page values. |
| LookSource, Known, Given, read_looks, draw_looks, reorder_scope | rc_slot_find, rc_row_extent, rc_sync_slot, rc_sync_known, rc_sync_known_row | Known keys survive callback unwind. Rust retains live owner and look loans, sorting, producer calls and edit callbacks. |
| forget, forget_with_changes, forget_view | rc_seat_forget, rc_renderer_forget | Remove one view and retire its records, subscriptions and waits. Host supplies cleanup callbacks. |
| rebuild | rc_device_restore | Device keeps the high generation. Session invalidates frame stamps and requests replay of retained resources. |

The counter schema maps scalar fields by name. Array fields geometry_user_sets,
arrival_work and sampling_group_comparisons use numbered words in index order.

The lead's inventory counts the terminal empty line in each file. The 12
ledger rows therefore total 3,877 lines, or 3,865 physical lines in the brief.

## Scope of the evidence

All four source files remain partial. The Rust overlay replaces the
original PoseMap implementation, but it still drains the Store iterator,
borrows registered Observer and Store values, invokes live callbacks and
applies charges. Renderer creation, world reads and sync also need Rust
for the actual Sim lifetime, component pages, typed look values, seats,
unwind guards and device operations. A native session owns each independent
set of arena lifetimes. The Rust Renderer links these sessions.

The differential uses 964 page, phase, transition and inline vectors
and 146 extra-list and movement observations. These are separate from
the 39 assigned integration cases. The unchanged Rust tests supply the
full host inputs to the joined adapter at run time. No byte-for-byte
recording of a Sim or a closure is implied.

After refreshing portable sweeps, run
`python3 oracle/verify_sweeps.py "$unit" "$owner" --project` to
regenerate the lead's portable `oracle/kmutate.tsv` projection.

## Scaffolding

The oracle directory contains 386 lines of Rust for extraction, probes
and timing, 510 lines of K replay and private checks, 396 lines of
adapter code under oracle/adapter and 699 lines of Python at oracle
root for harvesting, overlay edits, build orchestration and mutations.
None counts toward port coverage. All generated bindings stay in scratch.
