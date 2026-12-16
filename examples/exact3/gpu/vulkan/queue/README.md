# Vulkan queue

K decides the confirmed completion prefix, inspection stop, retirement count and legacy view releases, fault publication prefix and offscreen target admission. Rust supplies typed driver statuses, table state and serials. The oracle compares the original reap, publish_faults and offscreen_target implementations on these snapshots.

Run `./check.sh` with the port environment sourced and RUST_TREE set to the
pinned checkout. See coverage.csv for the file boundaries and evidence.json
for the commands and observed counts. The Rust oracle here has 100 handwritten
lines, excluding the pinned sources, generated bindings and common harness.
The local Python staging code has 10 lines.

The live GraphicsQueue needs a native Context and integrated command, allocation and presentation owners. Qualification, cancellation and re-creation require a real supported driver. The host manifest path also needs the full manifest decoder and shader registration, which these typed snapshots do not exercise.

    cargo test --manifest-path gpu/Cargo.toml --offline --locked -p exact-gpu-vulkan --lib -- --list

## Interface and ownership plan

These names specify the queue group's boundary. The [ledger](coverage.csv)
distinguishes implemented behavior from pending integration. Native identities
stay borrowed through the owning generation. The queue reserves space before
publishing a flight. A refused frame leaves the live table intact. A queue
loss retains its uncertain encoder, passes, transfers, staged objects and
images until closure. Unpublished output after a trap has unknown charge.

| Rust public surface | K entry or provider | State owner |
|---|---|---|
| GraphicsQueue<M>, VulkanDevice, PacedVulkanDevice, new, with_validation, with_surfaces | GvQueue, gv_queue_open | Queue generation owns session, capabilities, mode, pools and context lease. Adapter supplies native open. |
| Device::capabilities, generation, compiles_source | gv_queue_info | Generation holds requested capabilities and identity. Source compilation is always false. |
| Device::submit | gv_queue_submit | Queue owns serials and pending flights. Commands lends recording. Present keeps acquisitions and reports faults. Objects and device stage changes until acceptance. |
| Device::poll | gv_queue_poll, gv_queue_reap, gv_queue_faults | Queue advances the ordered completed prefix, retires resources and drains replies once. Clock owns receipts. |
| recover_device, Drop | gv_queue_recover, gv_queue_close | Queue holds the old owners until release evidence and retains recovery descriptions until replacement succeeds. |
| Counters, validation_entries, validation_entries_kept, validation_entries_read, counters, reset_counters | gv_queue_counters | Queue owns debug totals. The other 25 public fields follow counters! order from command_buffers through retired. |
| save_pipeline_cache, pipeline_cache, unread_warm_launch | gv_queue_cache, GvCacheReport, workers cache provider | Queue keeps the report. Workers owns envelope admission, sealing and feedback. |
| profile, adapter_identity, device_type | gv_queue_info, GvProfile | Context owns properties. Queue projects the Vulkan backend, vendor and device. |
| take_validation_messages, close_with_validation_messages | gv_queue_close and adapter log drain | Context owns messages through final destruction. Abandonment prevents certification. |
| VulkanAdapter::name, GraphicsQueue::name | gv_queue_name | Loan of native property bytes. Caller keeps the published UTF-8. |
| offscreen_target | gv_queue_offscreen, gv_queue_attach | Queue owns per-view extents and attaches only admitted views. |
| check_manifest, register_manifest | gv_queue_manifest, gv_queue_register | Separate manifest graph validates framing, seals and provenance. Queue stages module leases and publishes the batch together. |
| is_lost, lose_device, awaits_present_fault | gv_queue_info, gv_queue_lose, gv_queue_awaits | Queue owns loss reason, pending faults and reply order. |
| PIPELINE_CACHE_LIMIT, PipelineCacheReport, read_saved_pipeline_cache | workers cache API | Re-export from cache. |
| VulkanBinding, VulkanProvider, VulkanAdapter, monotonic_ns, DriverId, PhysicalDeviceType | GvBinding, provider, adapter, clock and native raw tags | Adapter and host own platform bindings. |
| AndroidUpdateSource, AndroidWindow, DisplayUpdate, UpdateRequest, UpdateSink, UpdateSource, VulkanFrameExecutor | clock and windows APIs | Clock owns callbacks and worker. Windows holds the window lease. |
| SurfacePlatform, Path, Profile | platform tag, path tag, GvProfile | Present and core own definitions. |
| host_window | Rust surface-tests module | Test-only window fixture. |

## Measurement plan

Use alternating optimized Rust and K pairs on a mixed confirmed, held and
failed completion prefix with retirement, including the normal K call
boundary. Check every result before timing. Keep raw nanoseconds, a Rust
repeat as a noise control, median paired ratios and a bootstrap interval.
Record storage and peak RSS separately. A replacement needs a clear win
or equivalent generated work on each primary workload including live
submission, polling and recovery. Keep Rust while any comparison is open.
