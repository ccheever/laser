# exact-gpu-metal in Laser K

Experimental port for Apple devices. [PLAN.md](PLAN.md) specifies the
ownership transfers and [GROUPS.tsv](GROUPS.tsv) lists the single writer
for each Rust file. The contract below includes debug, macOS and snapshot
APIs. A name is planned until its file has evidence in the owning group's
coverage table. The [reports table](coverage.csv) is at the crate root. Each other group
has a separate table. The native adapter loads a single K library, while
Rust still owns much of the device graph and the Apple object lifetimes.
[SEAMS.tsv](SEAMS.tsv) ranks dependencies by waiting lines. See
[EXPORTS.md](EXPORTS.md) for shared operations, [NEEDS.md](NEEDS.md)
for external owners and [LEAD-NOTES.md](LEAD-NOTES.md) for group handoffs.
[BLOCKERS.md](BLOCKERS.md) lists the unfinished owners and how to reproduce each dependency.

| Group and coverage | Implemented work | Remaining owner |
|---|---|---|
| [reports](coverage.csv) | Feedback, calibration, timestamp SDK request order, counters, memory accounting | Host clocks, SDK callbacks and device table iterators |
| [archive](archive/coverage.csv) | Key, envelope, cache admission, serializer outcomes, reuse and locked publication | Rust descriptor collection, staging and SDK serialization |
| [validation](validation/coverage.csv) | First and exact shader variant selection, texture, clip, compute, draw, binding and entry checks | Rust catalogue, borrowed validation view, reflection and invalidation |
| [native](native/coverage.csv) | [SDK targets, timestamps, encoder, diagnostics, buffer and texture copies, layer claims, one-shot presentation and pipeline delivery, main-thread routing and session decisions](native/README.md) | Apple objects, blocks, selectors and SDK build |
| [pacing](pacing/coverage.csv) | Link choice, pending display cells, generations, rate and idle policy, claim release, join order and presentation history | Rust locks, run loop, native delegate, job channel and device lookup |
| [surfaces](surfaces/coverage.csv) | Surface directory, session priority, claims, visibility, retry and presentation checks | Host window, layer and drawable lifetime |
| [resources](resources/coverage.csv) | Live and staged directories, pipeline issue and drain, indirect pool and reservations | Rust payloads, descriptors, staging, buffers and clamp encoder |
| [passes](passes/coverage.csv) | Render and compute caches, dirty masks, stage lengths, upload decisions and thread admission | Rust binding lookup, field packing and encoder dispatch |
| [transfers](transfers/coverage.csv) | Staging cursor, quota and padded texture runs | Rust chunk maps, discard tracking, readbacks and blits |
| [queue](queue/coverage.csv) | Preflight scan, serial admission and poll deadline | Rust frame and resource views, reap, submission and recovery |
| [executor](executor/coverage.csv) | Cadence, wake selection, deadline, expiry, park requests and held update | Rust thread, binding guard, registration and recovery |

## Public interface

Each method in a comma-separated list maps in order to the same suffix
on the indicated K prefix, unless a specific operation is given. Re-exports
appear once. Public fields use [shared.lsrk](shared.lsrk) names, with
floating values represented by their bits and optional or owned values
by indices into the publishing owner's tables. Derived debug, equality,
clone and default operations project those values. A host clone retains
its underlying native token until release.

