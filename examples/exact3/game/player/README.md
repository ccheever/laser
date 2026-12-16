# game/player in Laser K

Experimental interface at Exact3 fa6a2bcc. Run ./check.sh in this directory for verification and ./check.sh bench for paired samples. See coverage.csv for implemented paths. The table names the implementation or the remaining Rust boundary for each public item. A failed call discards unpublished scratch. Ordinary refusals retain their reported progress.

## Ownership

- **lib** K controls the clock, history, skips, fades, counters and output gain. The K Audio join handles bank decoding, mixing, ledgers and receipts in host storage.
- **handoff** K controls admission, packet order, drop charging and music cursor. Host holds locks and music supplies samples.
- **output** K decides generation changes, packet and render limits, channel placement and silence. Host executes atomics, locks and device calls.

## Interface

The owner of each row is specified by its module above. Public fields and cases travel with the enclosing type. Rust reexports share the original row.

| Module | Rust item | K name or boundary |
|---|---|---|
| lib | handoff | module handoff |
| lib | output | module output |
| lib | RESYNC | ply_resync |
| lib | SKIP | ply_skip |
| lib | stretch | ply_stretch |
| lib | Count | ordered slots in ply_all |
| lib | Player | PlyClock, PlyGain, PlyMix, count and lead loans, K Audio mixer and host FIFO loans |
| lib | Player::new | ply_player_new |
| lib | Player::seeded | ply_player_new and host Fault selection |
| lib | Player::counter | ply_all and host index |
| lib | Player::all | ply_all |
| lib | Player::sentence | audio Refused formatting |
| lib | Player::open | audio decode and Mixer constructor, ply_refuse |
| lib | Player::open_plain | audio plain decoder and Mixer, ply_refuse |
| lib | Player::reserve | ply_reserve, host buffers and mixer reservation |
| lib | Player::queued | Mixer query |
| lib | Player::push | ply_batch, ply_player_push, ply_ledger and K Audio wire and mixer requests |
| lib | Player::set_master_volume | ply_volume, ply_set_volume |
| lib | Player::render | ply_mix, ply_compact, ply_produce, ply_feed, ply_tick, ply_held, ply_ramp, ply_apply |
| lib | Player::render_interleaved | render and ply_interleave |
| handoff | MAX_HANDOFF_BATCHES | ply_max_handoff_batches |
| handoff | MAX_BATCH_BYTES | ply_max_batch_bytes |
| handoff | HandoffError | PlyRing.status with host error payloads |
| handoff | BatchPacket | PlyPacket and byte loan |
| handoff | BatchQueue | PlyRing, metadata triples, packed payload and host mutex |
| handoff | BatchQueue::new | ply_queue |
| handoff | BatchQueue::try_push | ply_envelope, ply_plan and ply_enqueue |
| handoff | BatchQueue::drain_into | ply_clear, ply_drain, ply_transfer and host dispatch |
| handoff | BatchQueue::len | PlyRing.count |
| handoff | BatchQueue::is_empty | PlyRing.count |
| handoff | BatchQueue::dropped | PlyRing.dropped |
| handoff | MusicBridge | PlyMusic, PlyBridge and a host scheduler with sample loans |
| handoff | MusicBridge::new | ply_music_new and an opaque scheduler |
| handoff | MusicBridge::scheduler_mut | host scheduler loan |
| handoff | MusicBridge::set_gains | ply_music_gains |
| handoff | MusicBridge::render_mixed | ply_music_step, ply_bridge, game_music_mix, ply_apply, ply_music_trim |
| output | MAX_REALTIME_CHUNK | ply_max_realtime_chunk |
| output | MAX_REALTIME_COMMANDS | ply_max_realtime_commands |
| output | AudioStreamState | ply_stream packed generation and rate |
| output | AudioBatchSender | host shared handle and PlyRing |
| output | AudioBatchSender::try_push | ply_store and ply_post |
| output | AudioBatchSender::try_push_for_generation | ply_generation then ply_store and ply_post |
| output | AudioBatchSender::stream_state | host atomic load of ply_stream word |
| output | AudioBatchSender::active_sample_rate | low word of ply_stream |
| output | AudioBatchSender::generation | high word of ply_stream |
| output | AudioBatchSender::len | PlyRing.count |
| output | AudioBatchSender::is_empty | PlyRing.count |
| output | AudioBatchSender::dropped | PlyRing.dropped |
| output | OutputVolume | host atomic u16 |
| output | OutputVolume::set | ply_volume and host store |
| output | OutputVolume::apply | host load and ply_set_volume |
| output | AudioRenderNode | PlyControl, PlyCallback and PlySlot with host locks and atomics |
| output | AudioRenderNode::new | ply_node, ply_queue and host bank and lock setup |
| output | AudioRenderNode::set_master_volume | ply_volume and host store |
| output | AudioRenderNode::sender | host Arc clone |
| output | AudioRenderNode::generation | high word of ply_stream |
| output | AudioRenderNode::realtime_skips | host atomic counter for ply_callback busy action |
| output | AudioRenderNode::rendered_frames | host atomic counter for ply_callback publish action |
| output | AudioRenderNode::player_counter | ply_all behind mixer lock |
| output | AudioPull::{configure,active_sample_rate,set_pause_bit,pause_bits,render_interleaved_realtime,render_planar_realtime} | ply_control, ply_pause, ply_configure, ply_stream, ply_callback, ply_consume, ply_fetch, ply_chunk, ply_layout, ply_stereo, ply_channel, ply_tail, ply_silence_tail and host atomics |

