# exact-tui-stub in Laser K

Experimental port of the single-file terminal runtime and packager.
[PLAN.md](PLAN.md) defines publication, cleanup and integration order.
[GROUPS.tsv](GROUPS.tsv) assigns every Rust file. This directory's
[coverage.csv](coverage.csv) tracks the lead group only. Other groups
report in their own directories. The table is the interface design.
Coverage and evidence determine which bodies actually run in K.

## Public interface

Rust names are grouped by module. The crate root reexports the same
objects without allocating or copying. Each K function below has a
`tui_` prefix. Types are in [types.lsrk](types.lsrk). A name in the
table can denote a command of its owner's step function. The caller
owns byte loans for the duration of a call. K owns the indices, logical
lengths, publication and release. A host slot retains the corresponding
OS descriptor or VM root while live.

| Rust module and public items | K counterpart and owner |
| --- | --- |
| lib, reload::ipc | Module visibility and reexports below. Unix dev enables ipc and dev_driver, dev enables kernel_override, Unix builder enables supervisor. wake is private. |
| reload::FailureOrigin { Structural, AsyncRejected } | TuiReply.origin, set once by worker |
| ReloadPhase { Idle, Compiling, Staged, WaitingForMatch, Applying, Error }, parse, as_str | phase, label. Driver publishes TuiStatus.phase |
| OverlayMode { Auto, ErrorsOnly, Off }, default, parse_strict, as_str | overlay, label. Driver publishes TuiStatus.overlay |
| ReloadDiagnostic { file, line, column, id, message, fix }, default, simple, format_one_line | TuiDiagnostic, diagnostic. Creator owns strings until transfer, formatter returns the initialized byte count |
| ReloadStatus, ReloadResult and their defaults | TuiStatus, TuiResult, defaults. Driver owns active state, worker owns last delivered copy |
| KernelMetricsEntry, default, set_vm_active, set_aot_active, set_fault, record_call_us, last_error | TuiMetric, metric. Entry owns activity, generation, elapsed time and fault slot |
| KernelMetricsRegistry, default, entry, snapshot, KernelOverrideSnapshot | metric_index, metric_ms. Registry owns ordered names and entry handles. Snapshot caller owns copies |
| WorkerReloadEvent { StageResult, RequestReload, RequestRollback, SetAutoReload, SetOverlay, ResetKernel } | TuiEvent. Worker transfers to driver on successful send |
| install_hot_reload_api, clear_hot_reload_api | hot_install, hot_clear. VM session owns state bag, listener array, unsubscribe and hot object roots |
| set_hot_reload_staging, set_hot_reload_visible_generation, dispatch_reload_status | hot_generation, hot_status. Worker owns staged and visible generations separately |
| install_staging_timer_guard, cancel_staging_timers, commit_staging_timers | hot_timer. Staging owns timer roots until clear or commit |
| dispose_hot_gen, run_on_commit_for_gen, settle_reload_request | hot_take. Detach generation listeners and hooks or the request root before invoking user code |
| current_stub_profile | profile, label. Immutable build flags |
| GenerationEntry, GenerationTuple, GenerationRing, new, push, current, can_rollback, pop_to_previous | TuiGeneration, ring. Driver owns bounded history and transfers cloned artifact references to rollback |
| ipc::MAX_FRAME_BYTES, ControlMsg { Hello, Status, ReloadBundle, DtsUpdated, ReloadAck, RequestReload, SetAutoReload, RequestRollback, KernelOverride, ClearKernelOverride, KernelStatus }, encode_msg, decode_frame | TuiControl, encode_msg, decode_frame. Sender owns frame until queued. Receiver accepts at most 32 MiB per body |
| ignore_sigpipe, ReloadSocket, from_stream, from_inherited_fd, raw_fd, is_closed, has_pending_write, send, flush_writes, poll_read | socket_step. Socket adopts validated fd, owns cursors, queues and close |
| dev_driver::DevReloadDriver, new, status, trigger_rollback | driver_step. Driver owns pending swap, deadline, history, undo and status |
| InteractiveDriver::wants_sigusr2, extra_fd, on_extra_fd, on_tick, intercept_key, on_sigusr2, next_deadline, overlay | driver_step. Terminal supplies ticks, keys and completions, borrows deadline and overlay |
| kernel_override::VmRasterKernelOverride, stage_from_ibc, generation, is_tripped, has_pending_fault, take_pending_fault, debug_root_counts, Drop | kernel_stage, kernel_step. Actor owns generation, roots, streak, fault and termination |
| PixelRasterOverride::rasterize | raster. Actor owns input and output buffers until a completed reply |
| serve_js::install_serve_tui_api, drain_serve_events, set_serve_reload_state, dispose_serve_for_gen, clear_serve_tui_api | serve_step. Server owns roots, listeners, active requests, sockets and byte credits. Disabled build installs the inert interface |
| supervisor::DevSupervisorOpts, run_dev_supervisor | TuiSupervisor, supervise. Supervisor owns child, timers, watched files and compile queue |
| format_tui_dts, emit_dts_atomic, extract_ts_exports, missing_exports_for_plan, compile_ibx_kernel | dts, emit_dts, exports, missing_exports, compile_kernel. Builder owns temporary bytes, module closure and diagnostics |
| DigestCache, default, hashes_computed, digest, collect_ts_import_files, scan_contract_digests, scan_ts_digests | digest, imports, scan. Supervisor owns path, mtime, length, hash and count |
| surface_js::install_surface_tui_api, set_surface_reload_state, dispose_surface_listeners_for_gen, clear_surface_tui_api | surface_step. VM session owns retained method and listener slots |
| dispatch_capabilities_changed, dispatch_surfaces_changed, dispatch_surfaces_presented | TuiSurface, surface_step. Terminal store publishes geometry and acknowledgments |
| wire::source_signature, decode_call_args_to_js, encode_js_result_to_plan_bytes | TuiSignature, signature, args, reply. Plan borrowed, converter owns traversal stack and temporary roots |
| worker::AotBootSpec, WorkerConfig, TsWorkerBridge, spawn, Drop | TuiAot, TuiWorkerConfig, spawn, worker_step. Bridge owns thread, wake pair, queues and shutdown |
| kernel_metrics, wake_handle, stage_ts_reload, commit_reload, abort_ts_reload, notify_reload_status, settle_reload_request, drain_reload_events | TuiCommand, TuiEvent, worker_step. Bridge shares handles and transfers commands and results |
| take_structural_failures, exit_code, take_captured_logs, has_in_flight_or_dirty, wait_for_async_settle | worker_step, wait. Bridge owns drain cursors, outstanding work and exit state |
| CallHandler::call, should_quit, is_async, dispatch_async, on_cancelled, drain_replies, take_refresh_sources, wake_fd, clear_wake, has_engine_work | worker_step. Bridge owns ticket identity and coalescing, transfers settled replies |
| CallHandler::surfaces, on_capabilities_changed, on_surfaces_changed, on_surfaces_presented | worker_step. Bridge lends the store and posts TuiSurface events |
| exact-tui-build and exact-tui-stub binary entry points | build, boot. Each process owns its arguments, outputs and exit code |

## Reproduce

Use the port environment with LASER, LASER_LEAN_CHECK, K_PIN, EXACT3_PIN,
CARGO_TARGET_DIR and LASER_CACHE_DIR. Set RUST_TREE to the disposable
Exact3 tree. Run `./check.sh` here and `./check.sh bench` for raw pairs.