| Rust public API | K counterpart | Owner and publication |
|---|---|---|
| target | gm_target | Build target projected to a manifest MetalTarget tag. |
| MetalDevice, supported_capabilities, new, for_host | GmDevice, gm_device_supported_capabilities, gm_device_new, gm_device_for_host | Device thread claims a session, grants capabilities and retains the selected device and queue. |
| Device for MetalDevice, capabilities, generation, compiles_source, submit, poll | GmDevice.capabilities and generation, false, gm_device_submit, gm_device_poll | Device commits one checked frame or publishes refusal. Poll drains replies in order. |
| MetalDevice::register_shaders | gm_device_register_shaders | Device publishes a whole validated batch, drops replaced variants and invalidates archive entries. |
| install_binary_archive, save_binary_archive | gm_archive_install, gm_archive_save | Archive owns staged payload, lock, origin identity and descriptor cache. |
| presentation_evictions, has_pending_work, commands_in_flight | gm_feedback_evicted, gm_device_has_pending_work, gm_device_commands_in_flight | Read receipt history and live queue lengths without consuming work. |
| attach_surface, detach_surface | gm_device_attach_surface, gm_device_detach_surface | Device owns table membership and deferred layer releases. |
| adapter_identity, current_allocated_size, texture_storage_mode_is_memoryless, host_time_ns | gm_device_ prefix | Device reads registry identity, byte count, generation-checked texture mode and monotonic clock. |
| lose_device, recover_device, is_lost | gm_device_ prefix | Device drains old receipts and resources before opening the next generation. |
| MetalMemory, MetalDevice::memory | GmMemory, gm_account_open, gm_account_reply, gm_memory | Device returns a copy of device, textures, buffers, belt_idle, in_flight, retired, snapshots and zeros. |
| MetalCounters (all 18 macro fields), MetalFrameRecord (calls, encoders_before_first_drawable), counters, frame_record, reset_counters | GmCounters, GmFrameRecord, gm_device_ prefix | Device owns totals and last submission delta. Reset clears both. |
| hold_completion_at, fail_nth_allocation, fail_next_command_buffer, fail_next_background_command_buffer, seed_bypass_indirect_clamp, failed_buffer_released | gm_device_ prefix | Development-only device state and weak staging probe. |
| HostLayer, new, set_pixel_size, release | GmLayer, gm_host_ prefix | Main thread configures the host retain. Failed release returns it intact. |
| MetalDevice::attach_host_layer, attach_metal_layer, metal_surface | gm_surface_ prefix | Surface owns attachment claim and returns a borrowed row. |
| MetalSurfaceConfig (width, height, format, allows_next_drawable_timeout), MetalSurface, fits_pending, first_picture_presented, Drop | GmSurfaceConfig, GmSurface, gm_surface_fits_pending, gm_surface_first_picture_presented, gm_surface_detach | Surface holds one pending drawable and the last committed snapshot through detach. |
| MetalDevice::set_surface_visible, resize_metal_layer, set_surface_snapshot_sink, supply_next_drawable | gm_surface_ prefix | Surface replaces configuration, sink and source. Release displaced drawable on handoff. |
| CapturedFrame (width, height, generation, bgra8), SnapshotSink (offscreen_probe, enabled, latest), enable, is_enabled, is_offscreen_probe, publish, read | GmCapturedFrame, GmSnapshotSink, gm_snapshot_ prefix | Session owns mailbox. Publish complete BGRA bytes and saturating generation together. Reader gets a copy. |
| WINDOW_FORMAT, UNSEEN_CAUSES | GM_WINDOW_FORMAT, GM_UNSEEN_CAUSES | Immutable BGRA8 format and diagnostic bytes. |
| WindowLayer, from_window, same, layers_in_view, shown_as, Drop | GmLayer, gm_window_ prefix, gm_window_release | Window owns view retain. Queries borrow the layer and publish copied rows. |
| ShownAs (ours, format, colour_space, opaque), Session (present, on_console, asleep), now, unseen | GmShownAs, GmSession, gm_session_now, gm_session_unseen | Session owns observations and text. |
| MetalDevice::attach_window, acquire_drawable, holds_drawable, release_drawable, read_window | gm_window_ prefix | Window transfers attachment to device. One acquired drawable and optional next read belong to surface. |
| apple_gpu, has_display_link, name | gm_window_ prefix | Borrowed device and platform probes, copied text. |
| DisplayUpdate (serial, arrived, target, target_presentation, drawable_id), Presented (submission, shown) | GmUpdate, GmPacingCell, GmPresented | Link moves an update to the direct or executor cell. Per-surface log holds handler results and error text. |
| Pacing (DisplayLink, NextDrawable, Stopping, Undetached) | GmPacing.kind 0 through 3 and reason | Link retains claim until successful detach. |
| MetalDevice::pace_metal_layer, pace_metal_layer_with_latency, metal_pacing, set_metal_frame_rate, set_metal_frame_latency | gm_link_ prefix | Link owns pacing worker and validated rate and latency. |
| next_display_update, display_link_updates, record_presentations, presentations, pacing_probe | gm_link_take, gm_pacing_handoff, gm_pacing_exchange, gm_pacing_capacity, gm_history_snapshot, gm_pacing_access | Link moves the pending update and returns copied observations. |
| PacingProbe, created_on_pacing_thread, alive | GmProbe, gm_probe_ prefix | Probe holds weak handles only. |
| MetalFrameExecutor, new, with_snapshot_sink, with_latency, with_host, with_capabilities, surface, set_surface | GmExecutor, gm_executor_ prefix | Frame thread owns update source, host lease, deadlines, options and surface selection. |
| attach_and_pace, bind_surface, unbind | gm_executor_ prefix | Executor binds one update slot. Retiring links stay owned until detach. |
| FrameExecutor::Binding, MetalFrameBinding, Debug, Drop | GmPacingCell, gm_pacing_exchange | Binding and surface share the held update. Drop takes the unused drawable through K. Rust holds the Arc and clears the atomic guard. |
| FrameExecutor::wait, updates, poll_by, expires, visible, rate, register | gm_executor_ prefix | Executor selects deadlines, retains forecast through wakes and consumes one update per binding. |
| end_generation, close_retained_generation, recover | gm_executor_ prefix | Executor closes old generation and waits for retired links before replacement. |

