# Apple world host

Experimental port of exact-apple-world. Run `./check.sh` with the pinned
Laser, Lean checker, K_PIN, EXACT3_PIN, RUST_TREE, CARGO_TARGET_DIR and
LASER_CACHE_DIR set.
All work trees and products belong under the target directory.
See coverage.csv for the implemented subset. This table specifies the
interface first. Entries without evidence are plans.

## Current boundary

Four files have K implementations of the Apple-world policy, with
native drivers for clocks, storage, the frame host and rendered worlds.
The FFI, session and hosted game modules are partial. Their unresolved
interfaces and affected line ranges are in BLOCKERS.md. The integration
overlays a disposable copy and calls a generated K archive at run time.
The pinned Rust tree and all test bodies stay unchanged. See
[coverage](coverage.csv), [evidence](evidence.json), [two-contact
evidence](oracle/contacts.json), [research](research.md), [blockers](BLOCKERS.md)
and the [status report](REPORT.md).

| K owner | Native work still live |
|---|---|
| clocks.lsrk stores the epoch and mark, computes elapsed time and exact timestamp rounding, and requests fallback | Wall, continuous and monotonic clock reads |
| store.lsrk selects paths, slot search, lock and IO order, comparison, inhibition, failure and diagnostic bytes | Path conversion, file lifetime, IO buffers, atomic operations and temporary chunk loans |
| ffi.lsrk and session.lsrk validate HID, UTF-8, pressure, pointer phases, contact inputs, plane separation, registry match, window and destination guards | C pointer loans, main-queue release, wake context, handle lookup, ObjC objects, audio execution and snapshots |
| host.lsrk and session.lsrk own deadlines, park decisions, output flags, refusal ring order, capability masks, save actions and wakes | Thread parks, atomics, locks, layer, executor, reply payloads and retained saves |
| lib.lsrk, controls.lsrk and session.lsrk own view and safe-area state, newest-record retry, gamepad and message admission, startup, suspension, panic selection, public messages and shutdown | World table expansion, session and guest handles, payload downcasts, synchronization, string storage, audio and thread lifetime |
| hosted.lsrk, envelope.lsrk, controls.lsrk, fixture.lsrk and scene.lsrk own fixture observations, release order, frame debt, absence, input gates, key retention, origin, EXAW, restoration route, scene state and texture lifecycle | Sim, registration, typed queue, application logic, ECS queries, held strings and GPU command payloads |
| rendered.lsrk owns callback order, anchor comparison, publication, refusal, sequence, device admission, side limits and wake policy | Rust game-hosted rendering, guest dispatch, locks and payloads |

Only the operations named above are implemented. The following design
map includes planned K entry points for the rest of the public surface.

## Public interface and state

Names in the K column use the aw_ prefix unless qualified. A request
borrows its input until completion. The named owner commits output only
after success. Refusals carry the failing operation. Discard unpublished
work on trap and treat its charge as unknown. A completed OS rename can
already be visible. Rust owns native references and callback lifetimes.

