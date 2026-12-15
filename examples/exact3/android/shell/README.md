# Android shell in Laser K

This experimental port keeps the reference intact. The table defines the
interface first. [Coverage](coverage.csv) is authoritative for implemented
parts. Planned interfaces confer no credit. K names below omit the
`ash_` prefix. Host requests return to the same session with a completion.
Only the owner publishes a successful transition. An unexpected trap
discards unpublished work. Handles refer to opaque host resources.

| Rust item including reexports | K interface and state owner |
| --- | --- |
| lib, android, boundary, post | Modules grouped below. lib reexports the carriers and entry points. |
| LaunchClock, start, wall_at, for_activity, boottime_ns, monotonic_ns | clock, wall, nanos, clock_request. Each Activity owns an independent sampled offset. Host reads the requested clock. |
| Insets, union, RawViewFacts, derive, ViewFacts | union, extent, derive. Caller lends four rectangles, dimensions and density. K validates and publishes pixels, density, points and safe area together. |
| INPUT_CAPACITY, Phase, PointerSample, points, strays_farther | points, farther, move_slot. K owns the 64 places, quantization, anchors and pending moves by contact. |
| KeySample, PadButtonSample, PadAxisSample, Input (Pointer, Key, PadButton, PadAxis, PadRemoved, Cancel, Focus) | key, pad, pointer, focus. Session owns held keys, per-device controls, reservations, pending releases and stamped FIFO. |
| PadReservations (Default), count, devices, admit, remove | pad_admit, pad_remove, sorted device and mask slots. K books and releases control and device credit. |
| MAX_POSTS, MAX_POST_BYTES, PostStatus (Accepted, Full, Oversized, Closed), PostInbox (Default, Clone), new, try_push, push, close, set_wake, take_batch, finish_batch, occupied | post. Shared inbox owns queue order, 128 credits including in-flight items, 65536-byte bound, closure and wake requests. Host holds validated Box<str> payloads and calls wakes outside the lock. |
| MAX_PENDING_HAPTICS, HapticCue, HapticInbox (Default, Clone), new, with_notify, push_batch, drain_into, len, is_empty | haptic. K owns the 32-place FIFO and batch count. Host invokes notification after unlocking. |
| RecordSink, ShapeLineFn, RasterizeGlyphFn, OsTextCallbacks (shape_line, rasterize_glyph) | Host record, shape and raster requests. Java owns fonts, callbacks and byte arrays. |
| BoundaryEntry, BOUNDARY_ENTRIES, BOUNDARY_FINGERPRINT, register_surface_activity! | boundary, fingerprint. K owns the ordered four-field table and hash. Host performs JVM attachment, class lookup and registration. |
| LaunchStatus, ExtentRefusal (Negative, UnsupportedExtent, Projection), InsetRefusal (Negative, Projection), Surface, main, open, created, changed, destroyed, retains_handle, insets | surface, change, retain, insets. Surface owns holder tokens, outstanding report, staged and live IDs, extent history and insets. Host owns actual callbacks and windows. |
| LIFECYCLE_CAPACITY, Lifecycle (Start, Stop, Pause, Resume, Destroy, WindowFocus, TrimMemory, Thermal), StampedLifecycle | lifecycle, apply. Session owns dual timestamps, 64 reservations, overflow, deferred focus, thermal revision and loss suppression. |
| WINDOW_WAIT_BOUND, WindowId (Eq, Ord, PartialEq, PartialOrd), WaitOutcome (Completed, TimedOut, UnknownWindow) | window_order, wait. Session assigns identity and sequence. Host samples deadlines and parks threads for at most one second. |
| Window, id, opened_at_ns, owner, end_requested, end_requested_at_ns, Drop | window. Frame holds the opaque owner until detach. Release precedes completion. |
| ShellCrossing (Default), new, with_bound, split | crossing. Each instance owns its snapshots, offers, receipts and timeout counter. Host provides atomic exchange and wake primitives. |
| MainHandle, open_window, update_facts, surface_destroyed, window_timeouts, lifecycle, input | admit_window, update, wait, lifecycle, input. Main publishes validated transitions. Background writers serialize thermal changes. |
| FrameHandle, register_wake, drain, Drop, Batch (window, facts, lifecycle, lifecycle_overflow, inputs) | drain. Frame claims a prefix and acknowledges credit once. Host delivers owners, callback and thread effects. |
| android::RawJavaVm, NativeWindow, LaunchStatus, Boot (game, files_dir, clock, report, posts, record, haptics, os_text), assets, Product::run, Product::claims_key, register | Host JNI and NDK bindings. One Boot per launch. Product owns application execution and key claims. K receives status and event completions. |

## Checks

Run `./check.sh` with RUST_TREE pointing to the Exact3 pin, LASER,
LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR, EXACT3_PIN and
LASER_PIN set. Run `./check.sh bench` for launch-clock translation
on identical precomputed samples. Compare paired elapsed nanoseconds
and working storage, with no shipping performance claim.

The initial clock slice has 211 lines of oracle and check scaffolding
excluding vectors and timing data, and zero Rust adapter lines.
