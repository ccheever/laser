# TUI group integration

Kernel, build, worker and driver are open and ready. Their directories
contain earlier partial ports. Start from that group's coverage.csv and
run its check.sh independently before the root integration. Only the lead
edits the root table, shared declarations and joined build. Record
requests under “For the lead” in your group's NOTES.md.

## Surface group at 2eb275736a

The merge takes the complete surface tree from integration, including
the group's six-file order, coverage, evidence, benchmark and notes.
The earlier lead controllers, tests, adapter and measurements now live
in controllers/. The combined check runs the same listener lifetime
and wire diagnostic assertions through both adapters. The joined K
source includes both owners, their three test suites and the Plan
formatter. Group writers can continue working in surface/ without
editing the other adapter.

Decisions on surface/NOTES.md follow. The current record layouts stay
frozen. Five additional imports now have live consumers in the group.

* SurfaceBytes remains a call-scoped loan. Keep copying the K snapshot
  on handoff. A future terminal retain must bind owner and token to
  the accepted frame. Replacement and clear drop the store's reference.
  Only the final reader may report release for that pair. An earlier
  completion cannot free the replacement. See NEEDS.md.
* WakeCallback hook 2 remains Channel. The synchronous shim can use
  that route for its one installed target. Reserve hook 3 for an
  external callback when the worker publishes a target table. The
  worker must pin the closure for the current generation, release
  its lock before invocation and retire the target after all calls
  return. The current request function rejects hook 3.
* CapturedLogs rows carry the ordinal supplied by the shared sink.
  Assign it under the worker's existing lock, publish only on a
  successful append and return that ordinal before unlocking.
  Independent producer arenas cannot allocate global ordinals.
  Defer a shared append entry until worker owns the sink.
* RootFrame and PropertyRequest may carry indices only within a live
  VM scope. The VM owns lookup and re-rooting after collection.
  On coercion failure retain the exception and the live root range
  until the caller consumes both. A callback reentering the VM needs
  a nested scope. Keep the synchronous bridge until Ibex supplies
  these completions.
* Keep the page directory private to the surface group for now.
  Listener fragments require UTF-8 boundaries and callback ordering.
  Frame pages own bytes only until transfer. Neither directory crosses
  into the worker. Use a u64 absolute offset and total length, request
  a bounded page when the offset falls outside the current loan and
  commit the cursor only after the actual length matches. Delivery's
  queue follows this pattern. The existing per-page owner and token
  suffice for the handoff. Keep the final reader requirement on
  SurfaceBytes. The Rust directory and wide offsets remain partial.
* Keep SourceSignature table loans local to a transaction. A reusable
  Plan handle needs a provider generation and invalidation on swap.
  Retire old generations only after their last active lookup.

### Surface check failure on December 16

At 2eb275736a the independent `surface/oracle/mutations.py::verify`
stops the full surface check with `AssertionError: ('stale sweep inputs', ...)`
for signature, session, conversion and properties. All nine K input
digests match. The four older samples set fast to false and read
the *current* parent mutate function for a historical launcher.
That function changed in c58d6941c6 to use the required fast stage.
The old launcher at 594a51c4b7 hashes to
`5c7f497e4a61bc2f40417b6b88d62d0fc12545b455fc2030ade7babcaf4b3da5`.
Today's function hashes to
`ebe1456e5df438f31b1df7a3ac82bfe1e456b7ba9853e779342957b58d51faa0`.

Surface should keep the exact historical launcher text as a fixture
for these four records and verify it against the saved digest. Keep
the live fast runner for changed files, the K input checks and the
existing results. Do not execute the old launcher or repeat unchanged
sweeps. The new storage runner already supplies the fast command with
two jobs and a 40-fault cap. The joint replay does not run this
independent historical check.

The proposed change is available in the lead lane root as
`host-tui-stub-surface-history.patch`. In scratch it verified all
nine launcher and input pairs, then refused three separate one-byte
changes to the historical fixture, signature K and frame tests.
The patch is for the surface owner. No change was made to surface/.

The parent exercises a multi-page UTF-8 string through both wire
adapters. Plan's num_text is now the sole source of that formatter
in the joined build. Keep the Plan provider's debug ABI.

## Joined build

The coordinator merged the production command in b69541768e.
A clean clone at 2eb275736a built both release targets with Lean
in 14.565 seconds. The command log contained only the two builds.
The earlier standalone commit c566ee6d12 remains in the history.
The root check and `record` run `./check.sh build` before Rust.

Keep production files in the group order, controller manifest or
shared catalog. The build reports omitted files before invoking
Laser. Put fixtures in oracle/ or tests/ and compiler examples in
repro/. The surface directory remains identical to integration.

## Serve integration

