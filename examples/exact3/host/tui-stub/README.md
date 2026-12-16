# exact-tui-stub in Laser K

Experimental port of the single-file terminal runtime and packager.
[PLAN.md](PLAN.md) defines publication, cleanup and integration order.
[GROUPS.tsv](GROUPS.tsv) assigns every Rust file. This directory's
[coverage.csv](coverage.csv) tracks reload. The other six groups
each have one coverage table under their own directory. The surface group owns [surface/](surface/README.md).
The lead owns reload, serve and the independent [surface controllers](controllers/README.md).
The four remaining groups are ready for staffing. Each Rust path has
one group assignment. Both surface adapters report coverage, so the
aggregate uses the strongest verified result per path. The public interface
table describes the design. The [report](REPORT.md) and coverage tables
identify the implemented parts and [blockers](BLOCKERS.md).

[SEAMS.tsv](SEAMS.tsv) ranks the Rust data and callbacks by the line
counts of their original consumers. Those counts overlap. Twenty-one of
the 63 interfaces have live K consumers. The other 42 are published
for adoption. [EXPORTS.md](EXPORTS.md) lists the API and lifetime
rules. [LEAD-NOTES.md](LEAD-NOTES.md) maps operations to consumers.
[NEEDS.md](NEEDS.md) lists types owned by other crates.

## Current ownership

