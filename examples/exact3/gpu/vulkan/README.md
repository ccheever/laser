# exact-gpu-vulkan in Laser K

This is an experimental, staged port. [PLAN.md](PLAN.md) defines ownership
and [GROUPS.tsv](GROUPS.tsv) assigns the crate. [Coverage](coverage.csv)
counts the lead group only. Each other group records its own rows when it
lands. Shipping Rust still owns the integrated backend. The following table
is the interface contract across all feature sets. An entry is planned
until linked evidence covers its Rust file. Rust re-exports appear once.
Fields of exchange records follow [shared.lsrk](shared.lsrk). Scalar copies
have value semantics, and debug-only counters stay conditional.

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
| VulkanProvider::instance_extensions, requires_fences, api_version, create_instance, physical_device, create_device | gv_provider_step with six operation tags in trait order | Runtime lends inputs and transfers successful creations to adapter. |
| VulkanDevice::with_provider, submit_to_image, drain_images | gv_adapter_with_provider, gv_commands_submit_image, gv_commands_drain_images | Runtime owns the lent image. Flight retains dependent views until drain, including uncertain submissions. |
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

Set RUST_TREE to the pinned Exact3 copy and supply LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR, CARGO_TARGET_DIR, EXACT3_PIN and K_PIN from the build
environment. Run `./check.sh` here for evidence and `./check.sh bench` for
paired measurements. The baseline workload is a fixed sequence of mixed
texture usage conversions. Compare checksums before interpreting timings.
Report individual elapsed nanoseconds, alternating order and peak process RSS.
No shipping performance conclusion follows from this microbenchmark.

## Dependencies

The vendor directory contains unchanged production K snapshots with their
dependency subtrees. See its revisions file. The Rust harness and adapter
are scaffolding and receive no K credit. The first slice has 213 lines of oracle and benchmark code,
with no integrated adapter yet. The host retains Vulkan, allocation API, window, file and
thread calls. Per-file coverage records which decisions have moved.
