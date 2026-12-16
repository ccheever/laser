# Native game host

This is an experimental port. The table specifies the target interface.
Only entries supported by [coverage.csv](coverage.csv) are implemented.
An unimplemented operation and its state remain with the named Rust owner.
A K name ending in an underscore is a family. Append the Rust member
name to obtain the planned entry. Record fields and variant names are
listed beside their Rust types in declaration order. They travel as
fixed-width values, tags and borrowed spans. Foreign values are handles,
valid until their owner consumes or releases them.

| Rust surface | K representation or operation | Owner and publication |
|---|---|---|
| held, metal, reload, vulkan | gn_held_, gn_metal_, gn_reload_, gn_vulkan_ | Module namespaces |
| Bindings, Clock, Reader, Renderer, Session, Held | game/input and game/session interfaces | Session owns the simulation, reads and rendering. Input owns the bindings. |
| Seed | gn_seed | Debug fault tag on command. See list below. |
| Options (title, start, bindings, size) | GnOptions | Launcher lends UTF-8 title and owns start until launch |
| Command (held, ticks, input, screenshot, report, frames, hash, save, load, size, scale, seconds, offscreen, window, seed, reload_stdio, capture_at), parse | gn_command_ | Parser publishes options and ordered ticks only after validation |
| run, run_with, run_with_overlay, run_overlay, spawn, spawn_with | gn_launch_ | Launcher consumes options and requests one thread. Window joins it. |
| Run (Live, Held), Start (new, clone, pictures, shaders, seed, producers, consumer, surface, store, store_default, args, session), default_store | gn_start_, gn_default_store | Start owns configuration and factory handles. Session publishes after registration. Host reads environment and calls game code. |
| DirectorySeed (CleanupUnlocked, ParentFlushFailsOnce, RelativeUnresolved, SkipParentFlush, SkipMissingDropFlush, WriteInPlace, DoneAtWrite, DirectoryOpenFails, DirectoryOpenFailureReturned, FullAt) | GnDirectorySeed | Store selects fault point |
| DirectoryStore (open, open_seeded, open_through, directory, stopping, seeded, steps, take_steps, put_through, put, get, drop, names) | gn_store_ | Store owns lock, temp and step log. Rename commits. Host performs filesystem requests. |
| held::Line (Event, Args, Draw), script | gn_script | Parser owns tick order, argument bytes and first refusal |
| held::Drawn (frames, picture, report, render_workload, hash, sound), digest | GnDrawn, gn_frame_hash | Held run accumulates captures from successful frames |
| held::RenderWorkload (render_passes, draws, direct_indices, direct_vertices, indirect_draws) | gn_work_ | Capture counts commands, with two limbs per direct count |
| held::FrameMetrics (mean_luma, p5, p50, p95, p99, clipped_pct, left_mean_luma, right_mean_luma), frame_metrics | gn_metrics | K owns histogram and totals, writes eight float bit patterns on success |
| held::run, run_with, run_on, run_on_with, json, png, write, write_seeded | gn_held_ | Held driver owns script cursor, output order and image buffers, host executes I/O |
| reload::run_stdio_io | gn_reload_ | Controller owns protocol state and line limit. Host reads and writes streams. |
| VIEW, Capture (Lock, Motion, Wheel), Event (Key, Button, Pointer, Captured, PointerLock, Motion, Wheel, WheelPixels, Size, Focus, Pad, Rebind, Visible, Period, Redraw, Suspend, Message, Serve, Close) | GN_VIEW, GnCapture, GnEvent | Window queues events and transfers to world at admission |
| Timed (start, read, presented, encode, ticks, phase), Summary (times, period, first, frames, ticks, turns, idle, resting, display), Note (PointerWanted, Surface, Closed, Stopped, Renew, Retired) | GnTimed, GnSummary, GnNote | World publishes terminal result once, window retires surfaces |
| Time (now, wait), Got, Next (Wait, Frame, Sleep, Stop) | gn_time_, GnGot, GnNext | World owns deadlines, host waits and reports elapsed time |
| Consume (take, volume, suspend, finish, wake_by), Consumer, Surface (record), Wake (new, wake) | gn_consume_, gn_surface_, gn_wake_ | World owns readers, consumer and surface producers. Wake holds a weak sender. |
| World (session, display, timing, frames, seed), shaders, new, persist, volume, forget, seeded, sim, reader, consume, finish, turned, read, held, apply, resume_live, follow, draw, arrive, turn, run, run_by | gn_world_ | World thread owns acquired texture, repaint debt, summary and recovery until release |
| Display (show, show_for, ready, set_visible, resize, paced, acquire, release, configured, describe, compiles_source, register_shaders), Shown (Done, Again, Lost) | gn_display_, GnShown | Display owns submission and readback until complete |
| Surfaces (made, retired), Shared, shared, Renewal (ask, surfaces, seed), hold, Handed, take | gn_renewal_ | Window makes and retires surfaces. Unclaimed handoff returns to retirement. |
| Presented (Shown, Again, Lost, Device), DefaultScreen, DefaultSurface | GnPresented, gn_backend | Feature and platform select opaque device and surface types |
| Screen (Surface, submit_for, presented, acquire, release, paces, read_window, renewal_due, renew, take_window, restore, set_visible, resize, describe, register_shaders) | gn_screen_ | Executor owns platform handles and performs each requested GPU effect |
| Executor (Screen, Windows, windows, surface, for_window, offscreen), Wgpu | gn_executor_ | Main thread owns windows and creates surface. Device lives on world thread. |
| Gpu (seed), offscreen, for_window, lose_physically, window, device, screen, metal, metal_window | gn_gpu_ | GPU owns device, configuration generation and loss retries |
| Overlay (attach, resize, record, detach, captures_keyboard), Side (seed), new, window, forward, moved, button, focus, suspend, close, renewed, note | gn_overlay_, gn_side_ | Window side owns contact, physical controls, cursor grab and join handle |
| metal::MetalDevice, WindowLayer, Metal, run, run_with_overlay, admit, MetalScreen (new, device, device_mut, layer, simulate_loss) | gn_metal_ | Platform owns Metal objects. Screen tracks attachment and pacing. |
| vulkan::Vulkan, VulkanWith, Manifest (register), BuildManifest, run, run_with_overlay, VulkanScreen (simulate_loss) | gn_vulkan_ | Platform owns Vulkan objects. Screen tracks loss window and pending replies. |
| MetalScreen and VulkanScreen Device (capabilities, generation, compiles_source, submit, poll) | gn_device_ | Device owns command completion and generation |