| Rust file | Status | What runs |
| --- | --- | --- |
| src/wake.rs | complete, rung 2 | K owns setup, flag changes, signal, drain, error exits and release order. Rust lends two owned descriptors, executes each requested OS operation and retains the OS error. |
| src/reload.rs | complete, rung 2 | K controls installation, dispatch, callback and timer retirement, promises, status loans, diagnostic text, metrics and history. Rust performs VM, locking, atomic, channel and handle operations. |
| [controllers](controllers/README.md) · wire.rs | complete, rung 2 | K selects signatures and directs Plan argument decoding, schema traversal, root lifetimes, diagnostics and reply encoding. Rust reads Plan rows, holds VM resources and lends output storage. |
| [controllers](controllers/README.md) · surface_js.rs | complete, rung 2 | K controls API installation, native commands, typed frames, staging, wake decisions, listener delivery, reentry and disposal. Rust performs the requested VM and terminal operations. |
| src/lib.rs | complete, rung 2 | K selects visibility, module names and reexports for all eight feature configurations. Rust renders declarations from the manifest. |
| [serve](serve/README.md) · serve_js/helpers.rs | complete, rung 2 | K owns policy entries, matching, conversion choices, VM request order and cleanup. Rust supplies argument conversion, heap access and requested VM effects. |
| [serve](serve/README.md) · serve_js.rs, net_rt.rs | partial, rung 2 | K drives default installation, net admission, credit, latest-frame replacement, WebSocket sends, close codes and generation teardown. Rust retains net method registration, live maps, HTTP, WebSocket transport and scheduling. |
| [kernel](kernel/README.md) · kernel_override.rs | partial, rung 2 | K evaluates numeric intrinsics and selects buffer reuse and fault transitions. Rust retains the live actor, heap, GC and raster calls. |
| [build](build/README.md) · ipc.rs, supervisor.rs, bin/exact_tui_build.rs | partial, rung 2 | K validates frame boundaries, splits plan and bytecode into owned ranges, filters names, splits embed specs and checks option conflicts. Rust retains WireHeader and WireDiag serde, compiler, watcher, process and socket operations. |
| [worker](worker/README.md) · worker.rs | partial, rung 2 | K advances refresh cells and selects scheduling, wake and timeout actions. Rust owns maps, channels, thread, Promise roots and VM execution. |
| [driver](driver/README.md) · dev_driver.rs, bin/exact_tui_stub.rs | partial, rung 2 | K selects reload actions, poll times, profiles and chords and parses mode and dimensions. Rust retains the staged payload, swap, terminal and executable startup. |
| tests/*.rs | untouched, rung 0 | Fifteen tests exercise the mixed package. Two additional tests need TCP. No file has every input replayed by a K implementation. |

The lead’s scratch reload, surface and wire modules take declarations and VM
imports from the original files. They copy no function bodies. The adapter supplies the
public Rust representations, including derives, and synchronous effects
requested by the K controllers. K chooses which slot to use, which
root to detach and when to publish. The host retains VM handles and
immutable Arc references in the corresponding slots. The registry lock
spans a complete metric snapshot. A callback runs outside the context
borrow so it may reenter. The original VM implements GC and stack
inspection. No rung 3 or Rust test-file replay is claimed here.

### Size

Line counts include blanks and comments in tracked source files,
including both surface adapters. Generated ABI bindings are excluded.
The adapter and test rows are scaffolding. Installation includes
the adapter directories, integrate.py, reload_port.py and facade.py.
The K provider count includes the overlapping numeric files checked
during staging.

| Files | Lines |
| --- | ---: |
| Reload and both surface implementations | 2,453 |
| Serve, kernel, build, worker and driver K | 753 |
| Shared K implementations | 2,197 |
| types.lsrk | 179 |
| Vendor K | 5,259 |
| Rust adapters | 4,612 |
| Python adapter installation | 669 |
| Rust probes and benchmarks | 4,506 |
| K replay helpers and tests | 4,221 |
| K reproducers | 4 |
| Other Python, JavaScript and shell harness | 3,480 |
| Generated oracle/vectors.txt files | 3,618 |

## Public interface

Rust names are grouped by module. The crate root reexports the same
objects without allocating or copying. Each K function below has a
`tui_` prefix. Descriptors are in [types.lsrk](types.lsrk). Their
owners import rows from [shared](shared/README.md). A name in the
table can denote a command of its owner's step function. The caller
owns byte loans for the duration of a call. K owns the indices, logical
lengths, publication and release. A host slot retains the corresponding
OS descriptor or VM root while live.

| Rust module and public items | K counterpart and owner |
| --- | --- |
| lib, reload::ipc | facade. K selects module visibility and reexports. Unix dev enables ipc and dev_driver, dev enables kernel_override, Unix builder enables supervisor. wake is private. |
| reload::FailureOrigin { Structural, AsyncRejected } | TuiReply.origin, set once by worker |
| ReloadPhase { Idle, Compiling, Staged, WaitingForMatch, Applying, Error }, parse, as_str | phase, label. Driver publishes TuiStatus.phase |
| OverlayMode { Auto, ErrorsOnly, Off }, default, parse_strict, as_str | overlay, label. Driver publishes TuiStatus.overlay |
| ReloadDiagnostic { file, line, column, id, message, fix }, default, simple, format_one_line | TuiDiagnostic, retain and diagnostic. Creator owns strings until transfer, formatter returns the initialized byte count |
| ReloadStatus, ReloadResult and their defaults | TuiStatus, TuiResult, status and shape. Driver owns active state, worker owns last delivered copy |
| KernelMetricsEntry, default, set_vm_active, set_aot_active, set_fault, record_call_us, last_error | TuiMetric, metric. Entry owns activity, generation, elapsed time and fault slot |
| KernelMetricsRegistry, default, entry, snapshot, KernelOverrideSnapshot | metric_index, metric_insert, snapshot, metric_ms and kernel_mode. Registry owns ordered names and entry handles. Snapshot caller owns copies |
| WorkerReloadEvent { StageResult, RequestReload, RequestRollback, SetAutoReload, SetOverlay, ResetKernel } | TuiEvent. Worker transfers to driver on successful send |
| install_hot_reload_api, clear_hot_reload_api | boot, dispatch, hot_step, shape, vm_text and admit. The session owns state bag, listener array, unsubscribe and hot object roots |
| set_hot_reload_staging, set_hot_reload_visible_generation, dispatch_reload_status | boot, hot_step, status, retain, diags and retire. Worker owns staged and visible generations separately |
| install_staging_timer_guard, cancel_staging_timers, commit_staging_timers | boot, hot_timer, pin and retire. Staging owns timer roots until clear or commit |
| dispose_hot_gen, run_on_commit_for_gen, settle_reload_request | pin, hot_take, retire and retire_message. Detach generation listeners and hooks or the request root before invoking user code |
| current_stub_profile | profile, label. Immutable build flags |
| GenerationEntry, GenerationTuple, GenerationRing, new, push, current, can_rollback, pop_to_previous | TuiGeneration, ring. Driver owns bounded history and transfers cloned artifact references to rollback |
| ipc::MAX_FRAME_BYTES, ControlMsg { Hello, Status, ReloadBundle, DtsUpdated, ReloadAck, RequestReload, SetAutoReload, RequestRollback, KernelOverride, ClearKernelOverride, KernelStatus }, encode_msg, decode_frame | TuiControl, build_frame for lengths, build_payload for received bundles and overrides. Rust retains encode_msg and decode_frame JSON. Sender owns frame until queued. Receiver accepts at most 32 MiB per body |
| ignore_sigpipe, ReloadSocket, from_stream, from_inherited_fd, raw_fd, is_closed, has_pending_write, send, flush_writes, poll_read | build_frame for polling. Socket adopts validated fd, owns cursors, queues and close |
| dev_driver::DevReloadDriver, new, status, trigger_rollback | driver_profile and driver_advance. Driver owns pending swap, deadline, history, undo and status |
| InteractiveDriver::wants_sigusr2, extra_fd, on_extra_fd, on_tick, intercept_key, on_sigusr2, next_deadline, overlay | driver_key and driver_deadline. Terminal supplies ticks, keys and completions, borrows deadline and overlay |
| kernel_override::VmRasterKernelOverride, stage_from_ibc, generation, is_tripped, has_pending_fault, take_pending_fault, debug_root_counts, Drop | kernel_numeric and kernel_finish. Actor owns generation, roots, streak, fault and termination |
| PixelRasterOverride::rasterize | kernel_buffer and kernel_finish. Actor owns input and output buffers until a completed reply |
| serve_js::install_serve_tui_api, drain_serve_events, set_serve_reload_state, dispose_serve_for_gen, clear_serve_tui_api | serve_stub and serve_stub_text select the inert methods. serve_admit and serve_name cover admission. serve_credit directs atomic byte charges. serve_outbound selects text, binary, close or drop. serve_retire selects server, socket and pending request cleanup. The net host retains maps, roots and the event loop |
| supervisor::DevSupervisorOpts, run_dev_supervisor | TuiSupervisor and build_watch. Supervisor owns child, timers, watched files and compile queue |
| format_tui_dts, emit_dts_atomic, extract_ts_exports, missing_exports_for_plan, compile_ibx_kernel | dts, emit_dts, exports, missing_exports, compile_kernel. Builder owns temporary bytes, module closure and diagnostics |
| DigestCache, default, hashes_computed, digest, collect_ts_import_files, scan_contract_digests, scan_ts_digests | digest, imports, scan. Supervisor owns path, mtime, length, hash and count |
| surface_js::install_surface_tui_api, set_surface_reload_state, dispose_surface_listeners_for_gen, clear_surface_tui_api | surface_boot, surface_context, surface_step, surface_field, surface_entry, surface_add and surface_take. K retains generation keys and listener names. VM holds only the corresponding roots |
| dispatch_capabilities_changed, dispatch_surfaces_changed, dispatch_surfaces_presented | surface_event, surface_list, surface_route, surface_buffer, frame, surface_mount and surface_field. K selects the item, callback, cleanup and completion. Terminal publishes geometry and acknowledgments |
| wire::source_signature, decode_call_args_to_js, encode_js_result_to_plan_bytes | TuiSignature, signature, args, wire_action, wire_walk, wire_batch, wire_note, wire_debug and wire_emit. Plan is borrowed. Each synchronous host frame holds its VM root until K selects cleanup |
| worker::AotBootSpec, WorkerConfig, TsWorkerBridge, spawn, Drop | TuiAot, TuiWorkerConfig, spawn, worker_step. Bridge owns thread, wake pair, queues and shutdown |
| kernel_metrics, wake_handle, stage_ts_reload, commit_reload, abort_ts_reload, notify_reload_status, settle_reload_request, drain_reload_events | TuiCommand, TuiEvent, worker_step. Bridge shares handles and transfers commands and results |
| take_structural_failures, exit_code, take_captured_logs, has_in_flight_or_dirty, wait_for_async_settle | worker_query and worker_settle. Bridge owns drain cursors, outstanding work and exit state |
| CallHandler::call, should_quit, is_async, dispatch_async, on_cancelled, drain_replies, take_refresh_sources, wake_fd, clear_wake, has_engine_work | worker_step. Bridge owns ticket identity and coalescing, transfers settled replies |
| CallHandler::surfaces, on_capabilities_changed, on_surfaces_changed, on_surfaces_presented | worker_step. Bridge lends the store and posts TuiSurface events |
| exact-tui-build and exact-tui-stub binary entry points | build_options, build_embed, driver_inline and driver_dims. Each process owns its arguments, outputs and exit code |

## Reproduce

Run `./check.sh build` for the fleet's joined build. It needs Python 3,
LASER and LASER_LEAN_CHECK. It compiles the seven groups and their
shared K in release mode with Lean for native64 and wasm32. It runs
no tests, invokes no Rust tools and leaves evidence.json unchanged.
The command prints the paths of libjoined.a and joined.wasm under a
fresh directory in CARGO_TARGET_DIR/tui, falling back to TMPDIR/tui.
Both builds must succeed. The default check and `record` run this
same command before starting Rust. A failed production build stops
the run before it can update the vectors or evidence.

For the full check supply LASER, LASER_LEAN_CHECK, K_PIN,
EXACT3_PIN, the pinned Rust toolchain, CARGO_TARGET_DIR and LASER_CACHE_DIR.
Set RUST_TREE to the disposable Exact3 root. The lane environment also
allows the default $LANE_ROOT/rust. The full check uses Cargo offline
with the lockfile, Python 3 and Node. It builds a private copy of this
package under CARGO_TARGET_DIR, leaving the source tree unchanged.

* `./check.sh` builds and verifies the archive, regenerates Rust observations
  for comparison with the committed vectors, tests the shared imports,
  runs all group checks in TSV order, builds the joint archive,
  runs the lead cases on three K arms and Wasm,
  challenges explicit mutations and parser inputs, runs both Cargo suites
  and checks that bypassing each K binding fails. For the complete files
  and selected IPC and serve operations it also discards successful K answers.
  It writes evidence.json only after success. The seeded_faults section
  lists each changed expression and the failed test command. A file can
  reuse these results only with matching compiler and Rust pins, host,
  implementation, joined dependencies, test vectors, scripts and edits.
  The command log lists the jobs actually run. Hashes of the focused
  controller samples and their K inputs live in each group's samples.json.
  Old compiler samples are excluded from the current counts.
* `./check.sh seam` checks waiting counts, exports and per-group handoffs
  and tests any changed sibling contract. `./check.sh prefixes` repeats
  the combined import tests at each step of the publication order.
  See [shared/README.md](shared/README.md) for individual mutations.
* `./check.sh k` builds both verified archives without the Exact3 source.
  `./check.sh replay` runs the combined reload and surface vectors without a Rust build.
* `./check.sh record` refreshes vectors from the unmodified crate before
  running the same checks. Review the diff before accepting new answers.
* `./serve/check.sh controllers` verifies the credit, inert, lifecycle
  and outbound samples. Pass one name to focus on a changed file. Controller commands
  skip matching samples. All kmutate commands use fixed K vectors first
  with at most 40 faults and two jobs. Run only on changed K or tests.
* `./check.sh credit-bench` compares queue traces with the stock listener
  in nine triples and writes serve/bench.csv. It opens no sockets.
* `./check.sh outbound-bench` compares 30,000 in-memory send and close
  calls per child. It writes serve/outbound-bench.csv.
* `./check.sh units` runs kmutate on the additional reload controllers
  and facade. An optional module name limits the run. The TSV files
  under reload keep the results and account for equivalent edits.
* `./controllers/check.sh mutate` samples the lead’s surface controllers. Pass a module
  name to run one file. See [controllers/research.md](controllers/research.md).
* `./check.sh mutate` runs kmutate on the original reload and surface modules
  and writes mutation-results.tsv. A timeout or unexplained survivor fails.
  Optionally name a module, for example `./check.sh mutate wake`, to focus
  the run without replacing the aggregate. In each of the other five
  directories, run that group's ./check.sh mutate for its own sample.
* `./check.sh surface-bench` times resize delivery and a Plan list round trip
  through Ibex. It checks every result and writes controllers/bench.csv.
* `./check.sh payload-bench` compares the original IPC receive expressions
  with the K payload adapter in an optimized binary. See
  [build/research.md](build/research.md) for the costs at three sizes.
* `./check.sh bench` measures generation history at capacity eight, prints
  nine paired triples and writes bench.csv. The Rust control uses the same
  workload as the first Rust arm.

The integration checks use the default builder, crypto and dev-reload
features. The two serve tests use TCP with the net feature and were
excluded by the lane's network restriction. Cargo metadata enumerates workspace dependents each run.
The native K archive and Wasm replay share the same K source and vectors.
Wasm runs the pure controller tests, including scripted syscall replies.
The live VM and pipe probes run on the native host only.


The wire comparison treats a non-finite JS number as a refusal. It
compares accepted binary64 numbers by their bytes, including signed
zero. Frame conversion checks the Rust integer result of each numeric
input, including NaNs. See [controllers/research.md](controllers/research.md)
for coverage and the VM operations supplied by the host.
