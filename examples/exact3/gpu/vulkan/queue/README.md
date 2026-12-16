# Vulkan queue

Run `./check.sh` in the sourced port environment. Set `RUST_TREE` to
the pinned Exact3 root when running outside the lane. The runner builds
in the target cache, compares captured Rust answers to the committed
vectors, runs the three K test builds and records [evidence](evidence.json).
It checks seeded fault evidence against input hashes. Run
`./check.sh bench` separately to reproduce the [baseline](baseline.json).

The [ten joined files](join.txt) cover session state, submit scheduling,
ordered completion and loss, recovery, offscreen targets and registration.
The bundle and projection files use the separate manifest graph with
a verified copy of the current base text provider. The joined
[drain](owner/drain.lsrk) joins retirement and delivery. The
[journal](bundle/journal.lsrk) owns loss replies and their reasons.
[Targets](bundle/targets.lsrk) maintains ordered extents, publishes
attachment events and gates the validation log on teardown. The
[catalog](bundle/catalog.lsrk) interns full artifact bytes and keys.
The [commit trial](device/commit.lsrk) exercises shared device handles,
staged objects and flight ownership with the command and present providers.
See [the contracts](NOTES.md) for required inputs and loan lifetimes.

The Rust oracle stages selected method bodies and test doubles for native
effects. No physical test file has been replayed. Live device construction,
driver calls, descriptor and object lifetimes, full frame validation,
command execution, presentation and typed reply delivery still require
the providers in [NEEDS](../NEEDS.md) and a supported platform.

The [flight loan](owner/turn.lsrk) path validates and retires the
accepted front and carries the readback range to its submission. The
[frame helpers](owner/frame.lsrk) exercise the published context,
validation, staging, query, callback and publication APIs with private
scratch tables. These have typed K tests without a driver adapter.

[Replacement tables](owner/renew.lsrk) hold a separate generation
while surfaces rebuild in ascending view order. The old chains and
offscreen map survive any refusal. Only closure evidence permits release.

The [host registry](bundle/registry.lsrk) consumes verified records
and native module results. Its receipt covers complete keys, words and
module identities. The candidate suffix stays private on failure.

Local scaffolding comprises 1,719 Rust template lines, 51 Rust benchmark
lines, 662 Python lines, 974 K test lines, 74 lines of boundary examples
and a 27-line shell runner. This excludes generated
bindings, staged Rust sources, the lead's runner and data. There are zero
shipping Rust adapter lines. No scaffolding contributes to coverage.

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
| Device::submit | gv_queue_submit, gv_queue_failed_submit, gv_queue_publish_job | Queue owns serial decisions and pending flights in the trial. Commands lends recording. Present keeps acquisitions and reports faults. Objects and device stage changes until acceptance. |
| Device::poll | gv_queue_advance, gv_queue_drain, gv_queue_poll, gv_queue_reap, gv_queue_faults | Queue advances the ordered completed prefix, retires resources and drains replies once. Clock owns receipts. |
| recover_device, Drop | gv_queue_recover, gv_queue_renew, gv_queue_end_generation, gv_queue_close | Queue holds the old owners until release evidence and retains recovery descriptions until replacement succeeds. |
| Counters, validation_entries, validation_entries_kept, validation_entries_read, counters, reset_counters | gv_queue_counters | Queue owns debug totals. The other 25 public fields follow counters! order from command_buffers through retired. |
| save_pipeline_cache, pipeline_cache, unread_warm_launch | gv_queue_cache, GvCacheReport, workers cache provider | Queue keeps the report. Workers owns envelope admission, sealing and feedback. |
| profile, adapter_identity, device_type | gv_queue_info, GvProfile | Context owns properties. Queue projects the Vulkan backend, vendor and device. |
| take_validation_messages, close_with_validation_messages | gv_queue_close, gv_queue_take_log and native callback provider | Context owns messages through final destruction. Abandonment prevents certification. |
| VulkanAdapter::name, GraphicsQueue::name | gv_queue_name | Loan of native property bytes. Caller keeps the published UTF-8. |
| offscreen_target | gv_queue_targets, gv_queue_offscreen, gv_queue_attach | Queue owns per-view extents and attaches only admitted views. |
| check_manifest, register_manifest | gv_queue_manifest, gv_queue_catalog, gv_queue_project, gv_queue_register, gv_queue_registry | Separate manifest graph validates framing, seals and provenance. Queue stages module leases and publishes the batch together. |
| is_lost, lose_device, awaits_present_fault | gv_queue_info, gv_queue_lose, gv_queue_journal, gv_queue_awaits | Queue owns loss reason, pending faults and reply order. |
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
