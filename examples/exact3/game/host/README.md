# exact-game-host in portable K

Experimental port of Exact3 fa6a2bcc0. The reference stays in rust/game/host.
Use the joined K module for record signatures. Names below omit the common
`gh_` function or `Gh` type prefix. The test runner requires `test_gh_`.
Five portable source files are complete. Three are partial. The audio constants reach rung 2.
The OS text interface stays with the platform. All nine Rust test files are replayed. See
[coverage.csv](coverage.csv), [evidence.json](evidence.json) and
[AUDIT-RESPONSE.md](AUDIT-RESPONSE.md).

The latest run used Laser K `3214567e49a7c269f30b969994aa3e2fde1541a2`
and `rustc 1.100.1 (20ddd0171 2026-11-25)`. For floating-point outputs
the comparison accepts any NaN when Rust also gives NaN. It compares all
other values bit for bit, including the sign of zero.

| Rust public surface | K counterpart and owner |
| --- | --- |
| HostTime, WallTime, FrameClock (began, target, period) | Rust types. K placement consumes u64 monotonic nanoseconds. |
| Level (Nominal, Fair, Serious, Critical), Next (Frame, Sleep(HostTime), Rest) | Rust enums. K consumes pressure arguments 0..3. The frame producer decides Next. |
| Refusal, Failed (inputs, why), From<Refusal> | refusal writes UTF-8 detail. Run returns committed counts and failed_counts supplies zero on preflight failure. Retire the mount on terminal failure. |
| FrameAnswer (next, inputs, occupancy, picture, max_hz), RecordAnswer (sequence, refused) | Rust frame and timing state, handle and refusal list. Host owns actual display, stamps and HUD replacement. Zero sequence means unchanged. |
| Event, Format, Frame, Handle, Reply, Texture reexports | Rust reexports. K uses format codes 0 and 2, capability masks and opaque identities. Executor owns GPU resources. |
| RegisterBundle, World<E> (shaders, view, admit, frame, record, state, pressure, replies, save) | Rust trait, callback and test world. The adapter forwards their calls into ported modules. One frame thread owns each mount. Register and submit are external effects. |
| Made<E> (Ready/world, SetAside/fresh/why, occupancy), Make<E>, Registered<E> (surface, make) | Rust constructors and registry. K supplies queue occupancy. Host quarantines original envelope before publishing a fresh world. |
| Origin (Device, Wake, Tool, App), read | origin returns rank 0..3 and a body offset. origin_part handles UTF-8 spans and returns rank 5 for continuation. |
| rgba_readback | rgba_readback edits only whole supported pixels in the caller's buffer. |
| Placement (offset, clamped), place | place returns zero for no tick, low byte for offset and bit 8 for clamp. |
| MAX_INPUTS, MAX_INPUTS_WITH_LOSS, MAX_POST_BYTES | GH_ constants. Queue owns 64 ordinary entries, a reserved loss slot and 65536 bytes. |
| Input<E> (Device/at/event, Post/at/text, Focus/at/focused), Message<E> (Device/event/released, Post, Focus) | tagged entries with stamp, inline device data or focus and owned post range. |
| Counts (admitted, clamped), Occupancy (entries, post_bytes) | live counts and total reserved slots/bytes kept separately. |
| InputQueue<E>, default, occupancy, is_empty, admit, admit_released, release_devices | zeroed queue, occupancy, is_empty, admit, admit_released and release_device. Validate before taking credit. Physical classification belongs to the event provider. |
| snapshot, restore | queue orders live suffix, encodes posts and focus, validates complete snapshot before publishing carried prefix. |
| run, run_until | begin, batch, peek, finish_tick and finish_run. Commit counts after each successful callback, release prefix on stop or completion. Poison on failure. |
| MAX_RECORD_BYTES, BoundedText, default, Write::write_str, Record<S>, default, whole, write | GH_MAX_RECORD_BYTES, stage, write_str, record, whole, changed and write. Commit output and sequence together. K combines field_key and changed in write_plan and owns invalidation in whole. Rust retains generic S, calls PartialEq and the writer, and drops S. |
| ViewFacts (points, scale, safe), pixels | View and pixels. Preserve all logical points and insets. |
| RenderScale (Min, Low, Medium, High, Full), factor, from_factor, from_thermal, scale_view_facts | codes 0..4 and same-named pure functions. Full defaults to native size. |
| MAX_PENDING_HAPTICS, HAPTIC_IMPACT_LIGHT/MEDIUM/HEAVY, HAPTIC_SELECTION, HAPTIC_NOTIFY_SUCCESS/WARNING/ERROR, WorldHaptic (kind, intensity, sharpness), new | GH_ constants and haptic constructor. Caller drains cues. |
| pressure_max_hz, negotiate_capabilities | pressure_max_hz, negotiate_capabilities and open_result. Adapter owns the device or final error. |
| WorldAnchor (id, screen_x, screen_y, depth, visible), project_world_anchor | WorldAnchor value, column-major projection in K. |
| AnchorTable (frame_index, anchors), default, project_all, get | empty AnchorTable, project_all and first-match get in ordered rows. |
| PAUSE_WORLD/HIDDEN/INTERRUPTED/OS_AUDIO, MIN_AUDIO_SAMPLE_RATE, MAX_AUDIO_SAMPLE_RATE | Rung 2. K constants in audio.lsrk. Only the differential calls audio_limits. The integrated crate uses the values at compile time. |
| AudioPull (configure, active_sample_rate, set_pause_bit, pause_bits, render_interleaved_realtime, render_planar_realtime) | Rust platform trait. External provider owns mixer and atomic synchronization. |
| MobileAudioStream (sample_rate_hz, request_start, request_pause, request_stop, is_disconnected) | Rust platform trait. Platform owns actual OS stream. |
| OsTextBridge (shape_line, rasterize_glyph) | Rust platform trait. Platform returns optional packed EXSL or EXOG bytes. |

