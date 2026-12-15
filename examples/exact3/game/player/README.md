# game/player in Laser K

Experimental interface at Exact3 fa6a2bcc. Run ./check.sh in this directory for verification and ./check.sh bench for paired samples. See coverage.csv for implemented paths. The table specifies the intended interface, including pending entries. A failed call discards unpublished scratch. Ordinary refusals retain their reported progress.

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
| lib | Count | ply_count |
| lib | Player | ply_player |
| lib | Player::new | ply_player_new |
| lib | Player::seeded | ply_player_seeded |
| lib | Player::counter | ply_player_counter |
| lib | Player::all | ply_player_all |
| lib | Player::sentence | ply_player_sentence |
| lib | Player::open | ply_player_open |
| lib | Player::open_plain | ply_player_open_plain |
| lib | Player::reserve | ply_player_reserve |
| lib | Player::queued | ply_player_queued |
| lib | Player::push | ply_player_push |
| lib | Player::set_master_volume | ply_player_set_master_volume |
| lib | Player::render | ply_player_render |
| lib | Player::render_interleaved | ply_player_render_interleaved |
| handoff | MAX_HANDOFF_BATCHES | ply_max_handoff_batches |
| handoff | MAX_BATCH_BYTES | ply_max_batch_bytes |
| handoff | HandoffError | ply_handoff_error |
| handoff | BatchPacket | ply_batch_packet |
| handoff | BatchQueue | ply_batch_queue |
| handoff | BatchQueue::new | ply_batch_queue_new |
| handoff | BatchQueue::try_push | ply_batch_queue_try_push |
| handoff | BatchQueue::drain_into | ply_batch_queue_drain_into |
| handoff | BatchQueue::len | ply_batch_queue_len |
| handoff | BatchQueue::is_empty | ply_batch_queue_is_empty |
| handoff | BatchQueue::dropped | ply_batch_queue_dropped |
| handoff | MusicBridge | ply_music_bridge |
| handoff | MusicBridge::new | ply_music_bridge_new |
| handoff | MusicBridge::scheduler_mut | ply_music_bridge_scheduler_mut |
| handoff | MusicBridge::set_gains | ply_music_bridge_set_gains |
| handoff | MusicBridge::render_mixed | ply_music_bridge_render_mixed |
| output | MAX_REALTIME_CHUNK | ply_max_realtime_chunk |
| output | MAX_REALTIME_COMMANDS | ply_max_realtime_commands |
| output | AudioStreamState | ply_audio_stream_state |
| output | AudioBatchSender | ply_audio_batch_sender |
| output | AudioBatchSender::try_push | ply_audio_batch_sender_try_push |
| output | AudioBatchSender::try_push_for_generation | ply_audio_batch_sender_try_push_for_generation |
| output | AudioBatchSender::stream_state | ply_audio_batch_sender_stream_state |
| output | AudioBatchSender::active_sample_rate | ply_audio_batch_sender_active_sample_rate |
| output | AudioBatchSender::generation | ply_audio_batch_sender_generation |
| output | AudioBatchSender::len | ply_audio_batch_sender_len |
| output | AudioBatchSender::is_empty | ply_audio_batch_sender_is_empty |
| output | AudioBatchSender::dropped | ply_audio_batch_sender_dropped |
| output | OutputVolume | ply_output_volume |
| output | OutputVolume::set | ply_output_volume_set |
| output | OutputVolume::apply | ply_output_volume_apply |
| output | AudioRenderNode | ply_audio_render_node |
| output | AudioRenderNode::new | ply_audio_render_node_new |
| output | AudioRenderNode::set_master_volume | ply_audio_render_node_set_master_volume |
| output | AudioRenderNode::sender | ply_audio_render_node_sender |
| output | AudioRenderNode::generation | ply_audio_render_node_generation |
| output | AudioRenderNode::realtime_skips | ply_audio_render_node_realtime_skips |
| output | AudioRenderNode::rendered_frames | ply_audio_render_node_rendered_frames |
| output | AudioRenderNode::player_counter | ply_audio_render_node_player_counter |
| output | AudioPull::{configure,active_sample_rate,set_pause_bit,pause_bits,render_interleaved_realtime,render_planar_realtime} | ply_configure, ply_render, host atomic operations |