| Rust module and public items | K counterpart | Owner |
|---|---|---|
| clocks, AppleClocks, Default, new, monotonic, wall, event_time | launch, monotonic, wall, event | Session clock stores launch epoch and continuous mark. OS supplies readings on request. |
| store, SaveStore, open, load, keep, set_aside | transaction, complete, stem_chunk, compare, suffix, failure_part | Store owns lock lifetime, inhibit latch, slot search, write and sync order. Host holds files. |
| host, SURFACE, CAPABILITIES, OPTIONAL_CAPABILITIES, MAX_PENDING_REFUSALS | surface, caps, room, fifo | Host selects simulator flags and bounded FIFO. |
| AppleWindow (Host, Standalone, Headless), AppleMetalHost, HeadlessHost, FrameHost | attach, unbind, executor, output, save_actions, fault | Frame thread owns device and layer requests. OS owns layer binding. |
| HeadlessPacer, FrameExecutor, NullDevice, new, Device | wait, pacing, null, enqueue, poll | Pacer owns deadlines and update requests. Device owns ordered replies. |
| hosted, AppleDeviceEvent (Pointer, Contact, Action, PadLeft, PadButton, PadAxis, Step) | input, pad | Session lends typed payloads through completion. |
| HostedWorld, new, make, FIXTURE | restore, read, write, identity, fixture_record, fixture_anchor, fixture_haptics | World owns restore choice, identity admission, queued input, fixture counts and saved envelope. Game owns simulation. |
| HostedWorld as World, shaders, view, admit, frame, record, state, pressure, replies, save | ticks, state, draw, origin, republish, advance, write | Frame thread owns tick debt, release order, texture generation, visibility, absence, pending records and sequence. |
| rendered, RenderedWorld, from_hosted, from_hosted_with_surface, inner | rendered, project, refresh, anchor_equal | Rendered world owns game-hosted handle, custom surface and side publication. inner borrows. |
| RenderedWorld as World, shaders, view, admit, frame, record, state, pressure, replies, save | map_device, refresh, record, game/hosted requests | Game hosted world owns simulation and GPU frame. Adapter lends typed callbacks. |
| MAX_RECORD_BYTES, MAX_PENDING_POSTS, MAX_ANCHORS, MAX_PENDING_HAPTICS | limits | Session admission and side queues. |
| WorldSurface, command_topic, record, anchors, take_haptics, absence_topic | surface requests | Application owns callbacks. World owns snapshot, latest anchors and bounded cues. |
| AnchorSlot, HapticQueue, AudioSlot, Sides, new, with_fault_sink | sides, publish | Shared slots for anchors, haptics, audio, wake, fault_sink, shaders, assets and capabilities. Host synchronizes and retains handles. |
| WorldMake, WorldRow (surface, make), __world_row!, world_table!, exact_world_mount | lookup, mount | Static registry owns embedded shaders and assets. Rust expands C exports. |
| WorldSession, start, start_metal, start_registered, start_row, start_rendered, start_row_with | open, kept, panic, session_text, run | Session owns name, window ID, view facts, clocks and frame thread. Mounted world owns kept save. |
| surface_name, ready, refusal, take_refusal, ended, saved, aside, frame_count, pictures | status, output | Frame host publishes counters, latest refusal, FIFO and snapshots. |
| pointer, contact, action, wants_gamepad, gamepad_left, gamepad_button, gamepad_axis, step, post_message | input, pad, accepts | Session submits validated events to game/mount. |
| resize, resize_facts, set_safe_area, safe_area | resize, observe_view, insets, safe | Session retains last good dimensions and sanitized insets. |
| audio_output, set_visible, set_suspended, set_focus, set_pressure | pause, suspend | Session requests audio pause and mount notices. AudioPull owns samples. |
| enable_snapshot, read_snapshot | snapshot | Metal owns capture. |
| take_record, take_record_fit, take_anchors, take_haptics | inbox, fits, drain | Session retains short-buffer record for retry. Other slots drain once. |
| close, close_detached, Drop | run | Session requests unmount then joins or transfers join to reaper. |
| project_world_anchor, AnchorTable, WorldAnchor, WorldHaptic, HAPTIC_IMPACT_LIGHT, HAPTIC_IMPACT_MEDIUM, HAPTIC_IMPACT_HEAVY, HAPTIC_NOTIFY_SUCCESS, HAPTIC_NOTIFY_WARNING, HAPTIC_NOTIFY_ERROR, HAPTIC_SELECTION | game/host anchors and types | Reexports owned by game host. |
| ffi, ExactWorldHandle, mount_c, mount_in | mount_next, lookup | ABI retains wake context and live session or ended refusal. |
| hid_usage_to_w3c_code | hid | Static code table. |
| exact_world_resize, exact_world_set_safe_area, exact_world_pointer, exact_world_contact, exact_world_key, exact_world_key_usage, exact_world_post_message | pixels, phase, contact, hid, accepts | FFI validates borrowed inputs then requests session delivery. |
| exact_world_gamepad_ready, exact_world_gamepad_left, exact_world_gamepad_button, exact_world_gamepad_axis | pad | Session owns opt-in and admission. |
| exact_world_take_record, exact_world_take_anchors, exact_world_take_haptics, exact_world_take_refusal | fits, drain, prefix | ABI borrows caller buffers. Session consumes selected outputs. |
| exact_world_ended, exact_world_frame_count, exact_world_set_visible, exact_world_set_suspended, exact_world_set_focus, exact_world_set_pressure | status, control, pressure | Session owns lifecycle. |
| exact_world_enable_snapshot, exact_world_take_snapshot | snapshot | Host retains capture and copies on request. |
| ExactWorldAudioHandle, exact_world_audio_retain, exact_world_audio_configure, exact_world_audio_render_planar, exact_world_audio_set_interrupted, exact_world_audio_release | audio, planar | Retained independent audio reference outlives session. Caller lends disjoint planes. |
| exact_world_close | close_request, run | Handle consumed once. Main queue releases layer after join. |

