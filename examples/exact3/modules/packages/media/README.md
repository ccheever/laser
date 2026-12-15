# @exact/media in Laser K

Run `./check.sh` with LASER, LASER_LEAN_CHECK, CARGO_TARGET_DIR, LASER_CACHE_DIR and RUST_TREE set. The benchmark `./check.sh bench` compares recording start and stop in alternating optimized pairs after warmup. Keep raw elapsed times and memory measurements. These are exploratory measurements.

## Interfaces and owners

The capture session owns tracks, timestamps, producer and delivery sequence numbers, the PCM ring and gap. The native session owns clock and published path slots. The host supplies filesystem operations, entropy and capture callbacks. ModuleDoor owns admission, leases and grants. Reducers consume a borrowed session and durable checkpoint, then publish a new pair and an ordered effect list. The caller supplies backing storage and drops it at teardown. K determines logical size and which updates commit. Text loans are UTF-8. Indices are u32, clocks and byte totals u64.

The table names the planned K operations and wire layouts. Fields and variants travel with their enclosing type. See coverage.csv for implementation status.

### lib.rs

| Rust item | K operation or layout |
|---|---|
| `native` | `med_native` |
| `PACKAGE_ID` | `med_package_id` |
| `AudioCodec` | `med_audio_codec` |
| `PcmChunk` | `med_pcm_chunk` |
| `RecordingOutput` | `med_recording_output` |
| `MediaError` | `med_media_error` |
| `CaptureSession` | `med_capture_session` |
| `CaptureSession::new` | `med_capture_session_new` |
| `CaptureSession::start_recording` | `med_capture_session_start_recording` |
| `CaptureSession::push_pcm_chunk` | `med_capture_session_push_pcm_chunk` |
| `CaptureSession::drain_pcm_tap` | `med_capture_session_drain_pcm_tap` |
| `CaptureSession::stop_recording` | `med_capture_session_stop_recording` |
| `CaptureSession::destroy` | `med_capture_session_destroy` |
| `schema` | `med_schema` |
| `PCM_TAP_CAPACITY` | `med_pcm_tap_capacity` |
| `MediaReducer` | `med_media_reducer` |
| `MediaReducer::initial_state` | `med_media_reducer_initial_state` |
| `MediaReducer::step` | `med_media_reducer_step` |

### native.rs

| Rust item | K operation or layout |
|---|---|
| `MAX_RECORDING_DURATION_MS` | `med_max_recording_duration_ms` |
| `MAX_CAPTURE_BYTES` | `med_max_capture_bytes` |
| `create_unique_capture_file` | `med_create_unique_capture_file` |
| `MediaEdge` | `med_media_edge` |
| `MediaEdge::start_audio_recording` | `med_media_edge_start_audio_recording` |
| `MediaEdge::push_pcm_chunk` | `med_media_edge_push_pcm_chunk` |
| `MediaEdge::drain_pcm_tap` | `med_media_edge_drain_pcm_tap` |
| `MediaEdge::stop_recording` | `med_media_edge_stop_recording` |
| `MediaEdge::capture_photo` | `med_media_edge_capture_photo` |
| `MediaEdge::temp_file_count` | `med_media_edge_temp_file_count` |
| `MediaEdge::destroy` | `med_media_edge_destroy` |
| `MediaEdge::is_destroyed` | `med_media_edge_is_destroyed` |
| `UnboundMediaEdge` | `med_unbound_media_edge` |
| `UnboundMediaEdge::start_audio_recording` | `med_unbound_media_edge_start_audio_recording` |
| `UnboundMediaEdge::push_pcm_chunk` | `med_unbound_media_edge_push_pcm_chunk` |
| `UnboundMediaEdge::drain_pcm_tap` | `med_unbound_media_edge_drain_pcm_tap` |
| `UnboundMediaEdge::stop_recording` | `med_unbound_media_edge_stop_recording` |
| `UnboundMediaEdge::capture_photo` | `med_unbound_media_edge_capture_photo` |
| `UnboundMediaEdge::temp_file_count` | `med_unbound_media_edge_temp_file_count` |
| `UnboundMediaEdge::destroy` | `med_unbound_media_edge_destroy` |
| `UnboundMediaEdge::is_destroyed` | `med_unbound_media_edge_is_destroyed` |
| `MediaNativeHost` | `med_media_native_host` |
| `MediaNativeHost::new` | `med_media_native_host_new` |
| `MediaNativeHost::edge` | `med_media_native_host_edge` |
| `MediaNativeHost::is_destroyed` | `med_media_native_host_is_destroyed` |
| `MediaNativeHost::last_audio_path` | `med_media_native_host_last_audio_path` |
| `MediaNativeHost::last_photo_path` | `med_media_native_host_last_photo_path` |
| `MediaNativeHost::set_clock` | `med_media_native_host_set_clock` |
| `MediaNativeHost::start_audio_recording` | `med_media_native_host_start_audio_recording` |
| `MediaNativeHost::push_pcm_chunk` | `med_media_native_host_push_pcm_chunk` |
| `MediaNativeHost::drain_pcm_tap` | `med_media_native_host_drain_pcm_tap` |
| `MediaNativeHost::stop_audio_recording` | `med_media_native_host_stop_audio_recording` |
| `MediaNativeHost::take_photo` | `med_media_native_host_take_photo` |
| `MediaNativeHost::destroy` | `med_media_native_host_destroy` |
| `MediaNativeHost::run_canonical_scenario` | `med_media_native_host_run_canonical_scenario` |