## Using the port

Run from this directory with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR
and CARGO_TARGET_DIR set. Use absolute paths for tools. For the Rust
checks also export RUST_TREE pointing at the pinned Exact3 checkout.
The script uses its rust-toolchain.toml and game workspace profiles.
For provenance, export K_PIN (or LASER_PIN) and EXACT3_PIN. The driver
also reads compiler-pin and exact3-pin under KPORT when available and
accepts COMPILER_PIN as a fallback. Unspecified pins appear as unreported.
A fresh directory under CARGO_TARGET_DIR holds each run.

| Command | Scope |
| --- | --- |
| `bash check.sh` | All checks and a fresh evidence.json in this checkout |
| `bash check.sh k` | Native and Wasm builds, verification and replay from the committed K alone |
| `bash check.sh integrated` | Same K API archive, host and mount suites, probes and integrated mutations |
| `bash check.sh bench` | One paired placement sample with matching digests and peak process RSS |

The full run instruments a private input observer. The answering process
links the original crate. Regenerated case names, compressed vector contents
and embedded K must match the committed files. The check compares stock
and integrated tests by name and outcome in debug and release. It also
checks the sixteen supplemental public API probes and relinks nine single-fault
K archives with the same Rust client. The normal Cargo ignore lists apply.

The integration check compares the public constants of the stock and
integrated crates. Only constants use compile-time substitution. The
adapter generator reads their numeric values from K and checks the name
set against the original Rust sources. A separate copy of the generated
bindings interrupts each of 37 runtime entries in turn. Then it changes
a returned field or output buffer after a successful K call. The selected
probe must fail. Substituting the stock answer for that field in Rust
must make the probe pass again, which the dependency check rejects.
Cargo and the nine archive mutations use the original generated bindings.

The fixed-vector sweep runs in a disposable copy. Use the command below
for the changed file only, with TMPDIR set to writable scratch space.