The Seed variants in declaration order are
WallPhase, TargetInPoints, ScreenshotFlipped, AlwaysDraws, StampLate, FocusKeepsHeld,
PointerInPixels, ResizeIgnoresScale, RebuildSkipped, PanicKeepsTicking, LoadStartsOver,
PresentAssumed, CoveredDraws, IdentityDropped, LoadAnyIdentity, CapsTheSum,
ReadsGoBack, PausedEndsQuietly, PointerBeforeSize, PointerRoundsAway, FocusKeepsButtons,
HoverDropped, IgnoresDisconnect, NoJoin, RecoveryGivesUp, PacedByTicks, TakeBeforeCheck,
PollsAtRest, ContactKeepsPress, ResumeUnchecked, StaleOutcome, ReadbackDone, RenewsUnasked,
RenewalFailureKept, RetiredKept, QueuedKept, ConstructionDrops, ClosesEarly, WaitsAfterEncode,
BlitTransposed, HoldKept, OutcomeDropped, TicksTwice, TicksSkipped, HeldSkipsReady,
InputDropped, MailboxUnpaced, AcquireLossStops, StaleAcquire, RestsOwed, QueueAlways,
HeldMakesTwice, UnstatedTakesInput, PadsNotWritten, DecodesItself, DigestUnchecked, ShowsArriving,
DrawsArriving, LayersNotReplayed, LoadsBare, OpensAtCopy, RebuildLeavesGateOpen,
and the test-only DropRightRelease, SkipBatchDemand and ForgetContact.


## Implementation boundary

The table above is the design inventory. The implemented entry points
are in the files listed in [coverage.csv](coverage.csv). The following
table identifies the actual state owners in the mixed build.

