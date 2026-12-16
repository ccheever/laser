# exact-gpu-vulkan in Laser K

This is an experimental, staged port. [PLAN.md](PLAN.md) defines ownership
and [GROUPS.tsv](GROUPS.tsv) assigns the crate. [Coverage](coverage.csv)
covers core only. The lead currently owns the [adapter ledger](adapter/coverage.csv).
Every open group keeps its own local ledger and the lead runs its checker
in a disposable copy.
Shipping Rust still owns the integrated backend. The following table
is the interface contract across all feature sets. An entry is planned
until linked evidence covers its Rust file. Rust re-exports appear once.
The original exchange records follow [shared.lsrk](shared.lsrk). Scalar copies
have value semantics, and debug-only counters stay conditional.

## Shared interfaces on compiler 3214567e

[SEAMS.tsv](SEAMS.tsv) ranks 32 modules by the physical size of their
waiting files. See [EXPORTS.md](EXPORTS.md) for stable names,
[LEAD-NOTES.md](LEAD-NOTES.md) for the affected files by group and
[NEEDS.md](NEEDS.md) for missing upstream interfaces. All 32 modules
run in a shared consumer. The production build hoists each caller's
imports and keeps the other helpers in a sibling. Eleven modules have
complete consumers. The new validation and flight tables preserve
the original schema. Publication alone earns no file credit. The [adapter ABI](adapter/README.md) describes
the request sequence, borrowed storage, numeric fields and release order.
The [aggregate](combined-evidence.json) records the original group checks
and indexes the additional adapter reports separately.

## Implemented boundary

