# Android shell in Laser K

This experimental port has two complete source rows, clock arithmetic
and view projection. The full crate remains mixed. Rust still owns
concurrent publication, shared lifetimes and platform entry points.
[Coverage](coverage.csv) records each file's evidence. Names in the
table omit the K prefix `ash_`. Where a callback or object must
outlive a K call, the adapter retains it and lends K a slot or handle.

| Rust item including reexports | K interface and state owner |
| --- | --- |
| lib, android, boundary, post | Modules grouped below. lib reexports the carriers and entry points. |
| LaunchClock, start, wall_at, for_activity, boottime_ns, monotonic_ns | clock, negative, wall, nanos, clock_request. Each Activity owns an independent sampled offset. Host reads the requested clock. |
| Insets, union, RawViewFacts, derive, ViewFacts | union, extent, derive. Caller lends four rectangles, dimensions and density. K validates and publishes pixels, density, points and safe area together. |
| INPUT_CAPACITY, Phase, PointerSample, points, strays_farther | points, farther, pointer, move_slot, plan, append, previous and spare. K owns quantization, admission, slot credit and order. Rust holds samples, anchors and the settled input prefix. |
| KeySample, PadButtonSample, PadAxisSample, Input (Pointer, Key, PadButton, PadAxis, PadRemoved, Cancel, Focus) | press, held, key, pad, pointer, focus. K owns the key table, device masks and focus actions. Rust iterates payloads and stores the persistent FIFO. |
| PadReservations (Default), count, devices, admit, remove | pad with operations for button, axis and removal. Sorted device and mask slots. K books and releases control and device credit. |
| MAX_POSTS, MAX_POST_BYTES, PostStatus (Accepted, Full, Oversized, Closed), PostInbox (Default, Clone), new, try_push, push, close, set_wake, take_batch, finish_batch, occupied | post. Shared inbox owns queue order, 128 credits including in-flight items, 65536-byte bound, closure and wake requests. Host holds validated Box<str> payloads and calls wakes outside the lock. |
| MAX_PENDING_HAPTICS, HapticCue, HapticInbox (Default, Clone), new, with_notify, push_batch, drain_into, len, is_empty | haptic. K owns the 32-place FIFO and batch count. Host invokes notification after unlocking. |
| RecordSink, ShapeLineFn, RasterizeGlyphFn, OsTextCallbacks (shape_line, rasterize_glyph) | Host record, shape and raster requests. Java owns fonts, callbacks and byte arrays. |
| BoundaryEntry, BOUNDARY_ENTRIES, BOUNDARY_FINGERPRINT, register_surface_activity! | boundary_byte, fingerprint. K owns the ordered four-field table and hash. Host performs JVM attachment, class lookup and registration. |
| LaunchStatus, ExtentRefusal (Negative, UnsupportedExtent, Projection), InsetRefusal (Negative, Projection), Surface, main, open, created, changed, destroyed, retains_handle, insets | lookup, index, change, retain, insets, publication. K selects token positions, validates fields and interprets publication. Rust holds WindowId slots, extent history, reports, callbacks and staged and live handles. |
| LIFECYCLE_CAPACITY, Lifecycle (Start, Stop, Pause, Resume, Destroy, WindowFocus, TrimMemory, Thermal), StampedLifecycle | lifecycle, take_lifecycle, delivered, apply, save, thermal_revision. K holds dual stamps, reservations, overflow and loss suppression. Rust owns the applied prefix and deferred handoff. |
| WINDOW_WAIT_BOUND, WindowId (Eq, Ord, PartialEq, PartialOrd), WaitOutcome (Completed, TimedOut, UnknownWindow) | order, wait, wait_ns. K assigns sequences. Rust supplies pointer identity and completion latches. Host samples deadlines and parks threads for at most one second. |
| Window, id, opened_at_ns, owner, end_requested, end_requested_at_ns, Drop | entry, end_all, complete. The host frame holds the opaque owner until detach. Release precedes completion. |
| ShellCrossing (Default), new, with_bound, split | exchange, help, wait_ns. K interprets exchange outcomes. Rust owns snapshots, offers, receipts, counters and helper closures. |
| MainHandle, open_window, update_facts, surface_destroyed, window_timeouts, lifecycle, input | entry, publish, update, wait, lifecycle, input_effect. K chooses slot transitions and post effects. Rust coordinates writers and delivery. |
| FrameHandle, register_wake, drain, Drop, Batch (window, facts, lifecycle, lifecycle_overflow, inputs) | work, drain, delivered. K emits a window handoff and acknowledges lifecycle credit. Rust claims prefixes, delivers opaque owners and invokes callbacks. |
| android::RawJavaVm, NativeWindow, LaunchStatus, Boot (game, files_dir, clock, report, posts, record, haptics, os_text), assets, Product::run, Product::claims_key, register | Host JNI and NDK bindings. One Boot per launch. Product owns application execution and key claims. K handles portable event decisions through event_key, motion, axis and axis_reply. Android registration remains Rust. |

