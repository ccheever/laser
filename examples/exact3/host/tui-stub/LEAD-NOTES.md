# TUI group integration

The lead owns all seven groups with the original published paths. No group request for a shared type change had
landed on the first integration pass. Add requests under “For the lead”
in your group's NOTES.md. Decisions will appear here by group.

## All writers

All 20 shared records passed by value through sibling modules on the
three native arms and Wasm with compiler update 3. Import by name from
an unchanged scratch sibling types.lsrk. Keep the public record names
and layouts. The root check runs landed group checks in the order in
GROUPS.tsv, then builds a joint archive. A group's order file can list
production sources and dependencies one relative path per line. Without
one the root reads top-level *.lsrk in that group's directory. Keep test
scaffolding in oracle. Prefix project symbols with tui_ and the group
name where needed to prevent collisions. Keep your own coverage.csv.

## Compiler update 4

The lead claimed serve, kernel, build, worker and driver in dependency
order. No additional writer or shared type request arrived. All 20 record
imports work on this pin. Private helpers and a single generated binding
still require joins. No shared layout or readiness changed. Each group
runs independently. The root verifies all 19 coverage entries, checks
the vendored dependencies and builds one static library. The runtime
audit requires successful K calls from the adapted default tests. The
serve feature remains disabled in those tests.

## Compiler update 6

SEAMS.tsv lists the Rust state that blocked each source at entry to
this pass. Counts overlap and remain attached to that inventory.
Published means a K consumer can import and use the owner. Adopted
means at least one production path uses it. Only coverage.csv status
counts a whole Rust file. External providers are listed in NEEDS.md.

The common import is shared/text.lsrk. Import TuiText, tui_text_create,
tui_text_find, tui_text_edit and tui_text_copy into the consuming file.
Lend a pair of arenas for the entire transaction. Never reuse their
indices across a reset. The first call sites are in serve/policy.lsrk.
The following lists give the affected Rust paths and their remaining
work. Shared text alone frees only the helper row with its effect
controller and policy builder.

### reload

Use the text owner in reload.rs for diagnostic file, id, message and
fix, and kernel names and errors. The service still needs a live VM.

### surface

Use it in surface_js.rs for event and surface identifiers and in
wire.rs for property names and reply strings. Borrow the view only
until the next VM effect. The object stack still needs rooted values.

### serve

helpers.rs and net_rt.rs use tui_policy_make and tui_policy_has over
TuiText rows in place of the two HashSet builders and lookups.
tui_helper_next, tui_helper_view and tui_helper_literal order the
remaining helper effects. The adapter executes the requests and
converts addresses, strings and heap values. This frees helpers.rs.
serve_js.rs can put header and request strings into the same storage
model. Transport and the listener lifecycle remain partial.

### kernel

Use the text owner in kernel_override.rs to retain fault messages
until delivery. Caller handles must remain valid across the actor
reply. No root may escape a VM operation without a pin.

### build

In ipc.rs the receive path now uses build/payload.lsrk in place of
the Rust ReloadBundle and KernelOverride checks and slices. It imports
TuiArtifact and tui_artifact_create from shared/artifact.lsrk and
TuiText and tui_text_copy from shared/text.lsrk. K returns the mask,
lengths and bytes. Header serde still keeps ipc.rs partial.

Use the text owner for WireDiag in ipc.rs, import and export names in supervisor.rs
and embed names and options in bin/exact_tui_build.rs. The control
codec and compiler still need separate owners.

### worker

Use it for source names and captured log strings in worker.rs. Keep
the arena with the worker until all queued deliveries retire.

### driver

Use it for kernel identifiers and overlay text in dev_driver.rs and
argument strings in bin/exact_tui_stub.rs. Retain the old arena until
the active swap commits or rolls back.

## Shared row imports

