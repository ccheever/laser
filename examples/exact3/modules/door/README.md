# Module door

The interface below is the implementation plan. See coverage.csv for what
has evidence. K owns a store per session and a separate store per shared
coordinator registry. Each store owns its rows and publishes changes in
call order. ABI calls borrow slices synchronously. A trap invalidates the
owner. Refusals are values. Object and payload references at the Rust edge
must stay alive until K releases them.

## Public interface

The four public modules map to the K files of the same name. The table
groups overloads by receiver. Row fields correspond to the named Rust
fields, with integer tags for variants, u64 identities and u32 indices.
The final column names the writer.

| Rust type or item | K representation or entry | Owner |
|---|---|---|
| Binding, PermissionState, CallOrigin | binding, permission, origin tags | session or caller |
| CallOrigin::allows_interactive_auth | door_interactive | pure |
| AvailabilityState, is_callable | support row, door_callable | session |
| CallContext, CallbackAuthority, PendingCall | request and context rows | session |
| PROTOCOL_VIOLATION, DoorError, DoorTraceEvent | protocol literal, status and event rows | producing operation |
| SessionGrants, allow_capability, allow_path_prefix, allow_url_origin, check_spec | capability and scope rows, door_grant | session |
| PackageSessionBinding | provider and linked slice rows | session |
| ModuleDoor, new, bind_package, binding_of, availability | door_session, door_bind, door_availability | session |
| run_opted_in_activations, end_prewarm, is_activation_started | door_activation | session |
| admit_call, ByteArgs, admit_call_with_bytes | door_admit, borrowed name and byte counts, door_bytes | session |
| cancel_call, retire_stale_call | door_cancel | session |
| issue_callback_authority, deliver_callback | door_callback | session |
| settle_durable, lookup_durable | door_durable | session |
| begin_busy, end_busy, has_runnable_busy_work | door_busy | session |
| publish_value, record_view_command, acknowledge_view_mount, retire_view | snapshot and view commands plus trace publication | session |
| destroy, advance_generation, is_destroyed | door_session | session |
| pending_call_count, pending_call, holds_grant, trace | request and event queries | session |
| register_response_predicates, deliver_reply, deliver_reply_waking, complete_call | predicate rows, door_resolve | session |
| HandleId, SharedHandleRecord, HandleTable | u64 identity, handle and release rows | handle table |
| allocate, retain, validate_for_consumer, release, destroy_session, active_count, released_order | door_handle | handle table |
| LeaseId, WaiterId, WokenWaiter, Admission | u64 identities, wake rows, admission tags | lease manager |
| SuspendedLeaseToken, ActiveLease, QueuedWaiter | epoch snapshot, active and waiting rows | lease manager |
| HostCoordinatorRegistry, register, policy, can_acquire, mark_acquired, mark_released, destroy_session, active_holders | door_coordinator | host registry |
| LeaseManager, admit, release, suspend_non_reentrant, resume_non_reentrant, cancel_without_lease, is_cancelled, is_active, queued_len, destroy_session | door_lease | lease manager |
| HostClockMode, StreamRefusal | clock and completion tags | caller |
| LatestValueStream, new, push, armed_deadline_ms, on_display_frame, on_clock, end, is_ended | door_latest | latest stream |
| LosslessStream, new, push, drain_batch, end_clean, pending_len, terminal_error | door_stream | lossless stream |
| LossTolerantRecord, LossTolerantStream, new, push, drain_batch, end, has_pending_gap | item and gap rows, door_stream | loss tolerant stream |
| ViewIncarnation, ViewCommandIntent, DiscardedViewCommand | target, journal and discard rows | view gate |
| ViewCommandGate, record_on_commit, acknowledge_mount_revision, retire_incarnation, on_plan_reload, replay_for_restore, pending_len, discarded | door_view | view gate |
| PublishedSnapshots, publish, freeze_turn, read, snapshot_map | door_snapshot | snapshot store |

## Checks

Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE
to the compiler, checker, caches and pinned Exact3 tree. Run ./check.sh and
./check.sh bench. The baseline uses alternating pairs of optimized runs
over the same five origins, comparing returned counts and recording process
peak RSS. No parity inference from these samples.
