# Stable TUI K interface

Copy each module unchanged into the consumer's K project. Import names
from the module defining them. Existing numeric request, completion
and message descriptors remain in types.lsrk. New records have distinct
names. Each caller owns its arenas and keeps both arenas alive for the
duration of any use of their rows. An index is local to that pair.

## Live reload consumers

reload/retire.lsrk and reload/boot.lsrk use the callback request functions
for ReloadHook and TimerHooks. The holder detaches roots before reentry.
reload/retain.lsrk builds TuiReloadDiagnosticRow over text spans. Its
published ABI loan holds seven u32 words and UTF-8 bytes. The words are
the presence mask, line, column and exclusive ends for file, id, message
and fix. Mask bits 0 through 3 indicate file, line, column and fix.
A failed copy leaves prior output intact. The status owner retires the
loan on replacement or session close. No new fields in types.lsrk are
needed to consume these rows.

## Live surface and wire consumers

The group's surface/storage/registry.lsrk and transport.lsrk use the
same defining siblings. TuiRegistry retains listener spans, callback
roots and frame bytes. TuiWire owns the transaction's signature and
traversal tables. The combined check exercises the lead controllers and
these generated sessions with the same VM assertions.

controllers/creation.lsrk projects TuiSurfaceJsContextRow into five session
words. They hold generation, staging and the three VM root indices for
listeners, methods and unsubscribe. controllers/events.lsrk uses the named
TuiSurfaceListenerRow request to select each callback. Registration
retains a two-word header with the bucket code and presence bit and a
separate byte loan from TuiText. This preserves a scoped empty name
through disposal. The array slot is published after successful insertion. controllers/route.lsrk
copies a validated TuiSurfaceBytesRow before the VM buffer loan ends.
The terminal store owns the accepted frame until its last reader leaves.
controllers/walk.lsrk uses TuiValueTraversalRow. The active call retains the
child cursor, bound, input and schema offsets, next depth and capacity.
A failed child resumes its parent for error decoration and root cleanup.

## Live serve consumers

serve/credit.lsrk projects TuiBudgetGuardRow and TuiLatestBinarySlotRow
into four u64 words. Two retain the length and presence of the payload.
The others hold the requested atomic operands. The host supplies the
counter, byte limit and current observation. Retry uses the value returned
by the failed exchange. Commands 1 through 3 request load, exchange and
subtract. Results 4, 5 and 6 mean refusal, success and success with
notification or delivery. Release the lock after applying the result.

serve/lifecycle.lsrk consumes TuiActiveServerRow, TuiActiveSocketRow and
TuiPendingRequestRow projections in map iteration order. Supply pairs
of server ID and generation, triples of socket ID, server ID and sender
presence, and pairs of request and server IDs. All fields are u64. The
result is the word count of a sequence of operation and ID pairs.
Discard the entire plan on 0xffffffff. The operations detach a server,
remove a socket, close and remove a socket, cancel a request, signal
shutdown and release roots, then optionally clear the entire context.
An explicit stop can find sockets even when their server is absent.

serve/outbound.lsrk uses TuiWsOutboundRow for one socket and one
borrowed payload. Supply closing, binary, sender and counter flags,
the raw f64 close code, the byte length, the observed charge, the
limit and the host usize maximum. tui_serve_outbound returns 0 to
drop, 1 for text, 2 for binary or a code in 1000 through 4999 for
close. Charge data before enqueue. A failed send keeps the charge.
Close sends the converted reason and leaves the counter untouched.

## shared/text.lsrk

* TuiText holds role, start and count as u32 in this order. A role is
  selected by the consumer. Ranges index the caller's byte arena.
* tui_text_create appends the bytes and publishes one row. The result
  is its index or 0xffffffff on refusal.
* tui_text_find returns the first matching role and exact bytes or
  0xffffffff. The caller supplies only rows published by this owner.