Import the named module from shared/. Each prefix below exposes
_create, _find and _edit. A callback also exposes _request. The
field list and tag order are in EXPORTS.md. These replace the listed
Rust storage and routing operations. Publishing a type alone does
not free the rest of a source file.

### reload

| Rust owner | Module | Operations prefix | Waiting rows |
| --- | --- | --- | --- |
| ArtifactBytes | artifact.lsrk | tui_artifact | reload.rs |
| ReloadDiagnostic | reload_diagnostic.lsrk | tui_reload_diagnostic | reload.rs |
| RootFrame | root_frame.lsrk | tui_root_frame | reload.rs |
| KernelMetricsRegistry | kernel_metrics_registry.lsrk | tui_kernel_metrics_registry | reload.rs |
| ReloadResult | reload_result.lsrk | tui_reload_result | reload.rs |
| ReloadStatus | reload_status.lsrk | tui_reload_status | reload.rs |
| WorkerReloadEvent | worker_reload_event.lsrk | tui_worker_reload_event | reload.rs |
| PropertyRequest | property_request.lsrk | tui_property_request | reload.rs |
| CapturedLogs | captured_logs.lsrk | tui_captured_logs | reload.rs |
| KernelMetricsEntry | kernel_metrics_entry.lsrk | tui_kernel_metrics_entry | reload.rs |
| HotReloadCtx | hot_reload_ctx.lsrk | tui_hot_reload_ctx | reload.rs |
| ReloadHook | reload_hook.lsrk | tui_reload_hook | reload.rs |
| TimerHooks | timer_hooks.lsrk | tui_timer_hooks | reload.rs |
| GenerationRing | generation_ring.lsrk | tui_generation_ring | reload.rs |

### surface

| Rust owner | Module | Operations prefix | Waiting rows |
| --- | --- | --- | --- |
| RootFrame | root_frame.lsrk | tui_root_frame | wire.rs, surface_js.rs |
| WakeCallback | wake_callback.lsrk | tui_wake_callback | surface_js.rs |
| PropertyRequest | property_request.lsrk | tui_property_request | wire.rs, surface_js.rs |
| CapturedLogs | captured_logs.lsrk | tui_captured_logs | surface_js.rs |
| SurfaceJsContext | surface_js_context.lsrk | tui_surface_js_context | surface_js.rs |
| SurfaceListener | surface_listener.lsrk | tui_surface_listener | surface_js.rs |
| SourceSignature | source_signature.lsrk | tui_source_signature | wire.rs |
| SurfaceBytes | surface_bytes.lsrk | tui_surface_bytes | surface_js.rs |
| ValueTraversal | value_traversal.lsrk | tui_value_traversal | wire.rs |

### serve

| Rust owner | Module | Operations prefix | Waiting rows |
| --- | --- | --- | --- |
| RootFrame | root_frame.lsrk | tui_root_frame | serve_js/helpers.rs, serve_js.rs |
| PropertyRequest | property_request.lsrk | tui_property_request | serve_js/helpers.rs, serve_js.rs |
| HttpReply | http_reply.lsrk | tui_http_reply | serve_js/net_rt.rs, serve_js.rs |
| LatestBinarySlot | latest_binary_slot.lsrk | tui_latest_binary_slot | serve_js/net_rt.rs, serve_js.rs |
| LazyTokioRuntime | lazy_tokio_runtime.lsrk | tui_lazy_tokio_runtime | serve_js/net_rt.rs, serve_js.rs |
| ListenerCommands | listener_commands.lsrk | tui_listener_commands | serve_js/net_rt.rs, serve_js.rs |
| ServeEvent | serve_event.lsrk | tui_serve_event | serve_js/net_rt.rs, serve_js.rs |
| UpgradeConfig | upgrade_config.lsrk | tui_upgrade_config | serve_js/net_rt.rs, serve_js.rs |
| WsOutbound | ws_outbound.lsrk | tui_ws_outbound | serve_js/net_rt.rs, serve_js.rs |
| ActiveServer | active_server.lsrk | tui_active_server | serve_js.rs |
| ActiveSocket | active_socket.lsrk | tui_active_socket | serve_js.rs |
| PendingRequest | pending_request.lsrk | tui_pending_request | serve_js.rs |
| ServeHandler | serve_handler.lsrk | tui_serve_handler | serve_js.rs |
| ServeJsContext | serve_js_context.lsrk | tui_serve_js_context | serve_js.rs |
| BudgetGuard | budget_guard.lsrk | tui_budget_guard | serve_js/net_rt.rs |