## Reproduction

Set `LASER`, `LASER_LEAN_CHECK`, `LASER_CACHE_DIR` and `CARGO_TARGET_DIR` to the compiler, checker and writable cache and build directories. Set `RUST_TREE` to the pinned Exact3 root for the checks and timing run. The harness resolves revisions from the environment, then the coordinator’s pin files or Git. It links the Rust oracle against the artifacts reported by the current Cargo build. For an archive outside that environment set `LASER_PIN` and `RUST_PIN` to the build commits. It verifies `rustc --version` against 1.100.1. The harness also records the executable hash. Use the workspace Rust toolchain, cached Cargo dependencies, Python 3, Node, clang and ar. On macOS the harness checks the inherited or active SDK for compatibility with the pinned linker, then looks for a compatible installed SDK if needed.

- `./check.sh build` joins the committed files listed in `modules`, verifies both targets with Lean and builds the native ABI and freestanding Wasm without reading Rust. It also builds the Audio join and joined_audio.wasm.
- `./check.sh` runs the stock crate tests, records Rust vectors, checks optimized, sanitizer and Pilot results, runs Wasm and rejects seeded mutations. It runs the original tests and one dependent in a separate Cargo workspace under `$CARGO_TARGET_DIR/exact3/player`. It checks the regenerated Rust vectors against the committed fixture and writes `evidence.json` and `vectors.txt` under `$CARGO_TARGET_DIR/exact3/player`. The tracked files are read-only inputs.
- `./check.sh replay` replays the committed vectors and private checks in all three native arms. For the changed file the command was `kmutate output.lsrk --root . --max 40 --jobs 2 --fast "K_FOCUS=1 ./check.sh mutant" --run "./check.sh mutant"`. The fast stage selects that file’s cases. The second stage checks all committed cases. `oracle/sweep.json` records current input hashes. The remaining rows of `oracle/kmutate.tsv` carry their own historical pins. See `mutation-survivors.tsv` for equivalences.
- `./check.sh bench` checks paired checksums and writes timing and process memory samples to `$CARGO_TARGET_DIR/exact3/player/bench.txt`.

The oracle contains 1,226 source lines and the adapter contains 884 more, counting Python, Rust, JavaScript, C and K under `oracle/`. These counts exclude fixtures, logs, generated bindings and vendor snapshots. The separate vendored Audio adapter contains 1,778 source lines, including its const bridge and dispatch probe. None of this scaffolding contributes to the port.

The overlay checks the original tests byte for byte and records successful K calls by test thread and function. The test rows describe native execution. A trace shows which cases reached K and which functions ran across each suite. It cannot establish that every assertion depends on K. See `research.md` for the scope of the standalone comparisons and the mixed services.

The comparisons use bytes, integer values and digests. No arithmetic NaN payload serves as an expected result. UTF-8 validation uses byte sequences and does not depend on Unicode character tables.

## Recorded scope

K writes and retrieves realtime packets in one initialized store, enqueues packed batches, moves the sample FIFO and applies the fade before advancing the clock. The combined Audio and Player module also builds for Wasm. Host code binds the scheduler, stream factory, mutexes, atomics and typed storage.

Laser `3214567e49a7c269f30b969994aa3e2fde1541a2`, `rustc 1.100.1 (20ddd0171 2026-11-25)` and Exact3 `fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f` ran on macOS-27.2.1-arm64-arm-64bit. All 191 comparisons ran on optimized native, ASan/UBSan, Pilot and Node Wasm. The generated native comparison checked 4,000,000 input/function pairs.

The native harness requires 1,483 test and function pairs in `oracle/adapter/calls.json`. The original tests reached 53 of 71 local exports. Supplemental checks and examples exercise the remainder. The harness corrupts 7 individual results and checks the observable failure. The audit response is in [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md).

The following files retain a Rust boundary.

- `src/handoff.rs` — K admits, copies and publishes each batch in one call, drains packets, supplies payloads and drives music requests. Rust owns Arc and Mutex, resizes loans, invokes scheduler and stream factory callbacks and binds u32 music slices.
- `src/lib.rs` — K moves the sample FIFO, appends and fades a batch, advances the clock and counts, and drives playback, bank decoding and ledger requests. Rust retains typed Audio handles, owned ledger keys and backing allocations. Individual output slices are u32 bounded.
- `src/output.rs` — K writes and reads the flat realtime packet store, owns generation, admission, draining, pause, stereo order, 64-bit realtime destination windows, silence and diagnostics. Rust initializes the loan and calls host stream, Mutex and atomic operations.

### Return paths

The harness checks the generated consumers against the reviewed sources in `oracle/adapter/consumers.json`. The source checks rejected both restoring the stock body and retaining the K call before returning the stock body in 43 changed methods with matching Rust names and occurrence counts. These variants stop before Rust typechecking. Extra helpers and methods with changed multiplicity have no individual stock substitution. The complete generated modules are still checked.

In a fresh test process for each of 71 local bindings reached by the original and supplemental test binaries, the wrapper calls K, traces success and replaces the returned value with an error. Each run must fail the selected test with that error. The separate value controls alter successful results and check specific Rust assertions. The evidence lists these three checks separately.