| Operations | What crosses the boundary |
| --- | --- |
| command, script, names, reload | K retains parser state between tokens or lines, withholds publication on refusal, and emits tags, bit patterns, byte spans and ordered target ticks. Rust retains owned OS paths and strings and constructs typed events. The reload operator chooses held and staged refusals in K. Session calls and response formatting are still Rust. |
| pacing, turn, events | The K deadline is a duration pair. A turn is an ordered sequence of requests to the display, session, clock and consumers. The carrier retains actual device objects, forwards their replies, and retains opaque payloads. GnCounts accumulates the completed turns and frame samples. K chooses resize, input, suspend, wake, acquisition and visibility effects. The event receiver, panic boundary and threads stay in Rust. |
| pointer, display, screen | K decides cursor requests, capture ownership, button transitions, pixel comparison, recovery retries, surface timing, adapter admission and drawable acquisition. K directs release through the same protocol during unwinding and controls the order of focus, resume and capture. The host holds the OS grab and layer handles, submits work and reports OS or GPU failures. |
| metrics, png, envelope, capture | K owns the histogram, byte layout, checksums, span counts, script advancement and draw retries. The carrier lends storage and retains frame objects. K groups report entries and orders colour counts. Rust retains outer formatting, game frame encoding, file handles and consumer calls. |
| publication | K hashes the length-prefixed frame, selects the owner spelling, number text, entry limit, visibility and output operations. Rust holds the session and receives the operations, assembles the outer JSON and formats the hash line. |
| writer, store | K chooses directory and lock operations, cleanup, ordering, failure precedence, temporary writes and publication. The shim owns the PathBuf, File and directory iterator handles, the log and the list of strings. K requests the next directory entry, the two strings to compare and each swap of its in-place heap sort. The caller drops file handles on return. |
| restore, shelf | K requests game creation and restore operations, chooses recovery and builds the origin bytes from encoded arguments and facts. The host owns the typed configuration, producer functions and session, and performs file reads. |
| atlas, examples | K builds pixels and initial parameters, selects timeout and verification policy, plans texture retirement, orders keys and validates a digest. The host owns fixture types, the actual event loop, drawing and platform registration. See the example entry points below. |
| ledger, keys, actions | GnDemand tracks the last published pointer request. GnKeys manages a packed byte store of unique pressed codes and the cursor used for replay. K advances the input batch and parses and emits action lists. Rust transports event payloads and owns the OS channel. |
| groups, timing | K sorts GnGroup spans, resolves duplicate producer and part keys by ordinal, tallies the palette and ranks duration bit patterns. The caller supplies buffers. Rust collects durations and writes the outer text. |
| transaction, malformed, assets | GnReplace tracks request and attempt. K builds temporary names and renders stored-data and asset diagnostics. Rust supplies paths, game factories and Session. |
| choice, notices, submission, refusal | K selects and formats display diagnostics, handles stale submissions and emits the archive name. Driver strings, GPU commands and the device remain in Rust. |
| polling, finish | K picks the prefix for device loss, marks discarded replies and selects the shutdown result. Rust holds the reply values and winit applications. The Linux path is isolated here. |
| stages, animation, preview | K chooses draw and resize stages, advances the animation and owns sheet selection, target index and extent in GnPreview. Rendering, simulation and event dispatch stay in Rust. |

The handwritten overlay is intentionally limited to selected bodies.
An unchanged Rust routine can call an adapted routine. This does not
make its own work a K implementation. In particular, a platform check
in a launcher proves little about the game it launches. None of the
dependent game and GPU crates is claimed here.

### Example entry points

| Rust item | K entry and ownership |
| --- | --- |
| support/bundle read, beside | gn_bundle requests a path or read and selects the result. gn_bundle_error writes the diagnostic from the displayed native path and OS error. The host lends the output buffer and passes the file byte handle through. |
| support/wharf_keys bindings, SIZE | gn_wharf_key publishes player, action and key bytes and the failure message. GN_WHARF_WIDTH and GN_WHARF_HEIGHT supply the Rust compile-time constant. Bindings owns the external input mapping. |
| drift, lantern-field, wharf main and producers | gn_fixture publishes the title and start arguments. gn_register orders typed registration. gn_fixture_next issues the start and run requests. External Game, Renderer, Start and Bindings values stay opaque in the carrier. |
| support/drift_baked and support/wharf_baked main | gn_fixture_next additionally requests the bundle by name, admission where required, transfer of bytes and handling of read or admission failure. |
| drift-metal, drift-vulkan, wharf-metal, wharf-vulkan main | gn_gate requests dispatch or writes the unavailable-platform message. The host only links the screen for its OS. gn_admit_bundle checks the Metal key prefix and manifest. gn_wharf_vulkan_pin lends the validated digest to the Linux device registration call. |
| live-atlas main | gn_gate checks platform support. gn_editor requests the shader file, decides whether to advance the argument iterator, selects the check mode and emits the missing-bundle error. The separate editor itself remains mixed. |

The adapter installs bodies only inside its temporary tree. Example
traces in evidence.json include eight Cargo binaries, each launched
without a shader bundle. The editor therefore tests a refusal without
opening a window. Drift and Wharf each run again with a directory at
the expected shader path. On macOS the Wharf launcher also receives
a zero-row key table and an untrusted manifest. The check requires
the diagnostic and the corresponding K call for each refusal.

## Checks