### kernel

| Rust owner | Module | Operations prefix | Waiting rows |
| --- | --- | --- | --- |
| ArtifactBytes | artifact.lsrk | tui_artifact | kernel_override.rs |
| ReloadDiagnostic | reload_diagnostic.lsrk | tui_reload_diagnostic | kernel_override.rs |
| RootFrame | root_frame.lsrk | tui_root_frame | kernel_override.rs |
| KernelMetricsRegistry | kernel_metrics_registry.lsrk | tui_kernel_metrics_registry | kernel_override.rs |
| WakeCallback | wake_callback.lsrk | tui_wake_callback | kernel_override.rs |
| KernelMetricsEntry | kernel_metrics_entry.lsrk | tui_kernel_metrics_entry | kernel_override.rs |
| VmRasterKernelOverride | vm_raster_kernel_override.lsrk | tui_vm_raster_kernel_override | kernel_override.rs |
| KernelActorCmd | kernel_actor_cmd.lsrk | tui_kernel_actor_cmd | kernel_override.rs |
| KernelVmState | kernel_vm_state.lsrk | tui_kernel_vm_state | kernel_override.rs |

### build

| Rust owner | Module | Operations prefix | Waiting rows |
| --- | --- | --- | --- |
| ArtifactBytes | artifact.lsrk | tui_artifact | ipc.rs, supervisor.rs, bin/exact_tui_build.rs |
| ReloadDiagnostic | reload_diagnostic.lsrk | tui_reload_diagnostic | ipc.rs, supervisor.rs |
| ReloadSocket | reload_socket.lsrk | tui_reload_socket | ipc.rs, supervisor.rs |
| ControlMsg | control_msg.lsrk | tui_control_msg | ipc.rs, supervisor.rs |
| DevSupervisorOpts | dev_supervisor_opts.lsrk | tui_dev_supervisor_opts | supervisor.rs, bin/exact_tui_build.rs |
| ExportNames | export_names.lsrk | tui_export_names | supervisor.rs, bin/exact_tui_build.rs |
| CompiledTs | compiled_ts.lsrk | tui_compiled_ts | supervisor.rs |
| DigestCache | digest_cache.lsrk | tui_digest_cache | supervisor.rs |
| BuildOpts | build_opts.lsrk | tui_build_opts | bin/exact_tui_build.rs |
| ReloadSocketBuffers | reload_socket_buffers.lsrk | tui_reload_socket_buffers | ipc.rs |
| WireDiag | wire_diag.lsrk | tui_wire_diag | ipc.rs |
| WireHeader | wire_header.lsrk | tui_wire_header | ipc.rs |

### worker