## Measurement rule

Event timestamps in seconds to host nanoseconds, with the same finite
inputs and checksum, alternating optimized Rust and native K in one
process. The separate memory probe runs one arm per child using the same
optimized binary. It measures peak resident bytes with wait4, including
the executable, loader and runtime. Both arms use an 8 KiB stack input.
See the [raw measurements](oracle/bench.txt). This is a baseline only.

## Running

Use the pinned environment and set `RUST_TREE` to the Exact3 root. The
full run requires the offline Cargo cache, rustc 1.100.1, Python 3,
Node and kmutate. The macOS cases need the Apple SDK, Swift and Metal.
Other hosts record the Apple-only skips. Only the macOS run has been
tested here. The portable library and
tests build from committed K alone. Keep build and cache directories
outside the checkout. Run stages sequentially when sharing a target.

```bash
./check.sh
./check.sh bench
python3 -B oracle/memory.py
```

The full command re-harvests the clock and private reference vectors,
executes K tests in three arms, checks Lean, builds the archive, runs
Wasm and libm comparisons, then exercises generated cases, stock Rust,
Chronobounce and the integrated Apple suite. It samples up to 40 faults per
implementation with seed 17, reports survivors and writes evidence even
on a red integrated test. The fault runner uses the crate as its copy
root. Each mutant runs the committed replay tests
that transitively call the changed function. The runner limits CPU time
for non-returning variants. The native check repeats the isolated M4 test
in three alternating pairs of stock and integrated binaries, saving each
outcome to oracle/resume.json. It also repeats the anchor test 20 times
per configuration with stock, integrated and traced integrated binaries
and records the results in oracle/anchors.json.
A separate build enables two contacts and, on macOS, offscreen snapshot
readback. It records its commands, selected calls and outcomes in
oracle/contacts.json. The final evidence combines these outcomes and
rejects stale or mismatched repeat runs. The overall exit
is nonzero when a required run fails. The observed M4 and anchor failures are documented
in research.md. No default test is filtered out of the full run.

Use `./check.sh k` without Rust for replay, Lean and the archive.
`replay`, `wasm`, `integrate`, `contacts` and `mutations` select narrower
runs. `refresh` deliberately rewrites the tracked vectors from the pin.
The integration-only audit records successful returns on named Rust
test threads. The normal run requires calls on specific test threads in both crates.
A separate executable calls every generated wrapper with neutral inputs,
then repeats the calls with immediate successful returns before K.
The trace must reject every bypass. This control checks reachability.
A recorded call establishes execution of the named
operation. A complete replacement also requires ownership of every
body, allocation and failure in the source row.

On macOS, run `python3 -B oracle/diagnose.py` separately to trace
scheduling before and after suspension in a disposable stock build.
The probe logs the mount scheduler and the executor result. It never
changes the test. It is excluded from the verification counts.

## Protocol

A zeroed AwFifo or AwInbox starts empty. AwFifo returns a one-based
slot while its caller holds the queue lock. Zero means no transfer.
AwInbox bit 0 replaces the current string and bit 1 takes it. The
same lock protects each state and its corresponding native payload.
AwStore starts with aw_transaction. The driver executes the requested
effect and hands its result to aw_complete. Both delegate ordinary file
transitions to aw_store_begin and aw_store_step. A u64 cursor permits
multiple u32 byte loans. Request zero ends the transaction. A refusal after
rename can mean the destination has already changed. Do not retry
blindly. AwScene uses a nonzero serial for live textures. AwPublication
holds at most one pending custom record or refusal. Its sequence
increments only on successful take. See the comments next to each K
operation for the numeric request and completion values.

## Scaffolding size

Physical lines exclude the original Rust bodies retained in the scratch
tree, generated bindings, vector data and evidence. Only the first
row is local implementation. The Python adapter count includes its
inline Rust fragments.

| Component | Lines |
|---|---:|
| Local K implementation and shared declarations | 1,276 |
| Unchanged dependency K | 31,163 |
| Rust adapter files and include fragments | 615 |
| Python overlay and native linker | 605 |
| Rust probes, differential and benchmark | 392 |
| K replay and private checks | 763 |
| Other Python harness | 757 |
| Node runner | 15 |
| Shell entry and SDK selection | 35 |
| Rejected K interface examples | 10 |
