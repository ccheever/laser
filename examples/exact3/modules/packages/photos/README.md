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

## Reproduction

Source the lane environment first. Use the pinned Rust tree and toolchain, offline Cargo dependencies, Python 3, Node, clang and the Lean checker. The package script delegates to the shared driver in `../media/oracle`. It builds in CARGO_TARGET_DIR, locks a disposable copy of RUST_TREE, runs the reference tests and records Rust answers. It replays the cases on three test arms and wasm32, injects the named faults, replaces only the package implementation in the copy and compares passing test names and test source bytes before running exact-module-registry. It writes `evidence.json` after all checks succeed. Use `./check.sh mutate` for a separate deterministic kmutate sample of four faults per implementation file against `oracle/vectors.txt`. Its output is `oracle/kmutate.tsv`. Run `./check.sh bench` for the raw seven-pair baseline in `oracle/baseline.json`.

The shared harness adds 209 lines of Python for the audit driver, 17 for the mutation replay and 12 of JavaScript for wasm32. Each launcher is eight lines. Use `./check.sh combined` to link all four packages with a single copy of each shared K file and run all four suites and the registry together. The combined output is in `../media/oracle/combined.json`.

Excluded scaffolding totals 235 lines of Rust oracle, 532 lines of Rust adapter (142 library and 390 native), and 21 lines of benchmark. The K-only refusal and state tests occupy 59 lines. Compiler-generated bindings are temporary.