## Shader variant lookup

[Validation](validation/README.md) routes registration reflection and
device preflight through the same K selector. It reads ordered windows
of up to 64 shader and layout keys and returns an ordinal or a miss.
Rust keeps the registered variants and their native libraries alive.
The lookup scan cost about 50 times as much as the Rust tree lookup
on the [129-row workload](validation/oracle/variant-baseline.csv).
This result covers lookup and marshalling only.

## Archive callbacks

The [archive group](archive/README.md) uses two shared K decisions.
The host catches a native exception and holds the returned archive until
K admits it. On serializer failure the host probes the stage and keeps
the diagnostic. K distinguishes a consumed payload from a write error.
Only the former can lead to discarding an archive. The full check runs
16 open and 16 serialization cases against the joined wasm32 exports.

## Held display updates

The [pending update contract](EXPORTS.md#pending-display-updates)
covers callback publication, direct presentation and executor delivery.
The [combined overlay](oracle/integration.py) installs the same generated
cell at each storage site. [The binding probe](oracle/binding_probe.rs)
runs separately after the unchanged suites. Its five controls bypass
direct storage, executor publication, binding drop, submission and
the locked read. Each must fail at the matching assertion. The normal
pacing controls also cover startup, status and taking a paused update.

## Reports and host boundary

The reports group uses call-local loans. The device keeps byte storage
and native handles alive. Only K changes the logical state in the loans.
A completion is synchronous and belongs to the caller holding the loan.
The operation numbers below are local to their entry points. No callback
retains a slice. See [research.md](research.md) for limitations and measurements.

| K source | K owns | Host supplies |
|---|---|---|
| feedback and duration | Five receipt slots in 38 words, keys, cancellation, callback order, nanosecond rounding, expiry, eviction and publication | Lock, weak callback, monotonic clock and typed reply conversion |
| sampling and ticks | Buffer sizes, first-fit reuse, three free slots, page growth, sample pairs, calibration and ordered replies | Retained SDK objects, page loans, GPU effects and publication into the Rust reply queue |
| memory and shared/gm_accounting | Live and nested allocation visits, classification, iteration and eight totals | Native sizes and borrowed collections |
| probe, counter and requests | First matching counter set, clock initialization, buffer descriptors, attachment slots and indices, allocation error message, range checks and decoding | SDK capability, enumeration, name equality, descriptor and attachment calls, clock, native error description and resolved bytes |

Memory starts at request 1 or request 0 for an empty directory. Requests 1, 4, 5 and 6 take the next live
object, flight, retired object and layer respectively. A missing element
ends that iterator. Requests 0, 2, 3 and 7 read device bytes, borrow one
belt bucket, read an indirect buffer or read zero-buffer bytes. Request 12
walks idle chunks. Requests 13 through 15 walk a flight's chunks, scratch
and readbacks one allocation at a time. Result 8 publishes the report and
9 rejects the completion. Requests 10 and 11 read the same retired
buffer or texture a second time. The K projection takes the
first texture size and the second buffer size. Probe requests 0 through 3 read support, fetch
the list, advance and compare a name. Results 4 and 5 select or refuse.
A timestamp attachment returns a pair of 16-bit indices, u32 MAX for an
unsampled pass or a nonzero page size in the high word. On a size request
the low bit selects a new page over growth. The caller retries the same
pass. Only the first page can sample. A counter query is bounded by 4,096
samples in the production path. Apple targets use little-endian words.

The SDK adapter dispatches bounded requests from [requests.lsrk](reports/requests.lsrk).
Clock request 1 lends two initial words. Commands 2 through 6 create the
descriptor, set the counter set, choose shared storage, set the sample count
and allocate the buffer. Commands 7 through 13 fetch the attachment array,
choose slot zero, bind the buffer and set the four render sample positions.
The host supplies the native no-sample value. Only the vertex start and
fragment end are sampled. No pointer escapes a request batch.

## Running the checks

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR, K_PIN, EXACT3_PIN and RUST_TREE set. RUST_TREE names
the pinned Exact3 root. Use its pinned toolchain and the locked offline
GPU workspace. Only scratch copies receive the test sibling, generated
bindings and adapter. The original crate and all upstream test files
stay unchanged. The script checks the file inventory and the 48 vendored
blobs. It records the host, pins, commands, counts, Lean results and
negative controls in [evidence.json](evidence.json) after success.

The default check builds the reports providers and runs the other
landed group checks in [manifest order](GROUPS.tsv). Each group check
gets an isolated scratch copy and target. A failed group leaves its
log under `$CARGO_TARGET_DIR/metal_reports`. The driver continues
through the remaining groups and the joined graph, writes
`failed-groups.json` there and exits nonzero. Only a successful full
run replaces the aggregate evidence. The final native library is
a single import graph containing all listed production modules. The
check uses `nm -g` to require one definition per generated ABI declaration. A
separate two-module test round-trips the original 50 shared records.
The shared replay exercises typed arena growth, replacement, all fields,
invalid indexes, ordered maps, handler tags and live state transitions.
The inventory recomputes SEAMS.tsv line counts from the pin and rejects
duplicate names or paths, undeclared owners and out-of-order ranks.
[LEAD-NOTES.md](LEAD-NOTES.md) describes the handoff for new groups.

* `./check.sh build` builds the joined native archive and wasm32 module
  with Lean. It runs no tests and needs no Rust build. Both outputs
  must be present in the freshly staged graph. The driver checks for
  one definition of each generated ABI function in each output. Node
  validates the wasm32 module and reads its exports without instantiating
  it. Only then does the driver publish the pair in
  `$CARGO_TARGET_DIR/metal_reports` and print both Lean counts.
  K imports the frozen integer records and the unchanged base 007
  integral and digest providers. To inspect the resulting wasm32
  texture copy ABI separately, run
  `node oracle/texture_requests.mjs "$CARGO_TARGET_DIR/metal_reports/metal_joined.wasm"`.
  This optional diagnostic checks the actual joined artifact against all
  saved messages and 16 invalid loans per message.
* `./check.sh replay` runs committed reports vectors on optimized native, sanitizer
  and Pilot builds. Set GM_FOCUS to one reports source stem for a fault
  sweep. The default check verifies saved refusals by hash and still
  runs the positive Rust, K and adapter tests.
* `./check.sh verify-seeds` checks the current group's fixed-vector
  refusals without a Rust or K build. Run it here for reports. In each
  other group use that group's check. The locks in oracle/seeded record
  the focused program, staged imports, scripts, vectors, edits, both pins,
  failures and checksum. A missing or stale result fails the check.
  After a K or vector change, `./check.sh seed native_present.lsrk`
  in native, for example, first runs the unchanged focused replay and then
  applies the listed edits to that file serially in scratch. The group
  saves its own replacement under oracle/seeded. For a broad sweep use
  `kmutate --fast` with only the affected fixed replay, a full fallback,
  `--max 40 --jobs 2` and separate scratch directories. Review every survivor.
* Run `shared/check.sh` to compare the shared Rust references and replay
  the new K modules on native, Pilot and wasm32. The replay-only mode
  with FOCUS set to the implementation stem without gm_ is for mutations.
  For texture copies, `FOCUS=copy ./shared/check.sh fast` uses the
  fixed Rust traces on all three Laser builds. The replay mode also
  runs wasm32. The default parent check includes the shared suite and
  verifies [the copy sweep inputs](shared/copy-proof.json).
* Run `python3 shared/history.py check` from this directory to compare
  nine snapshots with the pinned Rust deque and replay 1,205 arrivals
  on all three builds and wasm32. The full driver also checks the
  [recorded mutations](shared/history-proof.json) and links the Rust
  adapter to both the ordinary and deliberately changed K libraries.
  Substituting the stock publish or snapshot result must fail.
  On macOS, after `./check.sh build`, `python3 oracle/bench_history.py`
  times the pinned deque and the same adapter used in the overlay.
  It prints elapsed time, a checksum and peak RSS for every sample.
* On macOS the default check harvests the original Rust observations,
  compares them byte for byte, then runs Metal and exact-gpu-painter with
  the selected bodies replaced. It also requires named Rust tests to
  fail when the corresponding calls are bypassed. Other hosts explicitly
  skip the Apple-only steps. Metal itself requires an Apple device.
  The portable K graph also builds for wasm32. Node runs its joined entry
  and checks the workgroup products against the Rust observations.
* `./check.sh bench` prints raw paired optimized conversion samples and
  peak process RSS. `./check.sh harvest` replaces the saved observations
  on macOS. Use it only when intentionally refreshing the fixtures.

## Reports test replay

[The case list](oracle/cases.tsv) covers the 17 cases in src/tests.rs.
In separate scratch runs the original device and the integrated device
record the same submissions, capability inputs and six tick queries.
The two Metal validation child processes are distinguished by their
default and nil seeds. The script compares every input byte and requires
the listed K calls to return successfully on the relevant test thread.
The normal integration and dependent runs have no observers.

The device codec is built separately from the unchanged vendored sources
in their provider order. It decodes and re-encodes every submitted frame,
including the 16 MiB uploads, and checks the requested capability masks.
These calls are replay evidence. Production queue, validation and transfer
paths keep their own partial status. The Metal tests still depend on an
Apple host with timestamp support and the Metal validation layer.

## Group test attribution

The manifests under each group’s oracle name the required K operations
for unmodified Rust cases. The check obtains executable paths from
Cargo JSON, compares test files with the pin and runs one exact case per
process. It records calls after successful returns across all its threads.
This includes the publisher in the archive race. The ordinary Metal and
painter runs have no tracing. The hostile registration case reaches the
queue scan during submission. The scanner does not verify manifests.

## Scaffolding

Physical lines in each oracle and its check script are shown below.
The Rust adapter column counts files under oracle/adapter or shared/adapter. Python
includes overlay source substitutions and shared drivers. The root also
has Node wasm32 probes for the joined graph and timestamp packets. The shared row counts its own Node runner.
K here means oracle helpers, replay tests and the shared link probe.
Generated bindings, saved vectors and production modules are excluded.
None of this scaffolding counts toward coverage.

| Group | Rust oracle | Rust adapter | Python | K | Shell | Node |
|---|---:|---:|---:|---:|---:|---:|
| reports | 1515 | 515 | 1764 | 294 | 22 | 170 |
| archive | 584 | 227 | 312 | 104 | 17 | 0 |
| validation | 532 | 89 | 347 | 39 | 17 | 61 |
| native | 1943 | 667 | 1145 | 157 | 18 | 34 |
| pacing | 1243 | 364 | 917 | 334 | 46 | 16 |
| surfaces | 797 | 469 | 1057 | 507 | 48 | 0 |
| resources | 1026 | 657 | 1170 | 607 | 81 | 69 |
| passes | 262 | 45 | 265 | 39 | 17 | 42 |
| transfers | 134 | 82 | 49 | 28 | 17 | 0 |
| queue | 309 | 150 | 47 | 21 | 17 | 0 |
| executor | 301 | 69 | 77 | 18 | 17 | 0 |
| shared | 284 | 404 | 473 | 830 | 19 | 185 |
