# Apple world host

Experimental port of exact-apple-world at rung 2. The
[audit response](AUDIT-RESPONSE.md) describes the clean checkout,
adapter controls and remaining limits. See [Running](#running) for
the environment and the location of fresh results.

## Current boundary

Four files have K implementations of the Apple-world policy, with
native drivers for clocks, storage, the frame host and rendered worlds.
The FFI, session and hosted game modules are partial. Their unresolved
interfaces and affected line ranges are in BLOCKERS.md. The integration
overlays a disposable copy and calls a generated K archive at run time.
The pinned Rust tree and default suite test bodies stay unchanged. See
[coverage](coverage.csv), [evidence](evidence.json), [two-contact
evidence](oracle/contacts.json), [research](research.md), [blockers](BLOCKERS.md)
and the [status report](REPORT.md).

| K owner | Native work still live |
|---|---|
| clocks.lsrk stores the epoch and mark, computes elapsed time and exact timestamp rounding, and requests fallback | Wall, continuous and monotonic clock reads |
| store.lsrk selects paths, slot search, lock and IO order, comparison, inhibition, failure and diagnostic bytes | Path conversion, file lifetime, IO buffers, atomic operations and temporary chunk loans |
| ffi.lsrk, wake.lsrk, assembly.lsrk, retry.lsrk and session.lsrk assemble mount diagnostics, select callback slots, order drawable resizing and mount text loans and validate HID, UTF-8, pressure, pointer phases, contact inputs, plane separation, registry match, window and destination guards | C pointer loans, main-queue release, wake context, handle lookup, ObjC objects, audio execution and snapshots |
| host.lsrk and session.lsrk own deadlines, park decisions, output flags, refusal ring order, capability masks, save actions and wakes | Thread parks, atomics, locks, layer, executor, reply payloads and retained saves |
| lib.lsrk, assembly.lsrk, controls.lsrk, retry.lsrk and session.lsrk own view and safe-area state, newest-record retry and byte windows, gamepad and message admission, readiness publication before gamepad demand, suspension, panic selection, public messages and shutdown | World table expansion, session and guest handles, payload downcasts, synchronization, buffer loans, Fragment formatting, audio and thread lifetime |
| hosted.lsrk, envelope.lsrk, assembly.lsrk, retry.lsrk, controls.lsrk, fixture.lsrk, history.lsrk, keys.lsrk and scene.lsrk own anchor history, touch and focus state, fixture observations, release order, frame debt, absence, input gates, key retention, origin, EXAW, restoration route, scene state and texture lifecycle | Sim, registration, typed queue, application logic, ECS queries, buffer loans and GPU command payloads |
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
| hosted, AppleDeviceEvent (Pointer, Contact, Action, PadLeft, PadButton, PadAxis, Step) | input, pad, keys, touch, focus, cancel_touch | Session lends typed payloads through completion. |
| HostedWorld, new, make, FIXTURE | restore, head, tail, metadata, read, write, identity, fixture_record, fixture_anchor, fixture_haptics | World owns restore choice, identity admission, queued input, fixture counts and saved envelope. Game owns simulation. |
| HostedWorld as World, shaders, view, admit, frame, record, state, pressure, replies, save | ticks, state, draw, origin, history, republish, advance, write | Frame thread owns tick debt, release order, texture generation, visibility, absence, pending records and sequence. |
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
| take_record, take_record_fit, take_anchors, take_haptics | inbox, fits, loan, stash, drain | Session retains short-buffer record for retry. Other slots drain once. |
| close, close_detached, Drop | run | Session requests unmount then joins or transfers join to reaper. |
| project_world_anchor, AnchorTable, WorldAnchor, WorldHaptic, HAPTIC_IMPACT_LIGHT, HAPTIC_IMPACT_MEDIUM, HAPTIC_IMPACT_HEAVY, HAPTIC_NOTIFY_SUCCESS, HAPTIC_NOTIFY_WARNING, HAPTIC_NOTIFY_ERROR, HAPTIC_SELECTION | game/host anchors and types | Reexports owned by game host. |
| ffi, ExactWorldHandle, mount_c, mount_in | mount_text, mount_next, lookup, wake | ABI retains wake context and live session or ended refusal. |
| hid_usage_to_w3c_code | hid | Static code table. |
| exact_world_resize, exact_world_set_safe_area, exact_world_pointer, exact_world_contact, exact_world_key, exact_world_key_usage, exact_world_post_message | pixels, resize_request, phase, contact, hid, accepts | FFI validates borrowed inputs then requests session delivery. |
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

Set `LASER`, `LASER_LEAN_CHECK`, `K_PIN` and `EXACT3_PIN` from the
pinned environment. Set `RUST_TREE` to the Exact3 root, or use
`EXACT3_BASE`. Supply absolute external `CARGO_TARGET_DIR` and
`LASER_CACHE_DIR` directories. If omitted, the script creates a
temporary target and uses a cache under it. Run stages sequentially
when sharing a target. The full run needs offline Cargo dependencies,
rustc 1.100.1, Python 3, Node and kmutate. On macOS the Apple SDK,
Swift and Metal are needed too. Other hosts record Apple-only skips.

```bash
./check.sh
./check.sh bench
python3 -B oracle/memory.py
```

The full command prints the report directory,
`$CARGO_TARGET_DIR/aw/reports`. It writes fresh `vectors.txt`,
`answers.txt`, `evidence.json`, `resume.json`, `anchors.json` and
`contacts.json` there. The first two must equal the committed Rust
answers byte for byte. The committed reports are reviewed snapshots.
All builds, overlays, mutation tables and repeat logs go under the
target directory. The full command clears old reports before starting
and only repeats binaries from a completed core run. Every failed
assertion remains in the evidence. The exit status tests parity with
stock, required observations, probes and repeats. See strict_pass for
the all-green result, including the stock suites.

`./check.sh k` runs replay on three arms, Lean verification and the
archive build without Rust sources. It also runs the four imported
test modules together with the version 2 JSON report. Every entry must
complete and every listed test must pass. For the combined ABI build
the join includes the shared declarations once and strips imports. `./check.sh wasm` also runs the
Wasm tests with the default stack. `replay`, `integrate`, `contacts`
and `mutations` select narrower runs. `refresh` and `capture` harvest
answers into the same external report directory. The full check
validates the entire vendored inventory against [its digest list](vendor.sha256)
and separately requires the six base files to match the newest
snapshot. The other dependency directories need not be checked out.

The full command compares generated inputs and locked libm results,
runs stock Rust and integrates the K archive with Chronobounce and
Apple world. NaNs compare by class and other rounding results by
bits, including signed zero. Each original Rust test runs unfiltered
in the default suites. The trace checks required K calls on named test
threads. A separate executable calls every binding, then checks that
early returns prevent observations. It also changes one field or scalar
below each generated return, then checks that replaying the ordinary
answer after a successful call is detectable. To check result use in
handwritten code, [runtime probes](oracle/influence.py) compare ordinary
and deliberately changed K archives. A second check changes each
applicable [call site](oracle/consumer-sites.tsv) independently in
optimized Rust, including four edited values. A discarded change must
vanish while the consumed change must remain. See the
[audit response](AUDIT-RESPONSE.md) for the seeded bypass and limits.

The mutation survey runs seed 17 with up to 40 faults per implementation
in private copies. Reuse requires the active compiler pin.
The survey hashes the implementation, transitively selected K tests,
raw vectors, fault runner and matching survivor notes. A second digest
binds those inputs to the active pin and all vendored file digests.
The current full run checks the inventory before reuse. Each new sweep first runs the tests that transitively call the
affected function and then runs the whole replay on survivors, with a
CPU limit for nontermination. To
repeat just the independent reviewer's 14 faults, run
`source oracle/sdk.sh` and `python3 -B oracle/audit_mutations.py` with
the target directory set. See [the recorded failures](oracle/audit-mutations.json).

On macOS the full run alternates three pairs of isolated M4 trials and
runs the anchor case 20 times each on stock, integrated and traced
integrated binaries. Only the isolated anchor copies wait for the
second Picture before the unchanged frame-count assertion. A separate build enables two contacts and, on
macOS, offscreen snapshot readback. The final summary rejects missing
or stale results. See [the report](REPORT.md) for the observed failures.

On macOS, run `python3 -B oracle/diagnose.py` separately to trace
scheduling before and after suspension in a disposable stock build.
The probe logs the mount scheduler and the executor result. It never
changes the test. It is excluded from the verification counts.

## Protocol

aw_piece returns a source slot, offset and byte count for each part
of a message or EXAW envelope. A zero slot finishes the stream. An
empty part with a nonzero slot still advances the cursor. The caller
lends the three inputs and allocates the output. K chooses the order
and the windows and writes them with aw_loan and aw_stash. This also
works when the sum of the section lengths exceeds a u32.

A zeroed AwFifo or AwInbox starts empty. AwFifo returns a one-based
slot while its caller holds the queue lock. Zero means no transfer.
AwInbox bit 0 replaces the record and bit 1 takes it. When only bit 0
is set, aw_loan supplies windows and aw_stash writes retry bytes. Only
the final String conversion needs the entire UTF-8 sequence. AwKeys
holds the live count. Each action starts with a zeroed cursor and a
spare row. The caller lends up to two rows at the requested position
and performs the requested transfer. Release walks the original press
order. A repeated press moves the key to the tail. AwHistory holds a
count over a fixed 128-row loan. AwTouch retains the last position
until cancellation or release. The host synchronizes shared slots.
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
| Local K implementation and shared declarations | 1,521 |
| Unchanged dependency K | 31,689 |
| Rust adapter files and include fragments | 810 |
| Python overlay and native linker | 639 |
| Rust probes, differential and benchmark | 640 |
| K replay and private checks | 956 |
| Other Python harness | 1,348 |
| Node runner | 15 |
| Shell entry and SDK selection | 46 |
| Rejected K interface examples | 10 |
