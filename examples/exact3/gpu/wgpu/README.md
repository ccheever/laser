# exact-gpu-wgpu

**Partial port. Keep shipping Rust.** [Coverage](coverage.csv) gives the
scope of each claim. The stock Metal hardware timestamp test fails on this
host, including through the mixed adapter. Rung 3 is open.

## Interface

The driver borrows frames and descriptors. K uses
u32 indices and u64 byte counts, submission and readback IDs. GPU objects, surfaces,
error futures, worker threads, callbacks and native handles stay in the platform shim.
A failed request cannot publish its candidate. A trap discards the unpublished work.

| Rust public item | K counterpart or platform operation | State and publication |
|---|---|---|
| WgpuDevice, new, new_native_comparison | wg_features, wg_comparison, request adapter/device | One session owns generations and resources. The host holds opaque handles. |
| WgpuShaderSource { wgsl, reflection }, register_shaders | wg_change, reflection key and host WGSL string | Comparison session retains sources over recovery. |
| Device::compiles_source, capabilities, generation | host constant true, wg_open session fields | Immutable during a generation. |
| Device::submit, submit_with_shader_origin | wg_start, wg_limit, wg_dimensions, wg_drive | One staged frame, ordered waiters. Commit changes after successful creation scopes, roll back all new keys on refusal. Host resolves source labels. |
| Device::poll, pending | wg_receive, wg_pending | Drain current generation callbacks once. Host counts outstanding maps and unread callbacks. |
| adapter_identity, adapter, presented | wg_backend, host adapter info, wg_picture | Session publishes last target on presentation. |
| simulate_loss, recover, recover_device, fail_recovery_once | wg_loss, wg_generation, device replacement | Cancel staged and queued work on loss. Advance only on successful replacement. |
| staging_allocations, upload_encoders, upload_submissions, belt_retained, uploaded_bytes | wg_upload, wg_belt, wg_trim, host capacity counters | Belt owns staging, map credits and reuse. Debug counts at platform effects. |
| pass_submits, parallel_pipeline_batches | wg_batch, wg_workers | Submission owns batching. Debug counters observe queue and worker operations. |
| seed_excess_upload, seed_unpacked_upload, seed_keep_upload_belt | upload repetition, flush and retention controls | Debug belt inputs. |
| seed_layers, seed_depth_bias, seed_queue_order, seed_unbatched_passes, seed_drop_timestamps, seed_serial_pipelines | view, bias, queue, batching, timing and worker fault inputs | Debug session controls. |
| attach, resize, detach | wg_surface_edit, wg_target, wg_canvas_size | Session publishes target and size after configuration. Detach clears window preferences. |
| browser_device, seed_browser_loss_guard | WebGPU handle, atomic loss guard | Host callback owns the signal. |
| Windows, Windows::new, Windows::surface, WindowSurface, find_adapter | instance, surface and adapter requests | Host owns platform objects and thread affinity. |
| Presented::{Shown, Again, Lost, Device}, WindowColor::{Sdr, Hdr} | wg_acquire, wg_color | Window remembers last outcome and preferred color. |
| for_window, for_window_color, renew, renew_with_color, take_window | wg_color, wg_mode, configure and transfer requests | Transfer a surface only after configuration succeeds. |
| window_is_hdr, window_setup, window_presented, window_paces | wg_hdr, wg_setup, host outcome and FIFO predicate | Read the active setup and last submission. |
| set_window_frame_latency, read_window | wg_latency, wg_arm | Drop held texture before configure. Publish setup and read ID only after success. |
| acquire_window, release_window, seed_transposed_blit | wg_acquire, wg_give_back, blit shader | Window owns at most one acquired texture. Host performs drop and configure. |

## Boundary and storage

* K chooses every conversion, supported capability, missing feature and
  descriptor variant. The sixteen formats and other enum tables in the
  shim give named wgpu values to K's output ordinals. Each binding type
  is a fixed descriptor template. K selects that template, stage flags
  and binding number at run time. The conversion source is replaced in
  full. It owns no persistent state.
* The session image has ten u64 words. Initialize it with wg_open. The
  host lends space for waiting IDs, typed frames, opaque objects and
  big-endian keys. A full directory or queue requests a larger loan.
  The key stride is four bytes for object and surface IDs or 32 for
  shader keys. The driver moves an object only at the returned slot.
  K owns key order, identity and cancellation order. The Rust GPU device
  dependency still validates live frames and commits its resource table.
* The eight-word execution plan consumes validated command tags, emits
  exclusive ranges and orders submit barriers. The upload image uses
  seven u64 words and five words per copy. The physical driver grows
  vectors, submits commands, maps buffers, owns callbacks and releases
  objects. Native pipelines, texture descriptors, render and compute
  pass operations, actual swapchains, window handoff and the blit still
  use wgpu. Original platform code remains live in the scratch overlay.
* K checks borrowed text and byte coordinates, chooses shader diagnostics
  and writes UTF-8. The caller sizes a fresh loan from the first call.
  Publish only the completed prefix. Inputs and writable outputs must
  be disjoint, fit u32 lengths and use the typed tags of this pin. Keep
  private state across calls. Do not retry a trap after a platform
  operation without reconciling any already visible effects.

## Reproduction

Use the [port environment](../../PORTING.md), an offline Cargo cache,
Python 3, Node, kmutate and a working native GPU. Supply LASER,
LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR, K_PIN, EXACT3_PIN
and the pinned Rust toolchain. Set RUST_TREE to the Exact3 checkout.
Run these commands sequentially.

```sh
./check.sh build
./check.sh replay
./check.sh
./check.sh bench
```

The first two need no Rust source. The default check reruns the mutation
sweep, builds native and freestanding Wasm with Lean, compares Rust's
answers with committed data, replays on all three arms and in Node,
runs the two Cargo suites and checks the matched-quad example. It
finishes with a capability bypass that must fail its original assertion.
The [evidence](evidence.json) retains both successful and unsuccessful
suite results. The expected exit here is nonzero because of the Metal
failure. Command numbers are one-based. Logs are under
`$CARGO_TARGET_DIR/wgpu-check/runN.log`. The observed run logs command
ranges in a separate scratch copy. The stock and adapter suites use the
original test sources. [Executor calls](oracle/adapter.tsv) and
[dependent calls](oracle/bake.tsv) list completed K functions per named
thread. A dash means the observer saw none.

Use `./check.sh mutations` for the sampler alone, optionally followed
by implementation filenames. The check also rejects one independent
fault per implementation module. The mutation archive omits elapsed
time. [Survivors](mutation-survivors.tsv) records equivalent changes.
`./check.sh record` refreshes scalar, message, product and direct device
vectors. The default check replays the union of live and saved command
ranges to allow for different capabilities.

The port has 893 lines in its top-level K files, including the Unicode
transition data. The separate scaffolding comprises 1,073 lines in
oracle/adapter, 2,228 lines in the top level of oracle and 11 shell
lines in check.sh. These counts exclude vectors, generated bindings,
vendored K, measurement data and unchanged platform code.
