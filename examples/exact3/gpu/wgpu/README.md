# exact-gpu-wgpu

Experimental Laser K port. The table defines the target interface. [Coverage](coverage.csv)
describes which parts currently run. The driver borrows frames and descriptors. K uses
u32 indices and u64 byte counts, submission and readback IDs. GPU objects, surfaces,
error futures, worker threads, callbacks and native handles stay in the platform shim.
A failed request cannot publish its candidate. A trap discards the unpublished work.

| Rust public item | K counterpart or platform operation | State and publication |
|---|---|---|
| WgpuDevice, new, new_native_comparison | wg_features, wg_comparison, request adapter/device | One session owns generations and resources. The host holds opaque handles. |
| WgpuShaderSource { wgsl, reflection }, register_shaders | wg_register, source keyed by reflection | Comparison session retains sources over recovery. |
| Device::compiles_source, capabilities, generation | wg_source, GPU device table fields | Immutable during a generation. |
| Device::submit, submit_with_shader_origin | wg_start, wg_limits, wg_batch | One staged frame, ordered waiters. Commit changes after successful creation scopes, roll back all new keys on refusal. Host resolves source labels. |
| Device::poll, pending | wg_receive, wg_pending | Drain current generation callbacks once. Host counts outstanding maps and unread callbacks. |
| adapter_identity, adapter, presented | wg_backend, adapter info, presentation receipt | Session publishes last target on presentation. |
| simulate_loss, recover, recover_device, fail_recovery_once | wg_loss, wg_generation, device replacement | Cancel staged and queued work on loss. Advance only on successful replacement. |
| staging_allocations, upload_encoders, upload_submissions, belt_retained, uploaded_bytes | wg_upload, wg_retain | Belt owns staging, map credits and reuse. Debug counts at platform effects. |
| pass_submits, parallel_pipeline_batches | wg_batch, wg_workers | Submission owns batching. Debug counters observe queue and worker operations. |
| seed_excess_upload, seed_unpacked_upload, seed_keep_upload_belt | upload repetition, flush and retention controls | Debug belt inputs. |
| seed_layers, seed_depth_bias, seed_queue_order, seed_unbatched_passes, seed_drop_timestamps, seed_serial_pipelines | view, bias, queue, batching, timing and worker fault inputs | Debug session controls. |
| attach, resize, detach | wg_surface_edit, wg_canvas_size | Session publishes target and size after configuration. Detach clears window preferences. |
| browser_device, seed_browser_loss_guard | WebGPU handle, atomic loss guard | Host callback owns the signal. |
| Windows, Windows::new, Windows::surface, WindowSurface, find_adapter | instance, surface and adapter requests | Host owns platform objects and thread affinity. |
| Presented::{Shown, Again, Lost, Device}, WindowColor::{Sdr, Hdr} | wg_acquire, wg_color | Window remembers last outcome and preferred color. |
| for_window, for_window_color, renew, renew_with_color, take_window | wg_color, wg_mode, configure and transfer requests | Transfer a surface only after configuration succeeds. |
| window_is_hdr, window_setup, window_presented, window_paces | wg_hdr, setup report, outcome, FIFO predicate | Read the active setup and last submission. |
| set_window_frame_latency, read_window | wg_latency, wg_arm | Drop held texture before configure. Publish setup and read ID only after success. |
| acquire_window, release_window, seed_transposed_blit | wg_acquire, wg_give_back, blit shader | Window owns at most one acquired texture. Host performs drop and configure. |

The internal conversion layer translates device tags into GPU descriptors.
The upload, timing and readback paths operate on borrowed storage. Rust test
files remain the oracle. Run `./check.sh` with the environment in
[PORTING.md](../../PORTING.md) and `RUST_TREE` set to the Exact3 tree.
