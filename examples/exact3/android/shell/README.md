# Android shell in Laser K

This partial port uses K for clock conversion, view projection, JNI
registration, input and post storage, and parts of the JVM, publication,
window and lifecycle paths. Five sources are complete. Twelve more
have K implementations with named host or Rust remainders. The [audit response](AUDIT-RESPONSE.md)
lists those boundaries. Android and Linux still need native verification.
[Coverage](coverage.csv) records each file's evidence. Names in the
table omit the K prefix `ash_`. Where a callback or object must
outlive a K call, the adapter retains it and lends K a slot or handle.

| Rust item including reexports | K interface and state owner |
| --- | --- |
| lib, android, boundary, post | Modules grouped below. lib reexports the carriers and entry points. |
| LaunchClock, start, wall_at, for_activity, boottime_ns, monotonic_ns | clock, negative, wall, nanos, clock_request. Each Activity owns an independent sampled offset. Host reads the requested clock. Debug displays the signed offset decoded from K’s low word and sign. |
| Insets, union, RawViewFacts, derive, ViewFacts | union, extent, derive. Caller lends four rectangles, dimensions and density. K validates and publishes pixels, density, points and safe area together. |
| INPUT_CAPACITY, Phase, PointerSample, points, strays_farther | points, farther, pointer, move_slot, plan, append, previous and spare. K owns quantization, admission, slot credit and order. contact_row, move_store and move_read maintain held contacts and both move banks. origin and excursion use AshAnchor. packet writes AshEvent into an immutable host pin. |
| KeySample, PadButtonSample, PadAxisSample, Input (Pointer, Key, PadButton, PadAxis, PadRemoved, Cancel, Focus) | press, held, key, pad, pointer, focus. K owns the key table, device masks and focus actions. dispatch, settle, record and cancel govern delivery through pinned payloads. |
| PadReservations (Default), count, devices, admit, remove | pad_path selects a leaf. pad_link manages occupancy and branch release, pad_next orders traversal and pad_words requests backing sizes. K books and releases control and device credit. Rust supplies sparse copy-on-write Arc pins. |
| MAX_POSTS, MAX_POST_BYTES, PostStatus (Accepted, Full, Oversized, Closed), PostInbox (Default, Clone), new, try_push, push, close, set_wake, take_batch, finish_batch, occupied | post, post_grow, return_stamp and inbox_io. Shared inbox owns queue order, 128 credits including in-flight items, 65536-byte bound, closure and wake requests. chunk and text_store advance an AshTransfer cursor and copy UTF-8 bytes. rehome orders wrapped growth. Rust allocates backing pages, reconstructs strings and calls wakes outside the lock. |
| MAX_PENDING_HAPTICS, HapticCue, HapticInbox (Default, Clone), new, with_notify, push_batch, drain_into, len, is_empty | haptic. K owns the 32-place FIFO and batch count. Host invokes notification after unlocking. |
| RecordSink, ShapeLineFn, RasterizeGlyphFn, OsTextCallbacks (shape_line, rasterize_glyph) | Host record, shape and raster requests. Java owns fonts, callbacks and byte arrays. |
| BoundaryEntry, BOUNDARY_ENTRIES, BOUNDARY_FINGERPRINT, register_surface_activity! | boundary_byte, route_byte, fingerprint and register. K owns the ordered four-field table and hash. Host performs JVM attachment, class lookup and registration. |
| LaunchStatus, ExtentRefusal (Negative, UnsupportedExtent, Projection), InsetRefusal (Negative, Projection), Surface, main, open, created, changed, destroyed, retains_handle, insets | launch, created, roles, destroy, report, resize, fallback, lookup, index, change, retain, insets, publication. surface and visit maintain AshSurface and select the next holder. K assigns holders and chooses report, refusal and publication actions. The host pins each WindowId and executes callbacks. |
| LIFECYCLE_CAPACITY, Lifecycle (Start, Stop, Pause, Resume, Destroy, WindowFocus, TrimMemory, Thermal), StampedLifecycle | enqueue, drain_edges, delivered, transition, delivery, reading and thermal_revision. AshInbox holds admission and reading state. AshFrame records focus and the first deferred save. K controls reservations, overflow and loss suppression. history, history_slot, deferred and focus_slot allocate and read the two prefixes. |
| WINDOW_WAIT_BOUND, WindowId (Eq, Ord, PartialEq, PartialOrd), WaitOutcome (Completed, TimedOut, UnknownWindow) | order, wait, wait_ns and latch. K assigns sequences. Rust supplies pointer identity and completion latches. Host samples deadlines and parks threads for at most one second. |
| Window, id, opened_at_ns, owner, end_requested, end_requested_at_ns, Drop | entry, end_all, reclaim, observe_end, releases, handoff, complete and drop. The host frame holds the opaque owner until detach. Release precedes completion. |
| ShellCrossing (Default), new, with_bound, split | exchange, begin_help, help, retry, candidate, offer and wait_ns. K controls retries and receipt publication. Rust executes CAS and pins snapshots and callback results. |
| MainHandle, open_window, update_facts, surface_destroyed, window_timeouts, lifecycle, input | entry, publish, update, wait, lifecycle, post_route, input_effect. K chooses slot transitions and post effects. background and writer_io order callback publication, unlock and wake. |
| FrameHandle, register_wake, drain, Drop, Batch (window, facts, lifecycle, lifecycle_overflow, inputs) | work, drain, delivered, frame, signal and teardown. K selects the transfer sequence and acknowledges actual credit. The host transfers pins and wakes consumers. |
| android::RawJavaVm, NativeWindow, LaunchStatus, Boot (game, files_dir, clock, report, posts, record, haptics, os_text), assets, Product::run, Product::claims_key, register | Host JNI and NDK bindings. One Boot per launch. Product owns application execution and key claims. K handles portable event decisions through event_key, motion, axis and axis_reply. android_load combines registration outcomes. event_loan controls NDK loan release. motion_reply accumulates history. world_post, world_event, haptics and world_limit gate transfers. close orders Activity shutdown. target, status, view_step, view_reason, notice, thermal_error and failed_frame direct callbacks and errors. Rust performs JVM and NDK operations. |

