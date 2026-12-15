# Engine data group

The interface follows [PLAN](../PLAN.md). The table names the intended
interface. [Coverage](coverage.csv) records the verified subset.
The caller lends one engine at a time. No operation retains a caller view.

| Rust | K | State and publication |
| --- | --- | --- |
| Capability, ticket, info | EaCapability plus work record, ce_capability_ticket, ce_capability_info | API epoch mints the stamp. Session retains work until settlement. Data validates a borrowed capability on every use. |
| SurfaceMessage { target, text } | CeSurfaceMessage | Window holds both strings until transfer. |
| DataPath on both CoreEngine selections | ce_data_path_* dispatch, ce_* operations below | Selection stays fixed. Without DATA only the selected clock can run. |
| deliver_reply, deliver_reply_unlanded, replay_delivered | ce_deliver_reply, ce_deliver_reply_unlanded, ce_replay_delivered | Data selects settlement mode, cache operation, writes and refusal. Session applies the answer. State owns the journal. |
| check_reply_admitted, accepts_reply | ce_check_reply_admitted, ce_accepts_reply | Read-only authority and work-state check. |
| issued_deadline, clock_due, clock_due_armed, live_due | ce_issued_deadline, ce_clock_due, ce_clock_due_armed, ce_live_due | Session owns the due queue, state the arm, data the cutoff, batch outcome and rescheduling decisions. |
| released_http, released_calls, cancelled_work, work_events | ce_released_http, ce_released_calls, ce_cancelled_work, ce_work_events | Session grants a batch. Data binds conditional requests to tickets and releases once. |
| take_clipboard_writes, take_haptics | ce_take_clipboard_writes, ce_take_haptics | Session relinquishes matching commands in action order. Data selects callback arguments. |
| take_surface_messages, pop_surface_message | ce_take_surface_messages, ce_pop_surface_message | Data transfers the whole FIFO or its head. |
| set_window_page, set_window_focus | ce_set_window_page, ce_set_window_focus | Host sample is retained across opens after session commit or observed pre-open change. |
| update_host_facts, set_surface_record, set_time, set_place, set_delivery, set_activities | ce_update_host_facts, ce_set_surface_record, ce_set_time, ce_set_place, ce_set_delivery, ce_set_activities | Data validates a candidate. Session settles it before host replacement. |
| publish_module_value (both selections) | ce_publish_module_value | Data owns the resource to ticket and sequence table. Only successful publication spends a sequence. |
| IbexAppCarrier, LocalCall, LocalRequest | js-ibex handles of the same names | JS engine owns the executable and reply bytes. |
| open_ibex_carrier | ce_open_ibex_carrier | Construction passes plan, bytecode and config to JS. |
| drive_ibex_calls, drive_ibex_calls_with_fence | ce_drive_ibex_calls, ce_drive_ibex_calls_with_fence | Data owns round credits, batch cursor, fence latch and verdict order. JS answers one admitted call at a time. |

Run `./check.sh` with the environment in [PORTING](../../../PORTING.md)
and RUST_TREE pointing at the pinned workspace. The oracle and adapter
are scaffolding and count separately.
