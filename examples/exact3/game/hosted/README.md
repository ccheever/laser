# exact-game-hosted

Experimental Laser K port of game/hosted. Set
`RUST_TREE` to the Exact3 checkout and run `./check.sh`. The reference and
shipping game stay unchanged. See [coverage](coverage.csv) for the current
implementation of this interface, [research](research.md) for evidence and
[the audit response](AUDIT-RESPONSE.md) for the six findings.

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
| with_fields, Field, Field::of | formed, declare, index, find. K owns schema classification, the session supplies names and canonical shapes. |
| post_origin, view_facts, render_scale, internal_pixels, last_absence | world slots ORIGIN, FACTS, SCALE, WIDTH/HEIGHT, LAST. K publishes after success. |
| set_render_scale, set_haptic_sink, push_haptic, take_haptics | scale, install, push, drain. K owns redraw and bounded FIFO. |
| into_made, into_made_with | made, load. K validates the envelope and orders restore requests. The caller supplies a wrapper and keeps a refused save. |
| World::shaders, view | bind, view, attached. K decides generation, format, registration, size and redraw. The device owns lifecycle validation. |
| World::admit, frame | admit, delivery, frame, tick, draw, schedule. K selects queue action, effects and progress. Session and queue execute their own operations. |
| World::record | custom, sync, retained, retain, change, poll, compact, live_bytes, publish, plain, object. K owns accepted and waiting entries, sequence and output publication. |
| World::state, pressure, replies, save | state, pressure, reply, save, capture, write. K owns absence, pause requests, rate, retries, save mark and bytes. |
| TickSample (tick_index, duration_ns, hash), WorkCounters (observer_visits, frame_encodes) | observe, count. K owns cursor and counts. Session measures ticks and computes requested hashes. |
| MAX_TIMING_SAMPLES, FrameTimingSample (frame_index, frame_ns, ticks_run, present_skipped, render_scale, memory_pressure, thermal_pressure) | HW_MAX_TIMING_SAMPLES, timing. K owns retention, indices and drops. Host supplies elapsed time. |
| FrameTimingLog, push, samples, len, is_empty, total_recorded, dropped, clear | timing with a clear flag and three ring slots. Rust exposes the typed VecDeque view. |
| observe, observe_work, seed_linear_observer_history, seed_restored_occupancy_fault | names, observe, count, report. K selects search and occupancy policies. Host owns the callback and shared counter cell. |
| with_tape_recorder, enable_tape_recorder, export_capsule | tape. K owns install, detach, export and reattach decisions. Replay owns History and capsule encoding. |
| frame_timing_log, frame_timing_log_mut | timing storage borrowed through the Rust log. |

## Running the checks

Each mode verifies the nine base files against the newest published
snapshot with `../../base/refresh.py` before joining K. The current copy
matches 006. Use a checkout that includes the base directory.

Run from this directory with the pinned Cargo toolchain, Python 3 and
`kmutate` on PATH. The build uses `LASER` and `LASER_LEAN_CHECK`. The full
check also uses `K_PIN`, `EXACT3_PIN`, `RUSTUP_TOOLCHAIN` and `RUST_TREE`.
The reference checkout needs its vendored resources and fixtures. If
`RUST_TREE` is unset, the full check and benchmark use `EXACT3_BASE`.
Cargo runs offline with the lockfile. The K-only run needs neither tree.

Set `CARGO_TARGET_DIR` and `LASER_CACHE_DIR` to keep the work in a chosen
scratch area. Otherwise the script creates a temporary target and keeps
the cache there. Output and disposable workspaces go under
`$CARGO_TARGET_DIR/hosted`. The driver leaves the tracked files untouched.
On macOS, `HOSTED_SDK` can select the SDK for Laser. In the absence of an
override or SDKROOT, the driver checks the installed Command Line Tools
receipt. Cargo retains its own SDK selection.

| Command | Scope |
|---|---|
| `./check.sh` | Rebuild the joined program, run parity and Lean, regenerate Rust answers, compare native traces, run the original tests, bypass controls, generated inputs and mutations. The new evidence goes to the scratch directory. See the [recorded run](evidence.json). |
| `./check.sh k` | Replay the committed compact vectors and private tests through optimized native code, sanitizer builds and Pilot. Verify with Lean and build the native library without Rust source. |
| `./check.sh mutations` | Exercise the seven source files with kmutate and run the fixed behavior changes. |
| `./check.sh bench` | Run the optimized timing-log workload and print samples. It uses a separate Cargo target. |

[modules](modules) gives the join order. The adapter build generates Rust
bindings, integer slot constants, topics and the timing limit from K. The
integration tree replaces the complete hosted source directory. Its test
files are byte-checked against the original after the tracing copies are
removed. Only the integrated scratch manifest selects the link script.
The original crate excludes wasm32 at its root.

## Boundaries and scope

The seven implementation files contain 1,074 lines of K. Separate scaffolding
comprises 1,568 lines of Rust in `oracle/adapter`, 1,250 lines of Rust harness
and benchmark, 754 lines of K tests and 732 lines of Python and shell
including the entry point. These counts exclude generated bindings, input
data and 24 verbatim dependency files. None of that scaffolding earns port
credit.

The native tests call all 52 generated bindings. A second run interrupts
each binding separately and requires the selected test to fail. The
generated differential checks cover one million inputs per operation for
saved objects, canonical values, hex pins, origin prefixes, save envelopes
and bundle digests. They also compare how the pin parser treats every
Unicode scalar around a valid digest. Nonfinite numeric inputs to the record writer produce
a refusal. NaN agreement is by class, with no successful numeric NaN
output in this suite. Other float results use exact bits, including the
sign of zero, or the original serialized bytes.

The Rust ABI requires a real Session, an InputQueue, a borrowed VecDeque
of typed timing samples, trait objects, a publication reader and a rendered
Frame. Rust stores those objects, translates tags, marshals Shape, maps
statuses to Refusal text, supplies backing buffers and dispatches external
operations. The K driver controls which effects run and how their results
change the world. The queue, session, shader decoder, GPU and replay
implementation remain separate dependencies. A successful run measures
this boundary on the native target. It does not demonstrate an all-K game.

For save capture K supplies the fixed wire bytes and four absolute payload
offsets. Rust copies the borrowed payloads into the requested output.
During load K consumes a window of at most 31 bytes for each section and
validates its extent against the 64-bit total before handing the section to
its owner. The world remains staged until all effects succeed. For records,
K appends declarations, orders them in one heapsort, merges duplicate
keys and owns sorted rows and offsets into loaned storage. It computes the space
needed after a poll and reclaims superseded spans. The adapter retains
the buffers and drops them with the owning world.

See [research.md](research.md) for coverage boundaries, timings and
recovered failures. The raw [timing pairs](oracle/baseline.txt) include an
identical repeated Rust run to measure noise. Performance is outside the
correctness gate.
