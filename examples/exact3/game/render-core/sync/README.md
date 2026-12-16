# Synchronization

The disposable harness calls the original seat Drop implementation,
missed-present guard, pose subscription transition and page scan,
including the run across adjacent 64-bit words. It compares 708
cases and separately exercises misuse. The page descriptor packs
a start in the low half and an exclusive end in the high half.
Each physical page has at most eight words. A dense scan writes
at most 256 runs.

In the adapter the host keeps the seat while the producer callback
runs. The K decision on drop is discard, commit or restore the
previous presentation and force another read. K owns the inline
count transition and leaves unmatched users to the extra list.
Run ./check.sh bench for the isolated page comparison.

## Interface and ownership

This group continues the combined renderer port. The table covers Rust items
declared in the four renderer sources. A planned entry is a boundary for work
in progress. The ledger records only tested behavior.

| Rust item | K entry or provider | State and publication |
|---|---|---|
| Renderer, new, for_post, empty | RcRenderer, rc_renderer_new (planned), rc_slots_new, rc_uniform_new, rc_device_epoch | Renderer session owns slots and clocks. Device owns generations. Host holds external producers and capabilities. |
| Slot, add, try_add, add_boxed | rc_adding_add, rc_registration_new, rc_admit_producer, rc_slot_bind, rc_slot_commit, rc_deadline_admit, rc_uniform_publish | Commit the next dense producer after validation. The registrar borrows a candidate. Rust holds the callback object and key lookup. |
| install_shader_keys | rc_renderer_prepare_shader_keys, rc_renderer_commit_shader_keys | Keys validates before replacing the session table. |
| selections, shader_table, shader_keys, shaders | rc_selected_words, rc_bundle_append, rc_keys_snapshot | Rust traverses live shaders, calls the supplied key function and returns owned copies. |
| set_target_format, target_format, msaa, capabilities | rc_target_change, rc_sample_change | Session fixes format on confirmation. GPU stores the actual format and sample count. Rust supplies capability bits. |
| set_zero_base_instance, light, lit | device zero_base, rc_lit | Device retains the addressing option. Passes owns lighting admission. |
| RenderFault, inject, fault, id | RcRenderFault, rc_fault_active, rc_view_key | Values supplies tags. Development host distributes faults to observers. |
| RenderCounters, counters, blended_work | RcRenderCounters | The renderer accumulates work. Rust snapshots the component counters and blended callbacks. |
| PoseMap, used, set, get, notify, update | rc_subscription_used, rc_subscription, rc_notify_order, rc_notify_extra, planned logical pose and user storage | Each map owns logical endpoints and per-slot memberships. Notify before overwriting the endpoint. Stores lend owner changes. |
| Seat, Seated::drop, read_view, read_seat | RcSeatSlot, rc_seat_take, rc_seat_finish, rc_seat_publish, rc_read_overlay, rc_seat_changed | Per-view reservation. Rust keeps the presentation alive through unwind. Publish serial only after completion. |
| sync, sync_view, read, starts_over, view_epoch | rc_sync_read, planned rc_renderer_sync | One world cursor precedes the overlay reads. Host lends Sim and View. Missing presents refuse before work. |
| advance, advance_around | rc_advance_reset, planned rc_renderer_advance | Host steps Sim and invokes the supplied tape hook. K selects restart and pre-read. |
| write_pose, write_entity_pose, moved, observed, settle_breaks, break_search | rc_break_row, records rc_break_search, storage endpoints and pose map | Pose storage owns both upload generations. Renderer consumes each pending break once. |
| read_world, write_present_run | rc_dense_page, rc_page_runs, rc_sync_marks, rc_sync_run | Borrow changed pages. Write missing rows before dense runs. Host loans live page values. |
| LookSource, Known, Given, read_looks, draw_looks, reorder_scope | rc_slot_find, rc_row_extent, rc_sync_slot | Known keys survive callback unwind. Rust retains live owner and look loans, sorting, producer calls and edit callbacks. |
| forget, forget_with_changes, forget_view | rc_seat_forget, planned rc_renderer_forget | Remove one view and retire its records, subscriptions and waits. Host supplies cleanup callbacks. |
| rebuild | rc_device_restore | Device keeps the high generation. Session invalidates frame stamps and requests replay of retained resources. |

The counter schema maps scalar fields by name. Array fields geometry_user_sets,
arrival_work and sampling_group_comparisons use numbered words in index order.

The lead's inventory counts the terminal empty line in each file. The 12
ledger rows therefore total 3,877 lines, or 3,865 physical lines in the brief.
The inherited scaffolding has 138 lines of Rust extraction and reference,
88 of K replay, 148 of adapter generators and 67 of benchmark code.