The 03:39 and 03:58 UTC merges on December 16 found aa4e82d684
and no new group requests. The lead took serve in a08e0fc12f.
Worker can use the existing default-profile install and drain calls.
With net enabled, use serve_credit for BudgetGuard and LatestBinarySlot.
Keep the slot lock until K returns its terminal result. During disposal,
serve_retire consumes the three map projections from ActiveServer,
ActiveSocket and PendingRequest. Apply the whole plan before running
user code or delivering the next event. A missing server can still
have pending requests. Never discard an empty binary payload merely
because its byte charge is zero. See EXPORTS.md and serve/README.md.

The net send and close handlers now import TuiWsOutboundRow from
ws_outbound.lsrk through serve/outbound.lsrk. Finish any JS coercion
before borrowing the socket map. Use tui_serve_outbound for the
producer decision. The runtime still owns the queue receiver and
its byte release. No change to a shared layout is required.

## Surface and wire integration

The lead took surface after checking origin for another writer. No group
submitted a shared type request at the aa4e82d684 merge. The provider
added NumAction in num/records.lsrk and the lead refreshed that file
unchanged. No frozen declaration changed. The 03:04 and 03:24 UTC
checks on December 16 found the same integration tip and no open
type requests. The joined check passed all seven groups with the
surface and wire controllers. The surface row is done at rung 2.

Worker can call the surface API with the existing terminal store and wake
handle. Supply a borrowed batch to the delivery functions and let K
capture each listener count before calling into JS. Retire a generation
before releasing the provider's roots. The wire entry points expect a
borrowed Plan and parameter IDs. Temporary roots are local to the call.
See surface/README.md for the K names and storage lifetimes.

## Compiler update 7

The full inventory is available. Reload now uses ReloadHook and TimerHooks
for requests and ReloadDiagnostic with OwnedText for diagnostic loans.
The checked-in scratch adapter imports Rust API declarations and executes
K operations. The old chain of edits to individual Rust bodies is gone.
When adding a module keep the test under oracle. Test reports must include
a complete entry with at least one test for every named source.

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
`_create`, `_find` and `_edit`. A callback also exposes `_request`. The
field list and tag order are in EXPORTS.md. These replace the listed
Rust storage and routing operations. Each table lists the original
consumers. The instructions below describe how to adopt the remaining
published owners. Only the coverage tables credit a whole source file.

Use `_create` to append a version at insertion, `_find` to resolve the
newest version for the owner and token, and `_edit` to update a known
slot after checking the lookup succeeded. Before releasing an arena,
retire every outstanding use of its indices. The callback request
selects a dispatch operation. The host still performs the requested
effect. Never turn a declined operation into a callback.

### reload

Use GenerationRing rows for the GenerationEntry storage behind the
GenerationTuple projection. The plan and bytecode indices refer to
the borrowed artifact's spans. The existing ring function decides
which slot to retire. For KernelOverrideSnapshot use the registry's
name and entry references, then read the entry and convert last_us
with tui_metric_ms. The owner still serializes the snapshot.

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

Use ValueTraversal in wire.rs for the traversal stack. Save the
parent index and the next child before a VM request. Keep the
RootFrame live when resuming the parent. SurfaceListener selects
the callback. SurfaceBytes identifies its frame storage. The
terminal provider must release a frame after the last reader.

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

For RuntimeCmd use the ListenerCommands kind and the fields of
StartListenerCmd. Store IngressPolicy in UpgradeConfig.ingress.
PendingRequest.upgrade indexes the configuration for PendingUpgrade.
Use the socket ID as the token of the configuration and the matching
LatestBinarySlot. That slot carries LatestBinaryState. UpgradePrep
borrows the request's server and address and gets the two handler
targets from the session. A pending upgrade becomes an ActiveSocket
only after successful publication. The existing helper controller
already handles the temporary roots in helpers.rs.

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

Use KernelActorCmd for the mailbox entry, with params and reply
as provider handles. On completion, look up the KernelVmState for
that lifetime before reusing a rooted result. Keep the input and
output buffer lifetimes separate. A missed deadline must still
retire the request and its retained roots.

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

Use the ControlMsg and WireHeader rows for the two projections of
the same control frame. Associate diagnostics by WireDiag indices.
ReloadSocket holds the descriptor and queue references. Retain the
ReloadSocketBuffers head and offset across partial writes. The
artifact ranges are valid only until the receiving arena resets.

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

For TsWorkerBridge, carry WorkerCmd, WorkerReloadEvent and
SettledReply rows across their respective queues. Use the promise
ID as the PromiseContext token. Its capability, source and return
type fields hold PendingPromise. Resolve the token before dispatch
through PromiseHook and retire it on delivery or cancellation.
CoalescerState holds the per-source dirty and trailing flags.
Do not reset an arena with an outstanding ticket.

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

Use DriverState for DevReloadDriver's active phase and PendingSwap
for a proposed transaction. Carry the staged and effective plan
handles separately. Keep the previous KernelHistory entry reachable
through UndoTarget until commit. At rollback, restore the previous
artifact before releasing the staged bytes.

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