* tui_text_edit replaces one live row's byte range and retains its role.
  Prior ranges remain readable. An unknown index or failed allocation
  returns false without publishing a change. Failed appends may consume
  unreferenced bytes. Release the arena after the transaction.
* tui_text_copy requires room for the published range and copies that
  range into an initialized destination.

The owner preserves bytes, including NUL. Consumers accepting untrusted
text validate UTF-8 before publishing. See shared/text_test.lsrk for
a sibling consumer and for bounded storage refusal.

SecurityPolicy uses the same rows. Within one policy role 0 denotes a
host and role 1 an origin. Duplicates are allowed. The serve consumer
normalizes before insertion and comparison, and keeps its allow flag
with the serialized table. Independent policies require separate arenas.

## shared/artifact.lsrk

TuiArtifact stores epoch u64, mask u32, plan u32 and ibc u32 in order.
Pass the byte, text and artifact arenas together. The mask is at most 3.
Bit 0 selects plan and bit 1 selects bytecode. An absent side has index
0xffffffff. A present side can have zero bytes. Creation appends one
version. Finding returns the newest version of the requested epoch, or
0xffffffff. Editing checks slot and epoch, appends the chosen side and
replaces that index in the current row. A failed operation can consume
unpublished storage. Retain all three arenas until every reader retires.

## Data held across group calls

The following modules are in shared/. Import the named record and
functions from its module and any nested descriptor from types.lsrk.
The caller supplies the original frozen types.lsrk unchanged alongside
the sibling modules. All IDs of strings, artifacts and external handles
are u32 indices in the caller's session. A sequence of such entries
uses a list handle. No handle here is a native pointer.

Except for text and artifact, each module owns rows within an arena
lent by the caller. The owner u64 identifies an arena lifetime, and the
token u64 identifies an entry for that owner. Use a fresh owner after
reset. Creating a row appends a version and returns its index or
0xffffffff. Finding a row searches newest first by both identifiers.
Editing requires a live slot in the supplied arena. It returns false
without writing if either identifier differs. Multiple versions of
one key can coexist. This is a linear search within one transaction.

For callbacks, hook tags are numbered from one in the listed order.
The request function checks the owner and target, then returns a
TuiRequest carrying the selected op, handle, epoch, ticket and range.
An absent target, stale owner or unknown hook returns op zero.
The VM or platform supplies the actual completion.

