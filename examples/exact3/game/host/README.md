# exact-game-host in portable K

Experimental port of Exact3 fa6a2bcc0. The reference stays in rust/game/host.
Use the joined K module for record signatures. Names below omit the common
`gh_` function or `Gh` type prefix. The test runner requires `test_gh_`.
Six portable source files are complete. The covered part of lib.rs includes
origin parsing, pixel conversion, error conversion, clock arithmetic and
value layouts. Platform dispatch remains in Rust. See [coverage.csv](coverage.csv)
for each file and [evidence.json](evidence.json) for the recorded checks.

| Rust public surface | K counterpart and owner |
| --- | --- |
| HostTime, WallTime, FrameClock (began, target, period) | u64 nanoseconds in separate clock and wall arguments. FrameClock carries three u64s. |
| Level (Nominal, Fair, Serious, Critical), Next (Frame, Sleep(HostTime), Rest) | ordered pressure arguments 0..3, FrameAnswer.next codes 0..2 with absolute deadline. Frame producer decides. |
| Refusal, Failed (inputs, why), From<Refusal> | refusal writes UTF-8 detail. Run returns committed counts and failed_counts supplies zero on preflight failure. Retire the mount on terminal failure. |
| FrameAnswer (next, inputs, occupancy, picture, max_hz), RecordAnswer (sequence, refused) | FrameAnswer and RecordAnswer are data layouts only. Rust keeps the handle and refusal list. Host owns actual display, stamps and HUD replacement. Zero sequence means unchanged. |
| Event, Format, Frame, Handle, Reply, Texture reexports | Rust reexports. K uses format codes 0 and 2, capability masks and opaque identities. Executor owns GPU resources. |
| RegisterBundle, World<E> (shaders, view, admit, frame, record, state, pressure, replies, save) | Rust trait, callback and test world. The adapter forwards their calls into ported modules. One frame thread owns each mount. Register and submit are external effects. |
| Made<E> (Ready/world, SetAside/fresh/why, occupancy), Make<E>, Registered<E> (surface, make) | Rust constructors and registry. K supplies queue occupancy. Host quarantines original envelope before publishing a fresh world. |
| Origin (Device, Wake, Tool, App), read | origin returns rank 0..3 and body offset in validated UTF-8. |
| rgba_readback | rgba_readback edits only whole supported pixels in the caller's buffer. |
| Placement (offset, clamped), place | place returns zero for no tick, low byte for offset and bit 8 for clamp. |
| MAX_INPUTS, MAX_INPUTS_WITH_LOSS, MAX_POST_BYTES | GH_ constants. Queue owns 64 ordinary entries, a reserved loss slot and 65536 bytes. |
| Input<E> (Device/at/event, Post/at/text, Focus/at/focused), Message<E> (Device/event/released, Post, Focus) | tagged entries with stamp, inline device data or focus and owned post range. |
| Counts (admitted, clamped), Occupancy (entries, post_bytes) | live counts and total reserved slots/bytes kept separately. |
| InputQueue<E>, default, occupancy, is_empty, admit, admit_released, release_devices | zeroed queue, occupancy, is_empty, admit, admit_released and release_device. Validate before taking credit. Physical classification belongs to the event provider. |
| snapshot, restore | queue orders live suffix, encodes posts and focus, validates complete snapshot before publishing carried prefix. |
| run, run_until | begin, batch, peek, finish_tick and finish_run. Commit counts after each successful callback, release prefix on stop or completion. Poison on failure. |
| MAX_RECORD_BYTES, BoundedText, default, Write::write_str, Record<S>, default, whole, write | GH_MAX_RECORD_BYTES, stage, write_str, record, whole, changed and write. Commit output and sequence together. Caller supplies equality and writer through split calls. |
| ViewFacts (points, scale, safe), pixels | View and pixels. Preserve all logical points and insets. |
| RenderScale (Min, Low, Medium, High, Full), factor, from_factor, from_thermal, scale_view_facts | codes 0..4 and same-named pure functions. Full defaults to native size. |
| MAX_PENDING_HAPTICS, HAPTIC_IMPACT_LIGHT/MEDIUM/HEAVY, HAPTIC_SELECTION, HAPTIC_NOTIFY_SUCCESS/WARNING/ERROR, WorldHaptic (kind, intensity, sharpness), new | GH_ constants and haptic constructor. Caller drains cues. |
| pressure_max_hz, negotiate_capabilities | pressure_max_hz, negotiate_capabilities and open_result. Adapter owns the device or final error. |
| WorldAnchor (id, screen_x, screen_y, depth, visible), project_world_anchor | WorldAnchor value, column-major projection in K. |
| AnchorTable (frame_index, anchors), default, project_all, get | empty AnchorTable, project_all and first-match get in ordered rows. |
| PAUSE_WORLD/HIDDEN/INTERRUPTED/OS_AUDIO, MIN_AUDIO_SAMPLE_RATE, MAX_AUDIO_SAMPLE_RATE | Rust platform constants. |
| AudioPull (configure, active_sample_rate, set_pause_bit, pause_bits, render_interleaved_realtime, render_planar_realtime) | Rust platform trait. External provider owns mixer and atomic synchronization. |
| MobileAudioStream (sample_rate_hz, request_start, request_pause, request_stop, is_disconnected) | Rust platform trait. Platform owns actual OS stream. |
| OsTextBridge (shape_line, rasterize_glyph) | Rust platform trait. Platform returns optional packed EXSL or EXOG bytes. |