| Rust owner | Module | Operations prefix | Waiting rows |
| --- | --- | --- | --- |
| ArtifactBytes | artifact.lsrk | tui_artifact | worker.rs |
| ReloadDiagnostic | reload_diagnostic.lsrk | tui_reload_diagnostic | worker.rs |
| RootFrame | root_frame.lsrk | tui_root_frame | worker.rs |
| KernelMetricsRegistry | kernel_metrics_registry.lsrk | tui_kernel_metrics_registry | worker.rs |
| WakeCallback | wake_callback.lsrk | tui_wake_callback | worker.rs |
| ReloadResult | reload_result.lsrk | tui_reload_result | worker.rs |
| ReloadStatus | reload_status.lsrk | tui_reload_status | worker.rs |
| WorkerReloadEvent | worker_reload_event.lsrk | tui_worker_reload_event | worker.rs |
| CapturedLogs | captured_logs.lsrk | tui_captured_logs | worker.rs |
| HotReloadCtx | hot_reload_ctx.lsrk | tui_hot_reload_ctx | worker.rs |
| ReloadHook | reload_hook.lsrk | tui_reload_hook | worker.rs |
| TimerHooks | timer_hooks.lsrk | tui_timer_hooks | worker.rs |
| SurfaceJsContext | surface_js_context.lsrk | tui_surface_js_context | worker.rs |
| SurfaceListener | surface_listener.lsrk | tui_surface_listener | worker.rs |
| WorkerConfig | worker_config.lsrk | tui_worker_config | worker.rs |
| SourceSignature | source_signature.lsrk | tui_source_signature | worker.rs |
| AotBootSpec | aot_boot_spec.lsrk | tui_aot_boot_spec | worker.rs |
| CoalescerState | coalescer_state.lsrk | tui_coalescer_state | worker.rs |
| PromiseContext | promise_context.lsrk | tui_promise_context | worker.rs |
| PromiseHook | promise_hook.lsrk | tui_promise_hook | worker.rs |
| SettledReply | settled_reply.lsrk | tui_settled_reply | worker.rs |
| SourceSets | source_sets.lsrk | tui_source_sets | worker.rs |
| StagingInvalidations | staging_invalidations.lsrk | tui_staging_invalidations | worker.rs |
| WorkerCmd | worker_cmd.lsrk | tui_worker_cmd | worker.rs |

### driver

| Rust owner | Module | Operations prefix | Waiting rows |
| --- | --- | --- | --- |
| ArtifactBytes | artifact.lsrk | tui_artifact | dev_driver.rs, bin/exact_tui_stub.rs |
| ReloadDiagnostic | reload_diagnostic.lsrk | tui_reload_diagnostic | dev_driver.rs |
| KernelMetricsRegistry | kernel_metrics_registry.lsrk | tui_kernel_metrics_registry | dev_driver.rs |
| WakeCallback | wake_callback.lsrk | tui_wake_callback | dev_driver.rs |
| ReloadResult | reload_result.lsrk | tui_reload_result | dev_driver.rs |
| ReloadStatus | reload_status.lsrk | tui_reload_status | dev_driver.rs |
| WorkerReloadEvent | worker_reload_event.lsrk | tui_worker_reload_event | dev_driver.rs |
| ReloadSocket | reload_socket.lsrk | tui_reload_socket | dev_driver.rs, bin/exact_tui_stub.rs |
| KernelMetricsEntry | kernel_metrics_entry.lsrk | tui_kernel_metrics_entry | dev_driver.rs |
| ControlMsg | control_msg.lsrk | tui_control_msg | dev_driver.rs |
| GenerationRing | generation_ring.lsrk | tui_generation_ring | dev_driver.rs |
| VmRasterKernelOverride | vm_raster_kernel_override.lsrk | tui_vm_raster_kernel_override | dev_driver.rs |
| WorkerConfig | worker_config.lsrk | tui_worker_config | bin/exact_tui_stub.rs |
| DriverState | driver_state.lsrk | tui_driver_state | dev_driver.rs |
| KernelHistory | kernel_history.lsrk | tui_kernel_history | dev_driver.rs |
| KernelStageOutcome | kernel_stage_outcome.lsrk | tui_kernel_stage_outcome | dev_driver.rs |
| PendingSwap | pending_swap.lsrk | tui_pending_swap | dev_driver.rs |
| UndoTarget | undo_target.lsrk | tui_undo_target | dev_driver.rs |
| DevReloadOpts | dev_reload_opts.lsrk | tui_dev_reload_opts | bin/exact_tui_stub.rs |