~~~sh
kmutate "$file" --root . --fast 'bash oracle/sweep.sh fast' --run 'bash oracle/sweep.sh full' --max 40 --jobs 2 --out "$TMPDIR/$file.tsv"
~~~

The survey links to mutation-inputs.json by its final column. A revision
marks historical inputs. The check verifies the current implementation
hash for every row and all inputs for live sweeps. It reruns the separate
65 K faults if their key changes, the compiler pin is unavailable or
GH_REFRESH_FAULTS=1 is set. A fresh seed-results.json is written in
the printed build directory for review. The runtime dependency probes
and integrated archive faults always run live.

The native generator uses seed `0x871fed54`. Each iteration compares
origin, pixel readback, admission, snapshot, restore, bounded text and
record publication against the original crate. On a difference it
prints the first input and seed. The floating-point comparison also
injects signed zeros, infinities, NaN and subnormals one parameter at a
time. These generated checks run separately from the portable replay.

The [repro directory](repro/) holds small programs that the pinned
compiler rejects. Run `laser check repro/world.lsrk` for the registry
constructor, `audio.lsrk` for a foreign pull operation, `fields.lsrk`
for a generic retained value and `text.lsrk` for a session callback.
These are capability requests, outside the build and test joins.

## Storage and failure

- K owns the private 66,916-byte queue layout, sorted indices, post pool,
  reservations, release flags and poison. Start with zeroed storage or
  restore into a fresh buffer. Use admission functions only. The lower-level
  take entry supports the fixture fault. Discard a failed restore. Peek
  inside a live batch, finish each tick once and finish the run before the
  next edit. A missing row returns tag 4. Retire on tick refusal.
- Use one payload convention per queue. Inline events are arbitrary u64
  words. In slot mode, free_slot selects an index from 0 through 64 for
  the adapter's object array. Its sentinel 65 means unavailable or an
  out-of-range event was encountered. The adapter returns device objects
  to their slots on early exit, including callback unwind. Successful K
  prefix removal commits delivery and releases the loan.
- K compacts a stopped queue in place with a 65-byte slot map. The Wasm
  compaction probe runs with the default 64 KiB stack and caller storage.
  The combined test and replay module requires a larger stack for its
  fixtures. Use `--wasm-ld-arg -z --wasm-ld-arg stack-size=4194304`
  for that module. The runner checks both status and boolean result.
- The adapter sends strings and readbacks in spans of up to 1 MiB.
  The first nonfinal origin span contains at least 13 bytes. Later spans
  can only finish an unknown mark. The final pixel span goes first so
  an incomplete pixel leaves the entire buffer unchanged. For posts,
  restores and staged writes, one byte beyond the maximum is enough to
  let K choose the right refusal. Anchor batches contain up to 4,096 rows.
- K initializes, fills and searches five-word anchor rows in caller
  storage. Pass exactly 16 floats to single-anchor projection. The queue
  layout and matrix length are caller preconditions. A bounds trap
  discards unpublished state with unknown charge. Expected refusals use
  statuses and preserve prior output.
- K tracks logical record capacity, checks UTF-8 chunks and publishes
  the sequence and field identity only after a successful writer. Keep
  the staging and published buffers distinct. Rust stores the generic
  field object, supplies equality, releases it when K invalidates the
  identity and invokes foreign callbacks. The adapter supplies the
  backing buffers and converts data to Rust types. It provides runtime
  calls for factor, from_thermal and WorldHaptic::new. Their Rust const
  evaluation remains unavailable.

The oracle has 2,598 lines outside adapter/, including 144 generated K
lines in embedded.lsrk. The adapter and its probes have 1,226 lines.
check.sh adds 105 lines. These counts exclude compiler-generated bindings,
case names, cached results and binary vectors. None counts as ported Rust.
The vendored text module matches base snapshot 007. The check compares
bytes with the newest published snapshot. A crate-only export uses
the recorded digest. The two base regression tests are
in tests/base_text.lsrk.
