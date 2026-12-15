# Apple world host

Experimental port of exact-apple-world. Run `./check.sh` with the pinned
Laser, Lean checker, RUST_TREE, CARGO_TARGET_DIR and LASER_CACHE_DIR set.
All work trees and products belong under the target directory.
See coverage.csv for the implemented subset. This table specifies the
interface first. Entries without evidence are plans.

## Public interface and state

Names in the K column use the aw_ prefix unless qualified. A request
borrows its input until completion. The named owner commits output only
after success. Refusals carry the failing operation. Discard unpublished
work on trap and treat its charge as unknown. A completed OS rename can
already be visible. Rust owns native references and callback lifetimes.

| Rust module and public items | K counterpart | Owner |
|---|---|---|
| clocks, AppleClocks, Default, new, monotonic, wall, event_time | launch, monotonic, wall, event | Session clock stores launch epoch and continuous mark. OS supplies readings on request. |
| store, SaveStore, open, load, keep, set_aside | stem, store, suffix, failure | Store owns lock lifetime, inhibit latch, slot search, write and sync order. Host holds files. |
| host, SURFACE, CAPABILITIES, OPTIONAL_CAPABILITIES, MAX_PENDING_REFUSALS | surface, caps, refusal_room | Host selects simulator flags and bounded FIFO. |
| AppleWindow (Host, Standalone, Headless), AppleMetalHost, HeadlessHost, FrameHost | attach, detach, output, envelope_action | Frame thread owns device and layer requests. OS owns layer binding. |
| HeadlessPacer, FrameExecutor, NullDevice, new, Device | wait, period, submit | Pacer owns deadlines and update requests. Device owns ordered replies. |
| hosted, AppleDeviceEvent (Pointer, Contact, Action, PadLeft, PadButton, PadAxis, Step) | input, pad | Session lends typed payloads through completion. |
| HostedWorld, new, make, FIXTURE | make, read, write, fixture | World owns restore choice, identity admission, queued input, fixture counts and saved envelope. Game owns simulation. |
| HostedWorld as World, shaders, view, admit, frame, record, state, pressure, replies, save | ticks, lifecycle, render, origin, publish, record, write | Frame thread owns tick debt, release order, texture generation, visibility, absence, pending records and sequence. |
| rendered, RenderedWorld, from_hosted, from_hosted_with_surface, inner | rendered, refresh | Rendered world owns game-hosted handle, custom surface and side publication. inner borrows. |
| RenderedWorld as World, shaders, view, admit, frame, record, state, pressure, replies, save | map_device, refresh, record, game/hosted requests | Game hosted world owns simulation and GPU frame. Adapter lends typed callbacks. |
| MAX_RECORD_BYTES, MAX_PENDING_POSTS, MAX_ANCHORS, MAX_PENDING_HAPTICS | limits | Session admission and side queues. |
| WorldSurface, command_topic, record, anchors, take_haptics, absence_topic | surface requests | Application owns callbacks. World owns snapshot, latest anchors and bounded cues. |
| AnchorSlot, HapticQueue, AudioSlot, Sides, new, with_fault_sink | sides, publish | Shared slots for anchors, haptics, audio, wake, fault_sink, shaders, assets and capabilities. Host synchronizes and retains handles. |
| WorldMake, WorldRow (surface, make), __world_row!, world_table!, exact_world_mount | lookup, mount | Static registry owns embedded shaders and assets. Rust expands C exports. |
| WorldSession, start, start_metal, start_registered, start_row, start_rendered, start_row_with | open, run | Session owns name, window ID, view facts, clocks and frame thread. Mounted world owns kept save. |
| surface_name, ready, refusal, take_refusal, ended, saved, aside, frame_count, pictures | status, output | Frame host publishes counters, latest refusal, FIFO and snapshots. |
| pointer, contact, action, wants_gamepad, gamepad_left, gamepad_button, gamepad_axis, step, post_message | input, pad, accepts | Session submits validated events to game/mount. |
| resize, resize_facts, set_safe_area, safe_area | pixels, scale, safe | Session retains last good dimensions and sanitized insets. |
| audio_output, set_visible, set_suspended, set_focus, set_pressure | pause, control | Session requests audio pause and mount notices. AudioPull owns samples. |
| enable_snapshot, read_snapshot | snapshot | Metal owns capture. |
| take_record, take_record_fit, take_anchors, take_haptics | fits, drain | Session retains short-buffer record for retry. Other slots drain once. |
| close, close_detached, Drop | shutdown | Session requests unmount then joins or transfers join to reaper. |
| project_world_anchor, AnchorTable, WorldAnchor, WorldHaptic, HAPTIC_IMPACT_LIGHT, HAPTIC_IMPACT_MEDIUM, HAPTIC_IMPACT_HEAVY, HAPTIC_NOTIFY_SUCCESS, HAPTIC_NOTIFY_WARNING, HAPTIC_NOTIFY_ERROR, HAPTIC_SELECTION | game/host anchors and types | Reexports owned by game host. |
| ffi, ExactWorldHandle, mount_c, mount_in | mount, lookup | ABI retains wake context and live session or ended refusal. |
| hid_usage_to_w3c_code | hid | Static code table. |
| exact_world_resize, exact_world_set_safe_area, exact_world_pointer, exact_world_contact, exact_world_key, exact_world_key_usage, exact_world_post_message | pixels, phase, contact, hid, accepts | FFI validates borrowed inputs then requests session delivery. |
| exact_world_gamepad_ready, exact_world_gamepad_left, exact_world_gamepad_button, exact_world_gamepad_axis | pad | Session owns opt-in and admission. |
| exact_world_take_record, exact_world_take_anchors, exact_world_take_haptics, exact_world_take_refusal | fits, drain, prefix | ABI borrows caller buffers. Session consumes selected outputs. |
| exact_world_ended, exact_world_frame_count, exact_world_set_visible, exact_world_set_suspended, exact_world_set_focus, exact_world_set_pressure | status, control, pressure | Session owns lifecycle. |
| exact_world_enable_snapshot, exact_world_take_snapshot | snapshot | Host retains capture and copies on request. |
| ExactWorldAudioHandle, exact_world_audio_retain, exact_world_audio_configure, exact_world_audio_render_planar, exact_world_audio_set_interrupted, exact_world_audio_release | audio, planar | Retained independent audio reference outlives session. Caller lends disjoint planes. |
| exact_world_close | shutdown | Handle consumed once. Main queue releases layer after join. |

## Measurement rule

Event timestamps in seconds to host nanoseconds, with the same finite
inputs and checksum, alternating optimized Rust and native K in one
process. Record raw times and working storage. This is a baseline only.