The lead's core group covers four Rust source files and one test file,
816 lines in total. See [evidence](evidence.json) and the
[calling convention](PLAN.md#core-calls-available-now).
The [workers group](workers/README.md) adds five source files, two of
them partial, and two replayed test files. Each subsequent group records
the Rust items reached through K, the native calls still outstanding and
its own reproducer. See [the report](REPORT.md) for totals and
[combined evidence](combined-evidence.json) for the joined build.

| Owner | What K decides | Storage and release |
|---|---|---|
| Native results | Error and submission variants, device loss, point names, failure and reason text | K owns the typed outcome. Its byte range borrows caller storage. The caller also lends the output buffer. |
| Wire conversion | All 17 enum translations and both usage masks | Pure values. No retained memory. |
| Adapter profile | Extension request order, promotion, features, enabled names, limits, grant and diagnostic bytes | Caller lends the immutable inputs, ordered answers and output buffers. K publishes a complete profile on success. |
| Pass bindings | Fixed slots, sparse ordering, equality, reservation and rollback | K owns one arena per namespace. Destroy the owner at the end of the pass. |
| Chain timing | Tag issuance, ten-record FIFO, deadlines, expiry, reports and eviction | Caller lends 32 words for the life of a chain. K owns their interpretation. Drain before release. |
| Worker queue and joins | Growth, work order, one-batch fallback, retry and close | One pool loan and one per handle. Rust holds locks, closures and OS handles. |
| Pipeline cache | Admission order, digest, device key, read limits and refusal bytes | File and byte loans stay with the caller. The accepted payload borrows the input. |
| Launch and pipelines | Warm-up modules and descriptor, registration, rollback, transfer, sticky loss and size query | Retain a generation until worker joins finish. The scripted host does not qualify the Vulkan driver. |

The Rust overlay maps typed values to words and executes requested extension
lookups. The bridge instruments successful generated calls to distinguish
tests that reach K from tests that only compile. Shipping code and physical
device creation, submission and cleanup outside these rows remain in Rust.

## Public surface

Names in the middle column are K functions, rows or operations on the given
owner. Queue means GraphicsQueue in either mode. Requests call a single host
operation and return a completion as specified in the plan.

| Rust item | K interface | Who publishes and releases |
|---|---|---|
| Path (Legacy, Core, Extension), Profile and all fields | GvProfile, gv_profile_select | Adapter owns selected copy. Seven path tags select native operations. |
| Profile::supported_capabilities | gv_supported_capabilities | Pure projection of selected feature words. |
| DriverId, PhysicalDeviceType | raw Vulkan i32 tags | Borrowed property snapshot from adapter. |
| SurfacePlatform (Headless, Xlib, Wayland, Android) | GvFeatures.platform and GvContext.platform | Queue pins one platform per generation. |
| VulkanAdapter::select, open | gv_adapter_choose, gv_adapter_open | Selected adapter holds instance until transfer or drop. |
| VulkanAdapter::properties, driver_id, name, supported_capabilities | GvAdapter.properties, driver, gv_adapter_name, gv_supported_capabilities | Adapter lends properties and returns copied name, optional driver and bits. |
| PIPELINE_CACHE_LIMIT, read_saved_pipeline_cache | GV_CACHE_LIMIT, gv_cache_read | K bounds read and owns bytes. Caller keeps file. |
| PipelineCacheReport (loaded, refusal, created, reported, hits, stage_hits), warm | GvCacheReport, gv_cache_warm | Queue retains counters and optional refusal text, returns borrowed report. |
| Counters and validation_entries_read | GvCounters, gv_validation_entries_read | Queue owns all event counts and returns snapshots. |
| GraphicsQueue, VulkanDevice, PacedVulkanDevice | GvQueue and GvMode.paced 0 or 1 | Frame thread owns generation and children, releasing through gv_queue_close. |
| VulkanDevice::new, with_validation, with_surfaces | gv_queue_open with validation and platform inputs | Queue publishes after context, features and limits succeed. |
| Queue::with_trusted_pipeline_cache, save_pipeline_cache, pipeline_cache, unread_warm_launch | gv_queue_open, gv_cache_seal, GvQueue.cache, gv_cache_unread | Trusted input is borrowed. Caller gets saved bytes. Queue retains refusal and feedback. |
| Queue::profile, adapter_identity, device_type, name | GvContext.profile, gv_queue_identity, gv_queue_type, gv_adapter_name | Queue returns copies from the live generation. |
| Queue::take_validation_messages, counters, reset_counters | gv_queue_messages, gv_queue_counters, gv_queue_reset_counters | Drain diagnostics once. Copy or reset counts. |
| Queue::register_shaders, register_pinned_manifest, register_manifest, check_manifest | gv_queue_register, gv_queue_pinned, gv_queue_manifest, gv_queue_check_manifest | Validate bundle, pin or census, then publish staged modules together. Caller retains input bytes. |
| Queue::offscreen_target, attach_headless_surface | gv_queue_offscreen, gv_surface_attach_headless | Queue owns extent or new surface after admission. |
| Queue::attach_window, reattach_window, attach_native_surface, attach_android_surface | gv_window_attach, gv_window_renew, gv_window_native, gv_window_android | Surface owns retained reference. Host executes creation callback or native attach. |
| Queue::resize_surface, resize_window, read_surface, surface_lost, detach_surface | gv_surface_resize, gv_surface_resize_window, gv_surface_read, gv_surface_lost, gv_surface_detach | Surface retains pending readback and old chain until release. |
| Queue::is_lost, lose_device, awaits_present_fault, recover_device, close_with_validation_messages, Drop | gv_queue_lost, gv_queue_lose, gv_queue_awaits_fault, gv_queue_recover, gv_queue_close | Queue owns loss, retained generations, teardown and final diagnostic drain. |
| Device::capabilities, generation, compiles_source, submit, poll | GvQueue.capabilities, generation, false, gv_queue_submit, gv_queue_poll | Queue validates and stages each frame, commits accepted work and drains replies in order. |
| VulkanBinding (instance, physical_device, device, queue_family_index, queue_index), VulkanDevice::binding | GvBinding, gv_adapter_binding | Borrow valid until loss or destruction. Queue keeps submission rights. |
| VulkanProvider::instance_extensions, requires_fences, api_version, create_instance, physical_device, create_device | gv_runtime with six operation tags in trait order | Runtime lends inputs and transfers successful creations to adapter. |
| VulkanDevice::with_provider, submit_to_image, drain_images | gv_runtime, gv_commands_submit_image, gv_commands_drain_images | Runtime owns the lent image. Flight retains dependent views until drain, including uncertain submissions. |
| monotonic_ns | gv_clock_now | Clock request returns ns in the executor's clock domain. |
| DisplayUpdate (at, target, period), UpdateRequest, UpdateSink | GvUpdate, GvSource.run, GvSource | Sink owns one pending update and run identity. |
| UpdateSink::requested, publish, observed, fail, exited | gv_sink_requested, gv_sink_publish, gv_sink_observed, gv_sink_fail, gv_sink_exited | Sink filters late callbacks, posts one fault and wakes the frame thread. |
| UpdateSource::now, start, ready, resume, stop, end, park | gv_source_step with seven operation tags in trait order | Executor retains source through refused stop and pending join. Host performs thread and clock requests. |
| AndroidWindow::from_owned_raw, Send, Drop | gv_window_take, gv_window_release | One NDK reference moves to the frame thread, then releases once. |
| AndroidUpdateSource, Default, UpdateSource implementation | GvSource, gv_source_step | Lazily starts and collects the callback worker. |
| VulkanFrameExecutor::with_source, android, Drop | GvExecutor, gv_executor_new, gv_executor_android, gv_executor_close | Executor owns source, closing generation and deadlines across waits. |
| FrameExecutor::Binding, wait, updates, poll_by, expires, visible, rate | unit, gv_executor_step with corresponding operation | Frame thread consumes wake, deadline, update or rest and controls visibility and rate. |
| FrameExecutor::register, end_generation, close_retained_generation, recover, open | gv_executor_step with corresponding operation | Executor drives queue registration, generation handoff, closure and recovery. |
| host_window module, Fault, VulkanDevice::test_window_fault, hold_test_completion, attach_test_window | GvTrace, gv_window_test_fault, gv_window_hold, gv_window_test_attach | Feature-only test driver owns injected results and completion holds. |

## Reproduce

Run `./check.sh build` for the production K graph alone. Set `LASER`,
`LASER_LEAN_CHECK`, `LASER_CACHE_DIR` and `CARGO_TARGET_DIR` and use
Python 3.10 or newer. Both targets run Lean. The full check builds the native
worker session separately under `worker/`. The native archive
`libvulkan.a`, bindings in `abi/`, `vulkan.wasm` and logs go under
`$CARGO_TARGET_DIR/vulkan_join/`. After both targets succeed, `build.json`
in that directory records the source digests, group order, compiler
commands and Lean counts. This mode needs no Rust tree, Cargo, Node.js,
test vectors or prebuilt group artifacts.

For the full check also set EXACT3_PIN, K_PIN and RUSTUP_TOOLCHAIN. Set RUST_TREE to
the pinned Exact3 copy if the environment does not already provide its
location. Use Cargo with the offline registry,
kmutate, Node.js with WebAssembly and the native toolchain. On macOS the check prefers an installed
SDK 26 when SDKROOT is unset. Run the commands sequentially in this directory.

| Command | Scope |
|---|---|
| ./check.sh build | Compile all production K for native64 and wasm32 with Lean. Run no tests or Rust builds. |
| ./check.sh | Run all landed checkers, validate group ledgers, test the shared records, link the combined archive and write combined-evidence.json plus lead evidence. |
| ./check.sh joined or ./check.sh seams | Check the schema, ledgers and joined native and wasm32 library. Run all shared module tests and the joined Wasm result oracle. |
| ./check.sh rows | Check 103 editable Vulkan record imports and two device integrations on all four builds. |
| ./check.sh test | Replay the core vectors without Rust sources. Run workers/check.sh test for the worker vectors. |
| ./check.sh integration | Recapture, compare the native workspaces and trace completed bridge calls. |
| ./check.sh mutations | Verify the core campaigns, rerun changed inputs and check core semantic faults. |
| ./check.sh targeted | Verify input hashes for the 39 deliberate group changes and replay changed files. |
| ./check.sh linked | Rebuild the joint library and replay all 11 added implementation harnesses through its unmodified bindings. |
| ./check.sh bench | Print seven alternating pairs of elapsed nanoseconds, checksums and peak process RSS for mixed image usage. |
| ./check.sh record | Deliberately refresh oracle/vectors from the Rust reference. Review any change before committing. |

The full checker retains each writer's exit status. If access or
admission fails after a complete native replay, the root verifies
the fresh replay logs and continues with the independent target and
archive checks. The final status still fails. On Darwin the disposable
Rust copies expose the pin's existing rustix, web fixture and manifest
dependencies to the three host-independent harnesses. The worker
checker verifies committed sweep keys when its private cache is absent.
See [the current failures](LEAD-NOTES.md) before interpreting totals.

Linux additionally runs the gpu-census workspace tests and requires a
completed K selection call. This needs the qualification driver, validator
and the dependent's build prerequisites. The Rust library is absent on
macOS and wasm32. When the Android Rust target is installed the runner
also checks the library and two dependent interfaces. It records upstream
Android test build failures separately, failing on a divergence between
stock and overlay. These cross-checks execute no Android code.

## Mutation checks

`./check.sh` renders the fixed vectors before comparing their hashes
to the [original records](oracle/sweep-history.json). Checks include
the source under test and the exact shared and vendor prefixes it uses.
Unchanged results keep their original compiler. Only entries marked
`verified` are from the current pin. Earlier results are marked
`archived` until the common freeze. A changed replay uses that file's
fixed Wasm vectors with `kmutate --fast`. A survivor runs the native
test arms or the release byte comparison for the result renderer.
Both commands must first pass on the unchanged source. The maximum is
40 faults and two jobs per file. Timeouts never count as refusals.

Run `python3 oracle/test_fault_run.py` to check the cache rules without
starting a campaign. [The runner](oracle/fault_run.py) checks stored
hashes and records how often a full comparison was necessary.

## Dependencies and size

[Vendor revisions](vendor-revisions.tsv) pin the device and manifest K
trees and the base snapshot 006 radix formatter. No local stand-in is in
use. Only the device bit predicate and radix helper are needed by core.
The root check prints matching published snapshots for every base copy.
The formatter used here must match the newest one. Inactive nested copies
in device and manifest stay byte-identical to those peer trees and are
checked against their declared snapshot. No nested base file enters
the Vulkan build. The [device imports](device-row-evidence.json) exercise
unchanged handle, command and shader key modules alongside Vulkan
objects, formats and shader rows. These two tests add no source claims.

The core has 401 lines of K implementation, 487 lines of shared integer
declarations and 6,446 vendored K lines. Excluded scaffolding consists
of 451 Rust lines and 11 K lines in oracle/adapter, 930 Rust lines,
164 K lines, 27 Rust template lines and 1,527 Python lines and 18 JavaScript lines directly in oracle,
and 38 shell lines.
Worker counts appear in [its README](workers/README.md).
Counts are physical lines and exclude generated bindings and data.

The 11 later implementation groups add 675 production K lines. The 13
new directories also contain 922 handwritten Rust harness lines and
209 Python lines. The group READMEs give their individual counts.
Generated ABI files and pinned Rust fragments exist only in scratch.
The 39 additional entry points are mapped in the final section of
[PLAN.md](PLAN.md). The original schema remains unchanged.

Update 6 adds 1,105 K production lines in shared/ and 127 in
adapter/reason.lsrk. Its test scaffolding adds 1,021 K lines beside the
shared modules and 20 K, 95 Rust, 94 Python and 25 JavaScript lines in
adapter/oracle. The [shared evidence](shared/evidence.json) covers the
common consumer. [Native result evidence](adapter/native-evidence.json)
covers the adoption. [Wasm evidence](wasm-evidence.json) also checks the
original generated K tests and schema on wasm32.

Update 7 adds 1,265 production K lines to adapter. Its [current line
counts](adapter/README.md#scaffolding) include the older scalar and result
oracles above. Do not add those older counts a second time. All counts
exclude generated bindings and vectors.

The ordinary root command refreshes [the aggregate](combined-evidence.json),
[explicit fault results](targeted-evidence.json) and [archive results](linked-evidence.json).
Each implementation directory owns its vectors and source claims.
Walk reuses present. Corpus drives commands and reports the actual
shader-bake result separately. The source tree must be available to
reconstruct the Rust oracles. Only isolated test builds receive the
early-return switch. The linked replay compares every live call with the
Rust reference and every deterministic replay row with the saved data.