Use a checkout of the Rust reference at the Exact3 pin, with its pinned
Rust toolchain, LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR,
K_PIN, EXACT3_PIN and RUST_TREE set. RUST_TREE points at the parent of
game. Put the target and compiler cache outside the checkout. On macOS
use a developer directory with a working Metal compiler.
No install or toolchain download is part of this check.

- `./check.sh` verifies and builds native and wasm32, regenerates Rust
  answers and compares them to the committed text, runs native stress,
  replays with all three arms, seeds individual faults and links the
  pinned crate. It then runs the native, native-sound and guide Rust tests
  through a private overlay. Fresh evidence.json and cases.tsv live in
  `$CARGO_TARGET_DIR/game-native/`. Cargo runs offline
  with the lockfile. In the private workspace only the native package's
  test profile uses opt-level 0 and debug 0. Assertions, overflow checks
  and dependency profiles are unchanged. Tests run serially within
  each package. All three logs stay in CARGO_TARGET_DIR. The runner
  returns failure if any package fails, including native-sound. A
  nonzero exit also triggers a stock run and a comparison of the
  failed test names. Use GN_TEST_JOBS=1 to run seeded faults serially.
- `./check.sh record` regenerates text vectors in the same output
  directory and compares them with the committed snapshots. The
  runner never refreshes tracked files. After reviewing fresh results,
  the recorded evidence and case table can be copied into this crate.
- [Runtime scope](oracle/scope.tsv) lists the entry points required
  for every integrated source or example. The result for
  native and the guide determines eligibility for those rows. The
  guide must reach gn_capture inside its end-to-end test. The full
  reload transaction must call both gn_action and gn_action_text. See
  [observed entries](oracle/cases.tsv) for each named thread.
  oracle/children.py reruns individual tests with their own trace
  directory to separate subprocess and worker calls. The audit checks
  every named test in each replayed file. A call proves entry only,
  leaving the ownership limits in coverage.csv in force.
- `./check.sh replay script store` selects committed vector groups.
  Omit the names for all groups. This requires no Rust source.
  The main replay checks the version 2 JSON report against every test
  name in the generated file. An entry error or invalidation fails the
  check even if the reported failure count is zero.
- `./check.sh build` verifies and builds the joined library. This mode needs
  neither RUST_TREE nor EXACT3_BASE and does not invoke rustc. `./check.sh isolated` also
  regenerates the private and portable Rust oracles and runs mutations.
- `./check.sh bench` prints paired samples for one hundred 256 by 128
  images per batch. The [latest samples](oracle/bench_refresh.csv)
  follow output equality checks. The [update 5 samples](oracle/bench_update5.csv)
  and [update 4 samples](oracle/bench.csv) remain available.
- `./oracle/mutate.sh FILE_STEM` samples additional faults. FAULTS controls
  the count per file. The [pin ledger](oracle/mutation-pins.tsv) attributes each sample.
  Overlapping rollouts are marked explicitly. The check never credits a
  cached sweep as a fresh run. To reproduce an audit preparation key, use the archive of
  fdcbffccfa and run
  `python3 -B oracle/sample_keys.py metrics`. The hash covers the
  compiler, implementation, vectors, replay program, driver and
  every vendored K file.

The driver compiles a second, faulty set of bindings with an immediate
default return in every K wrapper. The same audit requires a trace
after a successful K call. It rejects this build and checks that each
required entry would be missed if suppressed individually. A separate
compiled control changes the K return in each generated binding in
turn and verifies that the caller observes the change. It then restores
the original answer after calling K and requires the substitution to
be detected. The in-place entry uses a changed byte. These controls
exercise result propagation at the ABI. Host behavior is measured by
the unmodified package tests, trace requirements and comparisons.
The generated
Rust comparisons take str inputs where Rust takes str. The name and
envelope byte decoders also receive invalid bytes. Comparisons preserve
the sign of zero. NaNs are classified as non-finite where the grammar
rejects them. Generated wheel and percentile comparisons use NaN class
and compare every non-NaN by bits, including signed zero. The focused K
regression also checks the integer path for a specific NaN payload.
The Atlas tick probe varies overflow checks and debug assertions
independently and compares state after a caught panic.

Generated bindings, static archives and patched sources are build
outputs. Handwritten scaffolding excludes generated source, fixtures,
vendored K and ported code. Physical counts are listed below.

| Scaffolding | Lines |
| --- | ---: |
| Rust oracle and benchmark | 1,591 |
| Python runner and oracle | 1,452 |
| Private K tests | 891 |
| Rust adapter | 1,245 |
| Python adapter including inline Rust | 487 |
| Shell runners | 25 |