| Module | Public record | Functions | Purpose or hook order |
| --- | --- | --- | --- |
| artifact.lsrk | TuiArtifact | tui_artifact_create, tui_artifact_find, tui_artifact_edit | Versioned plan and bytecode spans, presence mask and epoch |
| reload_diagnostic.lsrk | TuiReloadDiagnosticRow | tui_reload_diagnostic_create, tui_reload_diagnostic_find, tui_reload_diagnostic_edit | TuiDiagnostic |
| root_frame.lsrk | TuiRootFrameRow | tui_root_frame_create, tui_root_frame_find, tui_root_frame_edit | base, count, cursor, parent, receiver, function, flags |
| kernel_metrics_registry.lsrk | TuiKernelMetricsRegistryRow | tui_kernel_metrics_registry_create, tui_kernel_metrics_registry_find, tui_kernel_metrics_registry_edit | name, entry, ordinal, readers, retired |
| wake_callback.lsrk | TuiWakeCallbackRow | tui_wake_callback_create, tui_wake_callback_find, tui_wake_callback_edit, tui_wake_callback_request | Pipe, Channel |
| reload_result.lsrk | TuiReloadResultRow | tui_reload_result_create, tui_reload_result_find, tui_reload_result_edit | TuiResult |
| reload_status.lsrk | TuiReloadStatusRow | tui_reload_status_create, tui_reload_status_find, tui_reload_status_edit | TuiStatus |
| worker_reload_event.lsrk | TuiWorkerReloadEventRow | tui_worker_reload_event_create, tui_worker_reload_event_find, tui_worker_reload_event_edit | TuiEvent |
| property_request.lsrk | TuiPropertyRequestRow | tui_property_request_create, tui_property_request_find, tui_property_request_edit, tui_property_request_request | Get, Put, Coerce, Intern |
| captured_logs.lsrk | TuiCapturedLogsRow | tui_captured_logs_create, tui_captured_logs_find, tui_captured_logs_edit | stderr, text, ordinal |
| reload_socket.lsrk | TuiReloadSocketRow | tui_reload_socket_create, tui_reload_socket_find, tui_reload_socket_edit | fd, closed, read_buffer, write_queue, cursor |
| kernel_metrics_entry.lsrk | TuiKernelMetricsEntryRow | tui_kernel_metrics_entry_create, tui_kernel_metrics_entry_find, tui_kernel_metrics_entry_edit | name, is_vm, generation, last_us, last_error |
| control_msg.lsrk | TuiControlMsgRow | tui_control_msg_create, tui_control_msg_find, tui_control_msg_edit | TuiControl |
| hot_reload_ctx.lsrk | TuiHotReloadCtxRow | tui_hot_reload_ctx_create, tui_hot_reload_ctx_find, tui_hot_reload_ctx_edit | enabled, generation, staging, status, hot_obj, bag, listeners, unsubscribe, disposer_queue, commits, promise_table, timers, next_request, event_tx, wake, metrics |
| reload_hook.lsrk | TuiReloadHookRow | tui_reload_hook_create, tui_reload_hook_find, tui_reload_hook_edit, tui_reload_hook_request | Commit, Dispose, Status |
| timer_hooks.lsrk | TuiTimerHooksRow | tui_timer_hooks_create, tui_timer_hooks_find, tui_timer_hooks_edit, tui_timer_hooks_request | SetTimeout, SetInterval, ClearTimeout, ClearInterval |
| generation_ring.lsrk | TuiGenerationRingRow | tui_generation_ring_create, tui_generation_ring_find, tui_generation_ring_edit | generation, plan, ibc, ordinal, retired |
| http_reply.lsrk | TuiHttpReplyRow | tui_http_reply_create, tui_http_reply_find, tui_http_reply_edit | kind, status, headers, body, socket_id, upgrade, latest |
| latest_binary_slot.lsrk | TuiLatestBinarySlotRow | tui_latest_binary_slot_create, tui_latest_binary_slot_find, tui_latest_binary_slot_edit | data, notified, budget, limit, length |
| lazy_tokio_runtime.lsrk | TuiLazyTokioRuntimeRow | tui_lazy_tokio_runtime_create, tui_lazy_tokio_runtime_find, tui_lazy_tokio_runtime_edit | commands, join_handle, running |
| listener_commands.lsrk | TuiListenerCommandsRow | tui_listener_commands_create, tui_listener_commands_find, tui_listener_commands_edit | kind, server_id, listener, scheme_host, policy, connections, request_limit, budget, max_buffer, shutdown, events, wake, next_request |
| serve_event.lsrk | TuiServeEventRow | tui_serve_event_create, tui_serve_event_find, tui_serve_event_edit | kind, server_id, request_id, socket_id, method, url, headers, body, guard, remote, ws_key, reply, outbound, permit, code, reason |
| upgrade_config.lsrk | TuiUpgradeConfigRow | tui_upgrade_config_create, tui_upgrade_config_find, tui_upgrade_config_edit | ingress, max_pending, max_payload, max_outbound |
| ws_outbound.lsrk | TuiWsOutboundRow | tui_ws_outbound_create, tui_ws_outbound_find, tui_ws_outbound_edit | kind, bytes, code, reason |
| surface_js_context.lsrk | TuiSurfaceJsContextRow | tui_surface_js_context_create, tui_surface_js_context_find, tui_surface_js_context_edit | store, wake, listeners, methods, unsubscribe, generation, staging, registrations |
| surface_listener.lsrk | TuiSurfaceListenerRow | tui_surface_listener_create, tui_surface_listener_find, tui_surface_listener_edit, tui_surface_listener_request | Caps, Change, Present |
| vm_raster_kernel_override.lsrk | TuiVmRasterKernelOverrideRow | tui_vm_raster_kernel_override_create, tui_vm_raster_kernel_override_find, tui_vm_raster_kernel_override_edit | generation, tripped, pending, streak, metrics, wake, sender, thread |
| dev_supervisor_opts.lsrk | TuiDevSupervisorOptsRow | tui_dev_supervisor_opts_create, tui_dev_supervisor_opts_find, tui_dev_supervisor_opts_edit | TuiSupervisor |
| export_names.lsrk | TuiExportNamesRow | tui_export_names_create, tui_export_names_find, tui_export_names_edit | name, origin, ordinal |
| worker_config.lsrk | TuiWorkerConfigRow | tui_worker_config_create, tui_worker_config_find, tui_worker_config_edit | TuiWorkerConfig |
| source_signature.lsrk | TuiSourceSignatureRow | tui_source_signature_create, tui_source_signature_find, tui_source_signature_edit | TuiSignature |
| aot_boot_spec.lsrk | TuiAotBootSpecRow | tui_aot_boot_spec_create, tui_aot_boot_spec_find, tui_aot_boot_spec_edit | TuiAot |
| coalescer_state.lsrk | TuiCoalescerStateRow | tui_coalescer_state_create, tui_coalescer_state_find, tui_coalescer_state_edit | source, dirty, dirty_all, trailing, trailing_all, in_flight, tickets |
| promise_context.lsrk | TuiPromiseContextRow | tui_promise_context_create, tui_promise_context_find, tui_promise_context_edit | plan, capability, source, return_type, pending_replies, next_id, reply_tx, failures, wake |
| promise_hook.lsrk | TuiPromiseHookRow | tui_promise_hook_create, tui_promise_hook_find, tui_promise_hook_edit, tui_promise_hook_request | Resolve, Reject |
| settled_reply.lsrk | TuiSettledReplyRow | tui_settled_reply_create, tui_settled_reply_find, tui_settled_reply_edit | TuiReply |
| source_sets.lsrk | TuiSourceSetsRow | tui_source_sets_create, tui_source_sets_find, tui_source_sets_edit | name, resource, mutation |
| staging_invalidations.lsrk | TuiStagingInvalidationsRow | tui_staging_invalidations_create, tui_staging_invalidations_find, tui_staging_invalidations_edit | source, all, ordinal |
| worker_cmd.lsrk | TuiWorkerCmdRow | tui_worker_cmd_create, tui_worker_cmd_find, tui_worker_cmd_edit | TuiCommand |
| active_server.lsrk | TuiActiveServerRow | tui_active_server_create, tui_active_server_find, tui_active_server_edit | generation, handler, shutdown, budget, limit |
| active_socket.lsrk | TuiActiveSocketRow | tui_active_socket_create, tui_active_socket_find, tui_active_socket_edit | server_id, socket, outbound, credit, max_outbound, latest |
| pending_request.lsrk | TuiPendingRequestRow | tui_pending_request_create, tui_pending_request_find, tui_pending_request_edit | server_id, remote, ws_key, reply, upgrade, status, headers |
| serve_handler.lsrk | TuiServeHandlerRow | tui_serve_handler_create, tui_serve_handler_find, tui_serve_handler_edit, tui_serve_handler_request | Request, Resolve, Reject, BodyResolve, BodyReject, Headers, Stop, Send, Close |
| serve_js_context.lsrk | TuiServeJsContextRow | tui_serve_js_context_create, tui_serve_js_context_find, tui_serve_js_context_edit | runtime, event_tx, event_rx, wake, next_server, next_socket, next_request, generation, staging, servers, pending, sockets, handlers, headers |
| driver_state.lsrk | TuiDriverStateRow | tui_driver_state_create, tui_driver_state_find, tui_driver_state_edit | phase, swap, sequence, generation, requests, started, deadline, report |
| kernel_history.lsrk | TuiKernelHistoryRow | tui_kernel_history_create, tui_kernel_history_find, tui_kernel_history_edit | name, generation, artifact, previous |
| kernel_stage_outcome.lsrk | TuiKernelStageOutcomeRow | tui_kernel_stage_outcome_create, tui_kernel_stage_outcome_find, tui_kernel_stage_outcome_edit | TuiKernelStage |
| pending_swap.lsrk | TuiPendingSwapRow | tui_pending_swap_create, tui_pending_swap_find, tui_pending_swap_edit | sequence, generation, requests, started, staged_plan, effective_plan, plan_bytes, ibc_bytes, has_ts, rollback, cause |
| undo_target.lsrk | TuiUndoTargetRow | tui_undo_target_create, tui_undo_target_find, tui_undo_target_edit | kind, kernel, ordinal |
| compiled_ts.lsrk | TuiCompiledTsRow | tui_compiled_ts_create, tui_compiled_ts_find, tui_compiled_ts_edit | bytecode, profile, exports |
| digest_cache.lsrk | TuiDigestCacheRow | tui_digest_cache_create, tui_digest_cache_find, tui_digest_cache_edit | path, modified_secs, modified_nanos, known, size, digest |
| kernel_actor_cmd.lsrk | TuiKernelActorCmdRow | tui_kernel_actor_cmd_create, tui_kernel_actor_cmd_find, tui_kernel_actor_cmd_edit | kind, source, params, out_len, deadline, reply |
| kernel_vm_state.lsrk | TuiKernelVmStateRow | tui_kernel_vm_state_create, tui_kernel_vm_state_find, tui_kernel_vm_state_edit | vm, function, source_root, source_capacity, result_root, result_capacity |
| budget_guard.lsrk | TuiBudgetGuardRow | tui_budget_guard_create, tui_budget_guard_find, tui_budget_guard_edit | counter, bytes, released |
| surface_bytes.lsrk | TuiSurfaceBytesRow | tui_surface_bytes_create, tui_surface_bytes_find, tui_surface_bytes_edit | data, size, format, stride |
| build_opts.lsrk | TuiBuildOptsRow | tui_build_opts_create, tui_build_opts_find, tui_build_opts_edit | dev, dev_args, contract, ts, output, mode, profile, target, bundler, stub, embeds, dts, snapshot, gzip, minify, no_lockdown, debounce, auto_reload, overlay, watch, extra_paths, kernels |
| reload_socket_buffers.lsrk | TuiReloadSocketBuffersRow | tui_reload_socket_buffers_create, tui_reload_socket_buffers_find, tui_reload_socket_buffers_edit | read, write, head, offset, closed |
| wire_diag.lsrk | TuiWireDiagRow | tui_wire_diag_create, tui_wire_diag_find, tui_wire_diag_edit | TuiDiagnostic |
| wire_header.lsrk | TuiWireHeaderRow | tui_wire_header_create, tui_wire_header_find, tui_wire_header_edit | kind, pid, profile, mode, auto_reload, phase, pending_contract, pending_ts, diagnostics, sequence, plan_length, ibc_length, path, ok, generation, rolled_back, slots, route_reset, duration, request_id, enabled, name |
| dev_reload_opts.lsrk | TuiDevReloadOptsRow | tui_dev_reload_opts_create, tui_dev_reload_opts_find, tui_dev_reload_opts_edit | fd, auto_reload, overlay |
| value_traversal.lsrk | TuiValueTraversalRow | tui_value_traversal_create, tui_value_traversal_find, tui_value_traversal_edit | node, schema, depth, tag, child, count, parent, root, prefix |
