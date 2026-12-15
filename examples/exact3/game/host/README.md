# exact-game-host in portable K

Experimental port of Exact3 fa6a2bcc0. The reference stays in rust/game/host.
Use the joined K module for record signatures. Names below omit the common
`gh_` function or `Gh` type prefix. The test runner requires `test_gh_`.
The table specifies the target interface. See coverage.csv for implementation status.

| Rust public surface | K counterpart and owner |
| --- | --- |
| HostTime, WallTime, FrameClock (began, target, period) | u64 nanoseconds in separate clock and wall arguments. Clock carries three u64s. |
| Level (Nominal, Fair, Serious, Critical), Next (Frame, Sleep(HostTime), Rest) | ordered codes 0..3, next codes 0..2 with absolute deadline. Frame producer decides. |
| Refusal, Failed (inputs, why), From<Refusal> | refusal code and UTF-8 detail, committed counts or zero on preflight failure. Retire the mount on terminal failure. |
| FrameAnswer (next, inputs, occupancy, picture, max_hz), RecordAnswer (sequence, refused) | frame and publication results. Host owns actual display, stamps and HUD replacement. Zero sequence means unchanged. |
| Event, Format, Frame, Handle, Reply, Texture reexports | device.lsrk, local device subset. Generation and texture index identify the target. Executor owns GPU resources. |
| RegisterBundle, World<E> (shaders, view, admit, frame, record, state, pressure, replies, save) | world request protocol and concrete interim implementation. One frame thread owns each mount. Register and submit are external effects. |
| Made<E> (Ready/world, SetAside/fresh/why, occupancy), Make<E>, Registered<E> (surface, make) | constructor status and queue occupancy, selected by surface. Host quarantines original envelope before publishing a fresh world. |
| Origin (Device, Wake, Tool, App), read | origin returns rank 0..3 and body offset in validated UTF-8. |
| rgba_readback | rgba_readback edits only whole supported pixels in the caller's buffer. |
| Placement (offset, clamped), place | place returns zero for no tick, low byte for offset and bit 8 for clamp. |
| MAX_INPUTS, MAX_INPUTS_WITH_LOSS, MAX_POST_BYTES | GH_ constants. Queue owns 64 ordinary entries, a reserved loss slot and 65536 bytes. |
| Input<E> (Device/at/event, Post/at/text, Focus/at/focused), Message<E> (Device/event/released, Post, Focus) | tagged entries with stamp, inline device data or focus and owned post range. |
| Counts (admitted, clamped), Occupancy (entries, post_bytes) | live counts and total reserved slots/bytes kept separately. |
| InputQueue<E>, default, occupancy, is_empty, admit, admit_released, release_devices | private queue state. Validate before taking credit. Physical classification belongs to the event provider. |
| snapshot, restore | queue orders live suffix, encodes posts and focus, validates complete snapshot before publishing carried prefix. |
| run, run_until | begin, batch and finish tick protocol. Commit counts after each successful callback, release prefix on stop or completion. Poison on failure. |
| MAX_RECORD_BYTES, BoundedText, default, Write::write_str, Record<S>, default, whole, write | stage bounded UTF-8, compare fields before writing, commit output and sequence together. Caller supplies equality and writer through split calls. |
| ViewFacts (points, scale, safe), pixels | View and pixels. Preserve all logical points and insets. |
| RenderScale (Min, Low, Medium, High, Full), factor, from_factor, from_thermal, scale_view_facts | codes 0..4 and same-named pure functions. Full defaults to native size. |
| MAX_PENDING_HAPTICS, HAPTIC_IMPACT_LIGHT/MEDIUM/HEAVY, HAPTIC_SELECTION, HAPTIC_NOTIFY_SUCCESS/WARNING/ERROR, WorldHaptic (kind, intensity, sharpness), new | GH_ constants and WorldHaptic constructor. Caller drains cues. |
| pressure_max_hz, negotiate_capabilities | pure rate cap and two-step open decision. Adapter owns the device or final error. |
| WorldAnchor (id, screen_x, screen_y, depth, visible), project_world_anchor | WorldAnchor value, column-major projection in K. |
| AnchorTable (frame_index, anchors), default, project_all, get | K frame table, ordered rows and first-match lookup. |
| PAUSE_WORLD/HIDDEN/INTERRUPTED/OS_AUDIO, MIN_AUDIO_SAMPLE_RATE, MAX_AUDIO_SAMPLE_RATE | GH_ constants. |
| AudioPull (configure, active_sample_rate, set_pause_bit, pause_bits, render_interleaved_realtime, render_planar_realtime) | audio control and buffer protocol. External provider owns mixer and atomic synchronization. |
| MobileAudioStream (sample_rate_hz, request_start, request_pause, request_stop, is_disconnected) | stream requests and replies. Platform owns actual OS stream. |
| OsTextBridge (shape_line, rasterize_glyph) | session requests with UTF-8 line or face and glyph, size and weight. Platform returns optional packed EXSL or EXOG bytes. |

K owns working storage and control flow. A trap discards unpublished state
with unknown charge. The Rust code in oracle/ is comparison scaffolding only.
The initial workload is placement over seeded clocks with matching checked
outputs. Measure elapsed time and peak resident memory in alternating
optimized runs with a repeated Rust control. Report raw pairs and median
relative change. No adoption decision follows from a shared-machine baseline.

From the lane root in Bash, with the supplied offline toolchains:

```bash
source /home/ccheever/k-port/lanes/game-host/lane-env.sh
cd "$LANE_ROOT/rust/game"
cargo test --locked --offline -p exact-game-host
cargo test --release --locked --offline -p exact-game-host
H="$LANE_ROOT/laser/examples/exact3/game/host"
bash "$H/check.sh"
cd "$LANE_ROOT/scratch"
python3 "$H/oracle/mutate.py"
python3 "$H/oracle/measure.py"
```