## Requests and storage

The host lends the arrays for the duration of each call. A fresh owner
starts with zeroed state. Fixed storage is per session. K retains no
address across calls. Variable tables use 32-bit lengths. A request for
additional pad storage leaves the old booking unchanged. The caller
grows the loan and retries. A trap discards the unpublished candidate.
The native entry points assume valid internal state supplied by their
owner. They are experimental and have no public untrusted-input ABI.

| State | Representation |
| --- | --- |
| Post and haptics | 136 u64 words and 98 u32 words. Opaque text and wake slots remain host objects. |
| Pending lifecycle | 270 u64 words and a 265-word transfer buffer. Rust preserves shared applied records. |
| Windows | 34 u64 words and a seven-word transfer. Drop an owner before signaling its completion. |
| Keys, pad devices and pending moves | 193 i32 words, sorted u64 pairs after two header words, 131 u32 link words. A batch lends at most 32 action codes. |
| Holder tokens | Sorted i64 loan with matching opaque slots. The low bit of lookup indicates presence. |
| Diagnostics and thermal | Two-word request state for each of the fd and retry protocols. Only simulated completions on this host. |

## Checks

Run `./check.sh` after sourcing the lane environment. Outside the
lane, set RUST_TREE, LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR, EXACT3_PIN, LASER_PIN and the pinned Rust toolchain.
Cargo uses the game workspace offline and locked. A full JDK 17 or
newer is required for the JVM fixtures. The script uses JAVA_HOME or
an installed Gradle JDK on macOS. It uses the Apple linker for native
Laser builds on Darwin.

The default gate joins committed K sources, verifies with Lean,
reharvests and compares the Rust corpus, runs all replay groups on
three K builds and Node WebAssembly, checks the sampled fault ledger,
injects the directed faults and runs both Cargo suites. The scratch
overlay copies the reference, adds the generated ABI and library,
replaces selected bodies and compares the test files byte for byte.
A first-call marker in each generated wrapper records runtime use per
package in evidence.json. It excludes the build-time table generator.

* `./check.sh audit` also refreshes the sampled ledger with kmutate on
  each local implementation file. The sample is capped per file.
* `./check.sh replay` uses committed vectors without Rust sources.
  An optional module name restricts fault runs to relevant groups.
* `./check.sh capture` deliberately replaces the corpus from stock Rust.
* `./check.sh integrate` runs the mixed suites alone.
* `./check.sh bench` prints paired raw launch-clock samples.
  [Recorded samples](oracle/bench.csv) are the initial baseline.

Scaffolding includes 1,006 lines of Rust oracle and benchmark code,
542 lines of drivers and private K checks, 873 lines of handwritten
Rust adapters and 283 lines of overlay construction. These counts
exclude vectors, ledgers, generated bindings, copied dependencies and
the 959 local K implementation lines. The Rust tests stay at the pin.
See [research](research.md) for coverage gaps and observed failures.