## Requests and storage

[schema.lsrk](schema.lsrk) defines seven shared records. The compiler
generates their Rust carriers. The driver deduplicates imports when
assembling one ABI and verifies that every directed edit changes the
selected replay. The host lends the arrays for the duration of each call. A fresh owner
starts with zeroed state. Fixed storage is per session. K retains no
address across calls. Variable tables use 32-bit lengths. A request for
additional pad storage leaves the old booking unchanged. The caller
grows the loan and retries. A trap discards the unpublished candidate.
The native entry points assume valid internal state supplied by their
owner. They are experimental and have no public untrusted-input ABI.

| State | Representation |
| --- | --- |
| Post and haptics | 136 u64 words for valid batches and 98 u32 words. A malformed oversize return can request more space before its debug panic. Each of 128 text slots lends at most 65,536 bytes per call. A returned oversized string can span loans. Rust pins wake and notification closures. |
| Pending lifecycle | 270 u64 words and a 265-word transfer buffer. Two indices address 64 pinned four-word stamps. AshInbox carries revision, presence, payload, closure and refused losses. A separate 193-word loan records deferred focus. |
| Windows | 34 u64 words, a seven-word transfer and up to four AshRelease pairs. Drop an owner before signaling its completion. |
| Keys, pad devices and pending moves | 193 i32 words, four u64 occupancy words per branch and up to 256 sorted u64 pairs after two header words per page, 131 u32 link words, 195 u64 contact words and 385 u64 move words. A batch lends at most 32 action codes. Two counters index the 64 settled pins. |
| Holder tokens | Sorted i64 loan with matching opaque slots. The low bit of lookup indicates presence. |
| Diagnostics and thermal | Two-word request state for each of the fd and retry protocols. sink orders signal masking, channel receive and write requests. pipe_access and proc_fd check flags and render the pinned path. Thermal doubles exercise registration and retry. Linux descriptor replies are simulated here. |

## Checks

From the crate directory, run `./check.sh` with RUST_TREE pointing to
the Exact3 checkout and JAVA_HOME pointing to a complete JDK 17 or newer.
Supply LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR,
EXACT3_PIN, K_PIN (or LASER_PIN) and RUSTUP_TOOLCHAIN through the
environment. Keep build directories outside the checkout. The gate
uses Python 3, Node, the native linker and locked offline Cargo.
Renewing the mutation sample also needs kmutate.
Linux also needs pkg-config and the ALSA runtime. When the system lacks
alsa.pc, the driver resolves the installed library and supplies local
link metadata in scratch.
The Darwin dependent needs Xcode and Metal. Before the Cargo builds,
the gate compiles and links a kernel with metal and metallib. A launcher
alone can pass xcrun --find. Set DEVELOPER_DIR to Xcode's Contents/Developer
directory to select an installation or set EXACT_METAL_TOOLCHAIN and
EXACT_METAL_SDK_MACOSX together to specify the tools and SDK. When
only Command Line Tools are selected and DEVELOPER_DIR is unset,
the driver looks up installed Xcode apps for the current process.
A successful run prints
the path of its evidence.json under CARGO_TARGET_DIR/ash-tmp. Review
the result before copying it into the checkout.

