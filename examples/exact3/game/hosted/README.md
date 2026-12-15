# exact-game-hosted

Experimental Laser K port of game/hosted. Use the lane environment, set
RUST_TREE to the Exact3 checkout and run `./check.sh`. The reference and
shipping game stay unchanged. See [coverage](coverage.csv) for the current
implementation of this interface and [research](research.md) for evidence.

## Interface and owners

Names in the right column omit the K prefix `hw_`. Storage is exclusive to
one world. The adapter lends typed arrays for one synchronous call and
executes requests on external sessions, device objects and user callbacks.
K owns slot meanings, transitions, bounds and publication. No borrowed
pointer survives a callback. A refusal returns a status and preserves earlier
commits. Discard unpublished storage and retire the world on an unexpected
trap, whose charge is unknown.

| Rust public interface | K counterpart and state owner |
|---|---|
| exact_game_host, DeviceEvent | Dependency reexports. The host owns input stamps and queue contents. K consumes event tags and coordinates. |
| VIEW, ABSENCE_TOPIC, POST_TOPIC | HW_VIEW, HW_ABSENCE_TOPIC, HW_POST_TOPIC. Constant view identity and message bytes. |
| Post, Absence | command, delivery. The game owns the translator. K requests translation before admitting or applying input. |
| FrameOverlay, on_shaders, on_frame, on_replies, wants_continuous_frames, set_os_text_bridge | bind, draw, reply, schedule, install. The host owns trait objects and GPU resources. K schedules calls. |
| HostedWorld, new, session | init, health. The world owns a session handle. Session owns simulation and render state. |
| with_bundle_sha256, with_bundle_sha256_hex | pin, unhex. K owns pin validation, adapter lends bundle storage. |
| with_posts, with_absence, with_record, with_session_record, with_pressure_hook, with_haptics, with_sound_sink, set_sound_sink, with_frame_overlay, set_os_text_bridge, with_audio_output, audio_output | install, enabled. The host retains callbacks and Arc handles. The world tracks installed capabilities. |
| with_fields, Field, Field::of | formed, declare. K owns schema classification, the session supplies names and canonical shapes. |
| post_origin, view_facts, render_scale, internal_pixels, last_absence | world slots ORIGIN, FACTS, SCALE, WIDTH/HEIGHT, LAST. K publishes after success. |
| set_render_scale, set_haptic_sink, push_haptic, take_haptics | scale, install, push, drain. K owns redraw and bounded FIFO. |
| into_made, into_made_with | made, load. K validates the envelope and orders restore requests. The caller supplies a wrapper and keeps a refused save. |
| World::shaders, view | bind, view, attached. K decides generation, format, registration, size and redraw. The device owns lifecycle validation. |
| World::admit, frame | admit, delivery, frame, tick, draw, schedule. K selects queue action, effects and progress. Session and queue execute their own operations. |
| World::record | custom, poll, object. K owns accepted and waiting entries, sequence and output publication. |
| World::state, pressure, replies, save | state, pressure, reply, save, write. K owns absence, pause requests, rate, retries, save mark and bytes. |
| TickSample (tick_index, duration_ns, hash), WorkCounters (observer_visits, frame_encodes) | observe, count. K owns cursor and counts. Session measures ticks and computes requested hashes. |
| MAX_TIMING_SAMPLES, FrameTimingSample (frame_index, frame_ns, ticks_run, present_skipped, render_scale, memory_pressure, thermal_pressure) | HW_MAX_TIMING_SAMPLES, timing. K owns retention, indices and drops. Host supplies elapsed time. |
| FrameTimingLog, push, samples, len, is_empty, total_recorded, dropped, clear | timing, clear and ring slots. Rust exposes the typed VecDeque view. |
| observe, observe_work, seed_linear_observer_history, seed_restored_occupancy_fault | names, observe, count, report. K selects search and occupancy policies. Host owns the callback and shared counter cell. |
| with_tape_recorder, enable_tape_recorder, export_capsule | tape. K owns install, detach, export and reattach decisions. Replay owns History and capsule encoding. |
| frame_timing_log, frame_timing_log_mut | timing storage borrowed through the Rust log. |

## Measurement plan

Use repeated bounded timing pushes with identical samples and observable
counts, alternating optimized Rust and native K. Report raw paired times,
storage and uncertainty. The shared machine and ABI costs preclude a
shipping decision from this microbenchmark.
