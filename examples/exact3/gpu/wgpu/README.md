# exact-gpu-wgpu

**Partial port. Keep shipping Rust.** [Coverage](coverage.csv) gives the
scope of each claim. The stock Metal hardware timestamp test fails on this
host, including through the mixed adapter. Rung 3 is open. See the
[audit response](AUDIT-RESPONSE.md) for the scope of the checks.

## Interface

The driver borrows frames and descriptors. K uses
u32 indices and u64 byte counts, submission and readback IDs. GPU objects, surfaces,
error futures, worker threads, callbacks and native handles stay in the platform shim.
A failed request cannot publish its candidate. A trap discards the unpublished work.

| Rust public item | K counterpart or platform operation | State and publication |
|---|---|---|
| WgpuDevice, new, new_native_comparison | wg_features, wg_comparison, wg_interstage, request adapter/device | One session owns generations and resources. The host holds opaque handles. |
| WgpuShaderSource { wgsl, reflection }, register_shaders | wg_change, reflection key and host WGSL string | Comparison session retains sources over recovery. |
| Device::compiles_source, capabilities, generation | host constant true, wg_open session fields | Immutable during a generation. |
| Device::submit, submit_with_shader_origin | wg_start, gd_begin, gd_step, wg_limit, wg_dimensions, wg_scope, wg_drive | One staged frame, ordered waiters. Commit changes after successful creation scopes, roll back all new keys on refusal. Host resolves source labels. |
| Device::poll, pending | wg_callback, wg_receive, wg_pending | Drain current generation callbacks once. Host counts outstanding maps and unread callbacks. |
| adapter_identity, adapter, presented | wg_backend, host adapter info, wg_picture | Session publishes last target on presentation. |
| simulate_loss, recover, recover_device, fail_recovery_once | wg_loss, wg_cancel, wg_generation, wg_recover | Cancel staged and queued work on loss. Advance only on successful replacement. |
| staging_allocations, upload_encoders, upload_submissions, belt_retained, uploaded_bytes | wg_feed, wg_flush, wg_belt, wg_meter, wg_trim, host capacity counters | Belt owns staging, map credits and reuse. Debug counts at platform effects. |
| pass_submits, parallel_pipeline_batches | wg_batch, wg_pipelines, wg_workers, wg_worker_end | Submission owns batching. Debug counters observe queue and worker operations. |
| seed_excess_upload, seed_unpacked_upload, seed_keep_upload_belt | wg_seed_belt, wg_feed, wg_flush, wg_retain | Debug belt inputs. |
| seed_layers, seed_depth_bias, seed_queue_order, seed_unbatched_passes, seed_drop_timestamps, seed_serial_pipelines | wg_array, wg_write_layer, wg_bias, wg_next, wg_drive, wg_queries, wg_workers | Debug session controls. |
| attach, resize, detach | wg_surface_edit, wg_target, wg_receipt, wg_config_canvas, wg_canvas_descriptor | Session publishes target and size after configuration. Detach clears window preferences. |
| browser_device, seed_browser_loss_guard | WebGPU handle, wg_pre_poll and atomic loss guard | Host callback owns the signal. |
| Windows, Windows::new, Windows::surface, WindowSurface, find_adapter | instance, surface and adapter requests | Host owns platform objects and thread affinity. |
| Presented::{Shown, Again, Lost, Device}, WindowColor::{Sdr, Hdr} | wg_acquire, wg_color | Window remembers last outcome and preferred color. |
| for_window, for_window_color, renew, renew_with_color, take_window | wg_color, wg_mode, wg_handoff, configure and transfer requests | Transfer a surface only after configuration succeeds. |
| window_is_hdr, window_setup, window_presented, window_paces | wg_hdr, wg_setup, host outcome and FIFO predicate | Read the active setup and last submission. |
| set_window_frame_latency, read_window | wg_latency, wg_arm, wg_candidate | Drop held texture before configure. Publish setup and read ID only after success. |
| acquire_window, release_window, seed_transposed_blit | wg_window_image, wg_acquire, wg_give_back, blit shader | Window owns at most one acquired texture. Host performs drop and configure. |