The native and WebAssembly builds check every vendored file against the
newest base snapshot in the checkout. The Rust comparison checks coverage
against physical newline counts at the pin. Generated payloads compare by bits. Inputs include both
zeros, both infinities, NaN and a subnormal. Earlier arithmetic vectors
accept any NaN payload for undefined projections and hypot. The libm reference and system hypot comparison are separate.

The default gate joins committed K sources, verifies with Lean,
reharvests and compares the Rust corpus, runs all replay groups on
three K builds and Node WebAssembly, injects the directed faults,
checks the mutation ledger and runs both Cargo suites. The scratch
overlay copies the reference, adds the generated ABI and library,
replaces selected bodies and compares all test files and the Rust module facade byte for byte before running the standard packages.
After a successful ABI return each binding records its first call
on that thread. The gate compares the stock and mixed test names,
rejects a stock-only run as a bypass, and checks the required binding
list separately from the build-time constant generator. A separate
public probe compares one million calls each to union, valid_extent
and derive through the actual adapters. It changes both directions of
the validity flags and each of the nine reply words, as well as union,
clock requests, launch offset, sign, wall time, nanoseconds and
registration. Thirteen single-entry controls run the adapter and then
substitute a stock answer. Each must fail its own result comparison.
A separate fixture compares timestamp and gamepad results, including panic
texts and subsequent state, with overflow checks and debug assertions
independently enabled and disabled.
The clock probe compares signed Debug output, wall times and equality
with Rust, including offsets outside the i64 range.
The input stream compares a million mixed queue operations and a million
distance decisions against the pinned module. The JNI harness executes
the original status and view-report bodies with deterministic host
replies. It compares one million calls each to changed, insets and
report_to, including the order of calls, failures and payloads.
Per-caller perturbations distinguish the two users of view_reason.
Three stock substitutions also verify that each JNI entry consumes its
reply. These probes supplement the real JVM tests.
The additional Darwin thermal run enables the
original mock manager tests and supplies Darwin clock reads. It does not certify Linux signal or fd behavior.

* `./check.sh k` verifies the native library and runs all three test arms
  and Node WebAssembly with RUST_TREE unset.
* `./check.sh audit` runs the same full gate. Both modes check the saved
  sample. `./check.sh sample` validates the ledger alone. Changes to
  the compiler pin, vendored files, schema, replay drivers, selected K,
  tests, vectors or ledger invalidate affected entries. Run
  `python3 oracle/audit.py` to renew stale modules in scratch. Review
  each survivor, then copy mutations.tsv and prior-sweep.json together
  from the printed directory to oracle/. The driver caps each module
  at 40 faults with two jobs. A selected WebAssembly replay runs first.
  Every survivor must also pass all three native builds. The
  declaration-only schema has no mutation sites.
* `./check.sh public` compares direct union calls, clock formatting, overflow and
  paged device reservations with Rust, including large descending runs.
* `./check.sh replay` uses committed vectors without Rust sources.
  An optional module name restricts fault runs to relevant groups.
* `./check.sh capture` prints the scratch directory containing fresh Rust vectors.
* `./check.sh integrate` runs the public probe and the stock and mixed suites.
* `./check.sh bench` prints paired raw launch-clock samples.
  Compare the [initial baseline](oracle/bench.csv) and [audit samples](oracle/bench-r3.csv).
* `./check.sh generated` compares one million cases per input path
  and runs the debug and release batch misuse checks.

Scaffolding includes 2,487 lines of Rust oracle and benchmark code,
1,884 lines of drivers and private K checks, 1,681 lines of handwritten
Rust adapters and 1,191 lines of overlay construction. These counts
exclude vectors, ledgers, generated bindings, copied dependencies and
the 2,055 local K implementation lines. The Rust tests stay at the pin.
See [research](research.md) for coverage gaps and observed failures.
