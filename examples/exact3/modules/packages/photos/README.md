# @exact/photos in Laser K

Run `./check.sh` with LASER, LASER_LEAN_CHECK, CARGO_TARGET_DIR, LASER_CACHE_DIR and RUST_TREE set. The benchmark `./check.sh bench` compares MediaStore URI classification in alternating optimized pairs after warmup. Keep raw elapsed times and memory measurements. These are exploratory measurements.

## Interfaces and owners

The load session owns the live request set. The picker owns the policy, counter, attachment publication, cancellation order and cleanup requests. The host performs filesystem calls and lends paths. ModuleDoor owns admission, leases and grants. Reducers consume a borrowed session and durable checkpoint, then publish a new pair and an ordered effect list. The caller supplies backing storage and drops it at teardown. K determines logical size and which updates commit. Text loans are UTF-8. Indices are u32, clocks and byte totals u64.

The staging header stores session, generation, selection limit, published count, filename counter and destroyed bit. The MIME result packs the byte length in the low word and image, video, unsupported, size, short or invalid text in the high word (1–6). The adapter holds the returned PathBuf and PickedAttachment values for borrowed reads. Wake loans store both FIFO cursors followed by request and lease pairs.

The driver joins the files in `order` after removing import lines and expanding tabs. This works for native and wasm32. No Rust sources generate package code or declarations. The schema operation returns a byte length or −1. Reducer input tags 1, 2 and 3 mean call, stimulus and stream tick. Other tags have no effect. Inputs include the compact, sorted JSON of each checkpoint component and payload. The result contains the replacement session and ordered effects. The original durable value is retained. Discard the output on 4294967295 (grow and retry) or 4294967294 (malformed input). A trap discards the unpublished step and leaves its charge unknown. Only the owner may construct or mutate a session header.

The adapter supplies storage, translates the public Rust types, uses serde to cross the typed JSON boundary and invokes the injected ModuleDoor and platform interfaces. The table includes these host bindings. Public constants in the adapter mirror the K declarations. See `coverage.csv` for the distinction between integrated evidence and ownership.

### lib.rs

| Rust item | K operation or layout |
|---|---|
| `native` | native.lsrk |
| `PACKAGE_ID` | ph_declaration.package_id |
| `MediaKind` | ph_mime and ph_validate_android_media_uri tags 1 and 2 |
| `PhotosError` | ph_load, ph_mime, ph_stage, ph_message and host I/O error |
| `validate_android_media_uri` | ph_validate_android_media_uri |
| `PhotosSession` | ph_load flag and sorted request set |
| `PhotosSession::begin_load` | ph_load op 1 |
| `PhotosSession::cancel_load` | ph_load op 2 |
| `PhotosSession::in_flight_count` | ph_load count at word 1 |
| `PhotosSession::destroy` | ph_load op 4 |
| `schema` | ph_schema |
| `PhotosReducer` | ph_initial and ph_step |
| `PhotosReducer::initial_state` | ph_initial |
| `PhotosReducer::step` | ph_step |

### native.rs

| Rust item | K operation or layout |
|---|---|
| `DoorCallOutcome` | ph_operation and ph_queue plus Door admission result |
| `Woken` | ph_wakes pairs |
| `MAX_SCHEMA_SELECTION` | ph_stage op 0 cap 64 |
| `DEFAULT_MAX_FILE_BYTES` | ph_default word 1 |
| `ALLOWED_IMAGE_MIMES` | ph_format tag 1 |
| `ALLOWED_VIDEO_MIMES` | ph_format tag 2 |
| `PickPolicy` | ph_default four-word policy |
| `PickPolicy::default` | ph_default |
| `PickedAttachment` | ph_stage and ph_asset_json with host materialization |
| `validate_mime_and_size` | ph_mime |
| `NativePhotosHost` | ph_stage, ph_queue and ph_result |
| `NativePhotosHost::new` | ph_stage op 0 |
| `NativePhotosHost::session_id` | ph_stage word 0 |
| `NativePhotosHost::generation` | ph_stage word 1 |
| `NativePhotosHost::is_destroyed` | ph_stage word 5 |
| `NativePhotosHost::staging_dir` | ph_stage directory name joined by host |
| `NativePhotosHost::staged_attachments` | ph_stage count and borrowed host array |
| `NativePhotosHost::stage_picked_bytes` | ph_stage, ph_load, ph_mime and ph_next |
| `NativePhotosHost::call_through_door` | ph_operation, ph_queue and ph_asset_json with Door callbacks |
| `NativePhotosHost::drain_woken` | ph_wakes, ph_forward and ph_result |
| `NativePhotosHost::take_resumed` | ph_result take |
| `NativePhotosHost::cancel_queued` | ph_queue remove and Door cancellation |
| `NativePhotosHost::destroy_through_door` | ph_queue minimum, remove, ph_forward and host cancellation |
| `NativePhotosHost::destroy` | ph_stage op 5 and ph_load op 4 with host file cleanup |

## Native protocol

ph_call decides whether to admit, queue, resume, deliver or fail a request. ph_cleanup issues cancellations and removal requests by slot. The binding holds PathBuf and PickedAttachment values while K owns the indices. A one-item test checks a zero count raised to one, publication on write completion and refusal at the limit. The Swift source assertions run on Linux. The additional iOS simulator typecheck under cfg(macos) requires xcrun.

Rust still implements generic serde for MediaKind, PickPolicy, PickedAttachment. These public trait implementations can receive arbitrary downstream serializers and visitors. The affected source rows remain partial.

## Reproduction

Use the pinned environment with LASER, LASER_LEAN_CHECK, K_PIN, EXACT3_PIN and the offline Rust dependencies. RUST_TREE selects the reference checkout and defaults to EXACT3_BASE outside a lane. CARGO_TARGET_DIR and LASER_CACHE_DIR select build storage. The shared driver in ../media/oracle uses Python 3, clang, Node and Cargo. No step writes into the reference tree.

Run `./check.sh` to verify the vendored Base files, build native and wasm32, run the generated differential, harvest the unmodified Rust vectors and compare the K replay on all four targets. The named faults get separate copies of the affected call paths. The driver verifies every failing test name, checks that bypassing K fails the unmodified Rust suite and runs the package and exact-module-registry with the K adapter. Only a successful run writes evidence.json.

Use `./check.sh generated` for just the seeded differential after the builds. Use `./check.sh mutate` to sample four kmutate faults per local implementation file with seed 1. It runs the committed tests reachable from each changed definition in a temporary copy. An unchanged copy must first pass the whole replay. Raw results go to oracle/kmutate.tsv. Use `./check.sh bench` for seven timed pairs in oracle/baseline.json and `./check.sh combined` for all four packages and the registry in one link. The combined evidence is in ../media/oracle/combined.json.

The excluded scaffolding comprises 325 package-specific Rust oracle lines, 595 Rust adapter lines (147 library and 448 native), 21 benchmark lines, 162 private K test lines and 12 launcher lines. The shared harness adds 388 Python lines, 12 JavaScript lines and 77 Rust template lines. Generated bindings stay in build storage.