The matched example calls wg_example for each effect. K orders device
creation, both argument reads, the file read and the call to the shared
quad checker. K supplies the filename, the missing and excess argument
messages and the request to propagate device or file errors. The driver
holds OS paths, the open device and the read buffer. The check compares
the stock executable, the unchanged example linked against the mixed
crate and the new driver. wg_platform_reason writes setup, polling,
resource-limit, latency, callback and readback mapping errors. For
long messages the host lends whole UTF-8 characters in pieces of up
to 1 MiB. wg_platform_part emits each piece with the appropriate
prefix or suffix. Only individual loans need a u32 length.

K chooses the reply and loss signal at callback time, using the
generation captured when the host installed the callback. Rust owns
registration, channel delivery and the atomic store. The portable
probe runs both callback bodies with a deferred event source.

## Boundary and storage

* K chooses every conversion, supported capability, missing feature and
  descriptor variant. The sixteen formats and other enum tables in the
  shim give named wgpu values to K's output ordinals. Each binding type
  is a fixed descriptor template. K selects that template, stage flags
  and binding number at run time. The conversion source is replaced in
  full. It owns no persistent state.
* The session image has eleven u64 words. Initialize it with wg_open. The
  host lends space for WgQueued rows, typed frames, opaque objects and
  big-endian keys. A full directory or queue requests a larger loan.
  The key stride is four bytes for object and surface IDs or 32 for
  shader keys. The driver moves an object only at the returned slot.
  K owns key order, identity and cancellation order. It swaps rows to
  compact and reverse the queue, retaining the physical frame slot in
  each row. The last session word selects the slot to fill or release.
  The joint build runs the vendored K device codec and validator on live frames. Its adapter
  imports the typed Rust table and projects changes for Rust to commit.
  The Rust platform layer retains the frame objects and their lifetimes.
* The eight-word execution plan consumes validated command tags, emits
  exclusive ranges and orders submit barriers. WgPipeline rows index
  the original descriptors. K partitions this list for scoped workers.
  The upload image uses seven u64 counters, three debug words and five words per copy. A four-word
  write cursor can repeat a whole write, while a seven-word flush cursor
  sequences reclaim, mapped writes, encoding, submit and remap. The driver grows
  vectors, submits commands, maps buffers, owns callbacks and releases
  objects. Native pipelines, texture descriptors, render and compute
  pass operations, actual swapchains, window handles and the blit still
  use wgpu. Original platform code remains live in the scratch overlay.
* K checks borrowed text and byte coordinates, chooses shader diagnostics
  and writes UTF-8. The caller sizes a fresh loan from the first call.
  Publish only the completed prefix. Inputs and writable outputs must
  be disjoint, fit u32 lengths and use the typed tags of this pin. Keep
  private state across calls. Do not retry a trap after a platform
  operation without reconciling any already visible effects.
* Query allocation and resolve sizes come from wg_query_layout. The host
  supplies the mapped bytes. wg_record_pass writes the pass IDs and slots
  into a WgPass array. Its measured prefix precedes the overflow replies.
  K decodes little-endian counter pairs and checks ordering, period and overflow. There are no NaN-valued results
  to compare. Invalid periods yield the absent duration in both programs.
  Depth bias crosses as unmodified bits unless the zero-bias seed is set.
* Native receipt updates and browser canvas requests are separate.
  The reference canvas configuration and size guard run as pure code on
  the native host. K constructs each WgCanvas descriptor and stages
  negotiated WgWindowRow values before a window handoff in wg_transfer.
  The WebGPU and live window paths remain unqualified.

## Reproduction

Use the [port environment](../../PORTING.md), Python 3, Node, kmutate,
and an offline Cargo cache. Supply LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR, K_PIN, EXACT3_PIN and the pinned Rust toolchain. Set
RUST_TREE to the Exact3 checkout for Rust comparisons. Keep the cache and
target outside the source tree. Run the commands sequentially.

