# game/player in Laser K

Experimental interface at Exact3 fa6a2bcc. Run ./check.sh in this directory for verification and ./check.sh bench for paired samples. See coverage.csv for implemented paths. The table names the implementation or the remaining Rust boundary for each public item. A failed call discards unpublished scratch. Ordinary refusals retain their reported progress.

## Ownership

- **lib** K controls the clock, history, skips, fades, counters and output gain. Audio owns bank decoding, mixing, ledger and receipt storage.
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
| lib | Player | PlyClock, PlyGain, PlyMix, count and lead loans, host mixer and FIFO |
| lib | Player::new | ply_player_new |
| lib | Player::seeded | ply_player_new and host Fault selection |
| lib | Player::counter | ply_all and host index |
| lib | Player::all | ply_all |
| lib | Player::sentence | audio Refused formatting |
| lib | Player::open | audio decode and Mixer constructor, ply_refuse |
| lib | Player::open_plain | audio plain decoder and Mixer, ply_refuse |
| lib | Player::reserve | ply_reserve, host buffers and mixer reservation |
| lib | Player::queued | Mixer query |
| lib | Player::push | ply_player_push and host decoder, mixer and ledger |
| lib | Player::set_master_volume | ply_volume, ply_set_volume |
| lib | Player::render | ply_mix, ply_produce, ply_tick, ply_held, ply_ramp, ply_apply |
| lib | Player::render_interleaved | render and ply_interleave |
| handoff | MAX_HANDOFF_BATCHES | ply_max_handoff_batches |
| handoff | MAX_BATCH_BYTES | ply_max_batch_bytes |
| handoff | HandoffError | PlyRing.status with host error payloads |
| handoff | BatchPacket | PlyPacket and byte loan |
| handoff | BatchQueue | PlyRing, metadata triples, packed payload and host mutex |
| handoff | BatchQueue::new | ply_queue |
| handoff | BatchQueue::try_push | ply_admit, ply_packet_write |
| handoff | BatchQueue::drain_into | ply_clear, ply_packet_read and host dispatch |
| handoff | BatchQueue::len | PlyRing.count |
| handoff | BatchQueue::is_empty | PlyRing.count |
| handoff | BatchQueue::dropped | PlyRing.dropped |
| handoff | MusicBridge | PlyBridge and host scheduler, gain and sample storage |
| handoff | MusicBridge::new | host scheduler construction |
| handoff | MusicBridge::scheduler_mut | host scheduler loan |
| handoff | MusicBridge::set_gains | host gain fields passed to game_music_mix |
| handoff | MusicBridge::render_mixed | ply_bridge, game_music_mix, ply_apply, ply_music_trim |
| output | MAX_REALTIME_CHUNK | ply_max_realtime_chunk |
| output | MAX_REALTIME_COMMANDS | ply_max_realtime_commands |
| output | AudioStreamState | ply_stream packed generation and rate |
| output | AudioBatchSender | host shared handle and PlyRing |
| output | AudioBatchSender::try_push | ply_push |
| output | AudioBatchSender::try_push_for_generation | ply_generation then ply_push |
| output | AudioBatchSender::stream_state | host atomic load of ply_stream word |
| output | AudioBatchSender::active_sample_rate | low word of ply_stream |
| output | AudioBatchSender::generation | high word of ply_stream |
| output | AudioBatchSender::len | PlyRing.count |
| output | AudioBatchSender::is_empty | PlyRing.count |
| output | AudioBatchSender::dropped | PlyRing.dropped |
| output | OutputVolume | host atomic u16 |
| output | OutputVolume::set | ply_volume and host store |
| output | OutputVolume::apply | host load and ply_set_volume |
| output | AudioRenderNode | host locks, mixer and atomics with PlyCallback |
| output | AudioRenderNode::new | host bank and lock setup, ply_queue |
| output | AudioRenderNode::set_master_volume | ply_volume and host store |
| output | AudioRenderNode::sender | host Arc clone |
| output | AudioRenderNode::generation | high word of ply_stream |
| output | AudioRenderNode::realtime_skips | host atomic counter for ply_callback busy action |
| output | AudioRenderNode::rendered_frames | host atomic counter for ply_callback publish action |
| output | AudioRenderNode::player_counter | ply_all behind mixer lock |
| output | AudioPull::{configure,active_sample_rate,set_pause_bit,pause_bits,render_interleaved_realtime,render_planar_realtime} | ply_configure, ply_stream, ply_callback, ply_chunk, ply_stereo, ply_channel, ply_silence_tail and host atomics |

## Reproduction

Set `LASER`, `LASER_LEAN_CHECK`, `LASER_CACHE_DIR` and `CARGO_TARGET_DIR` to the compiler, checker and writable cache and build directories. Set `RUST_TREE` to the pinned Exact3 root for the checks and timing run. The compiler revision in evidence defaults to dc92ac9b. Set `LASER_PIN` for another revision. The harness also records the executable hash. Use the workspace Rust toolchain, cached Cargo dependencies, Python 3, Node, clang and ar. On macOS an explicit `SDKROOT` overrides SDK detection.

- `./check.sh build` joins the committed files listed in `modules`, verifies both targets with Lean and builds the native ABI and freestanding Wasm without reading Rust.
- `./check.sh` runs the stock crate tests, records Rust vectors, checks optimized, sanitizer and Pilot results, runs Wasm and rejects seeded mutations. It runs the original tests and one dependent in a separate Cargo workspace under `$CARGO_TARGET_DIR/exact3/player`. It rewrites `evidence.json` only after all checks pass.
- `./check.sh bench` checks paired checksums and writes raw timing and process memory samples to `oracle/bench.txt`.

The oracle contains 272 source lines and the adapter contains 375 more, counting Python, Rust, JavaScript and K under `oracle/`. These counts exclude fixtures, measurement logs, generated bindings and vendor snapshots. Neither count contributes to the port.

The overlay copies unchanged test files and checks their bytes. A thread-local observer records the first successful K call per named test thread. The test rows describe this native replay. A call proves entry into K for the case. It cannot show that every assertion depends on a replaced body. The three-arm vectors cover a smaller set. The original Rust surface and the partial rows in `coverage.csv` still matter.
