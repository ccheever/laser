# @exact/photos in Laser K

Run `./check.sh` with LASER, LASER_LEAN_CHECK, CARGO_TARGET_DIR, LASER_CACHE_DIR and RUST_TREE set. The benchmark `./check.sh bench` compares MediaStore URI classification in alternating optimized pairs after warmup. Keep raw elapsed times and memory measurements. These are exploratory measurements.

## Interfaces and owners

The load session owns the live request set. The picker owns the policy, counter, attachment publication, cancellation order and cleanup requests. The host performs filesystem calls and lends paths. ModuleDoor owns admission, leases and grants. Reducers consume a borrowed session and durable checkpoint, then publish a new pair and an ordered effect list. The caller supplies backing storage and drops it at teardown. K determines logical size and which updates commit. Text loans are UTF-8. Indices are u32, clocks and byte totals u64.

The table names the planned K operations and wire layouts. Fields and variants travel with their enclosing type. See coverage.csv for implementation status.

### lib.rs

| Rust item | K operation or layout |
|---|---|
| `native` | `ph_native` |
| `PACKAGE_ID` | `ph_package_id` |
| `MediaKind` | `ph_media_kind` |
| `PhotosError` | `ph_photos_error` |
| `validate_android_media_uri` | `ph_validate_android_media_uri` |
| `PhotosSession` | `ph_photos_session` |
| `PhotosSession::begin_load` | `ph_photos_session_begin_load` |
| `PhotosSession::cancel_load` | `ph_photos_session_cancel_load` |
| `PhotosSession::in_flight_count` | `ph_photos_session_in_flight_count` |
| `PhotosSession::destroy` | `ph_photos_session_destroy` |
| `schema` | `ph_schema` |
| `PhotosReducer` | `ph_photos_reducer` |
| `PhotosReducer::initial_state` | `ph_photos_reducer_initial_state` |
| `PhotosReducer::step` | `ph_photos_reducer_step` |

### native.rs

| Rust item | K operation or layout |
|---|---|
| `DoorCallOutcome` | `ph_door_call_outcome` |
| `Woken` | `ph_woken` |
| `MAX_SCHEMA_SELECTION` | `ph_max_schema_selection` |
| `DEFAULT_MAX_FILE_BYTES` | `ph_default_max_file_bytes` |
| `ALLOWED_IMAGE_MIMES` | `ph_allowed_image_mimes` |
| `ALLOWED_VIDEO_MIMES` | `ph_allowed_video_mimes` |
| `PickPolicy` | `ph_pick_policy` |
| `PickPolicy::default` | `ph_pick_policy_default` |
| `PickedAttachment` | `ph_picked_attachment` |
| `validate_mime_and_size` | `ph_validate_mime_and_size` |
| `NativePhotosHost` | `ph_native_photos_host` |
| `NativePhotosHost::new` | `ph_native_photos_host_new` |
| `NativePhotosHost::session_id` | `ph_native_photos_host_session_id` |
| `NativePhotosHost::generation` | `ph_native_photos_host_generation` |
| `NativePhotosHost::is_destroyed` | `ph_native_photos_host_is_destroyed` |
| `NativePhotosHost::staging_dir` | `ph_native_photos_host_staging_dir` |
| `NativePhotosHost::staged_attachments` | `ph_native_photos_host_staged_attachments` |
| `NativePhotosHost::stage_picked_bytes` | `ph_native_photos_host_stage_picked_bytes` |
| `NativePhotosHost::call_through_door` | `ph_native_photos_host_call_through_door` |
| `NativePhotosHost::drain_woken` | `ph_native_photos_host_drain_woken` |
| `NativePhotosHost::take_resumed` | `ph_native_photos_host_take_resumed` |
| `NativePhotosHost::cancel_queued` | `ph_native_photos_host_cancel_queued` |
| `NativePhotosHost::destroy_through_door` | `ph_native_photos_host_destroy_through_door` |
| `NativePhotosHost::destroy` | `ph_native_photos_host_destroy` |