| Command | Work performed |
|---|---|
| `./check.sh build` | Build the K library with Lean on native and Wasm. No Rust checkout needed. |
| `./check.sh replay` | Run committed vectors and private checks on three K arms. No Rust checkout needed. |
| `./check.sh repro` | Run the six boundary probes without the Rust checkout. |
| `./check.sh portable` | Regenerate GPU-free Rust vectors, run all saved K cases and release comparisons, compile both libraries and exercise portable adapter decisions. |
| `./check.sh mutations` | Sweep changed inputs only. Optional file names restrict this run. |
| `./check.sh check` | Run the portable checks, then probe for a GPU and run integration where available. Read the committed mutation archive. |
| `./check.sh` | Same as check. Verify the mutation archive and compare Rust and K. |
| `./check.sh bench` | Remeasure the release conversion workload and write the paired samples and memory data. |
| `./check.sh record` | Refresh committed vectors from Rust. Requires a device. |

The default and portable checks verify every nested and direct base
copy against the latest published snapshot. They compare the mutation
archive with [its SHA-256 manifest](oracle/mutation-pins.json). This
covers the compiler pin, all K sources, generated replay inputs, vectors,
scripts, vendored sources and per-file results. A stale manifest fails.

For a changed implementation, run `./check.sh mutations FILE.lsrk`.
The two-job sweep checks both unmodified commands first. Each of up to
40 faults runs its module's replay before the full K fallback. Reports
go to `$CARGO_TARGET_DIR/wgpu-mutations`. Inspect the logs and verify
each survivor against [the explanations](mutation-survivors.tsv).
After all changed modules pass, the maintainer can update the archive
with `python3 -B oracle/mutations.py publish "$CARGO_TARGET_DIR/wgpu-mutations" FILE.lsrk ...`.
The command checks the hashes and requires reports for all changed
modules. Use `python3 -B oracle/mutations.py verify` for a standalone
check. The default run never refreshes its own baseline.

Each Laser test report must list exactly the requested entry, complete
on all arms. A rejected or invalidated entry also fails a negative control.
Only record and bench intentionally refresh source data.

The portable Rust harvest includes five traces through the original
example main with a controlled device and checker. A separate comparison
runs three real drivers on five argument lists using an empty backend
set. This reaches the device-open failure even on a GPU host. The
portable stage checks the committed prefix and
replays the remaining device vectors and dispatch ranges as saved inputs.
Live runs regenerate the rest of the vector file and replay any new ranges.
If Rust reports no adapter, evidence identifies unrun stages and records a
null suite verdict. A live run records the raw suite verdict separately
from failure parity. The gate checks test totals, process status and
identical failure names across stock, observed and mixed runs, also
comparing the two supplemental suites. The dependent must pass. A
matching stock failure still leaves rung 3 open. The supplemental split
and empty probes retain the original timestamp assertions.

The paired decision tests first require identical Rust and adapter results.
Changing a successful K output must then change the selected observation.
Separate early-return checks require both a binding marker and a failed
case. Additional controls cover a blend worker, the upload pool and a
capability decision. See [the audit response](AUDIT-RESPONSE.md).

The live run writes evidence.json, adapter.tsv and bake.tsv under
`$CARGO_TARGET_DIR/wgpu-check`. Logs there use one-based runN.log names.
The committed [evidence](evidence.json), [executor calls](oracle/adapter.tsv)
and [dependent calls](oracle/bake.tsv) are snapshots of the recorded run.
A dash means no completed K binding was seen on that named thread. The
wg_ prefix identifies the executor and gd_ the device port. Matching
host lines from oracle/retained.py include comments and declarations in
the regions listed in evidence.json.

The port has 1,364 lines in its top-level K files, including the Unicode
transition data. Scaffolding comprises 1,440 lines in oracle/adapter,
4,255 lines directly in oracle and 12 lines in check.sh. The sibling
adapter adds 634 unchanged lines, including its 14-line K import helper.
The six boundary cases add 31 K lines. A separate six-line reproducer
under repro/device records a dependency loan that was too small. Three
compile-only examples under repro/host add 13 lines. They show the
diagnostics for retaining a slice or a callable in a record. Run
`laser check` on each separately. These examples intentionally fail.
Run ./oracle/stencil.sh only to reproduce the old stencil bounds failure.
These counts exclude vectors, generated bindings, measurement data,
other vendored sources and unchanged platform code.