## Using the port

From the provisioned lane, run the full check or the separate timing command.

```bash
source /home/ccheever/k-port/lanes/game-host/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/game/host"
./check.sh
./check.sh bench
```

The check generates the joined sources, bindings and temporary workspaces
under the lane's scratch directory. It compares all original host and mount
test names and outcomes against the integrated run in debug and release.
The adapter leaves the original Rust tests in place. The normal Cargo
ignore lists apply. Only the separate input observer instruments a scratch
copy. The answering process links the original crate. The check compares
its results with the stored cases and compressed vectors, runs three-arm
parity and mutation checks, verifies and builds with Lean, executes the
Wasm suite and writes evidence.json. The benchmark prints one raw pair
for placement with matching digests and peak process RSS.

## Storage and failure

- K owns a queue's private 66,916-byte layout, slot selection, sorted
  indices, post pool, reservations, release flags and poison. Start with
  zeroed storage or restore into a fresh buffer. Use admission functions
  only. The lower-level take entry is for an injected test fault. Discard
  a failed restore. Peek only inside a live batch, finish each tick once
  and finish the run before the next edit. Retire on tick failure.
- The portable caller supplies fixed storage. K allocates the temporary
  queue for compaction. K initializes, fills and searches five-word
  anchor rows in caller storage. The caller releases its buffers when
  their owners expire. A trap discards unpublished state with unknown
  charge. Expected refusals use status values and preserve prior output.
- K allocates the record's logical capacity, checks every UTF-8 chunk and
  publishes the sequence and field identity only after a successful writer.
  Keep the staging and published buffers distinct. Foreign callers supply
  exact field equality and the device classification and tick callbacks.
- The Rust adapter supplies backing memory and translates borrowed data
  to the existing Rust types. It holds destructible device objects by K
  slot and the last foreign field object for PartialEq. It invokes the
  original callbacks and forwards their outcomes. Three const functions
  become runtime calls in the adapter (factor, from_thermal and
  WorldHaptic::new). No platform implementation or Rust const evaluation
  is claimed.

The oracle has 1,718 source lines outside adapter/, including the K
replay and comparison code. The adapter has 600 lines including workspace
preparation and its runner. check.sh adds 60 lines. These counts exclude
generated bindings, case names and vector data. None counts as ported
Rust. vendor/base/text.lsrk is an unchanged copy identified by the
upstream commit in vendor/base/snapshot.
