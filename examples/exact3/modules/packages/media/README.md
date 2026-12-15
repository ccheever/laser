# @exact/media in Laser K

Run `./check.sh` with LASER, LASER_LEAN_CHECK, CARGO_TARGET_DIR, LASER_CACHE_DIR and RUST_TREE set. The benchmark `./check.sh bench` compares recording start and stop in alternating optimized pairs after warmup. Keep raw elapsed times and memory measurements. These are exploratory measurements.

## Interfaces and owners

The capture session owns tracks, timestamps, producer and delivery sequence numbers, the PCM ring and gap. The native session owns clock and published path slots. The host supplies filesystem operations, entropy and capture callbacks. ModuleDoor owns admission, leases and grants. Reducers consume a borrowed session and durable checkpoint, then publish a new pair and an ordered effect list. The caller supplies backing storage and drops it at teardown. K determines logical size and which updates commit. Text loans are UTF-8. Indices are u32, clocks and byte totals u64.

The header carries destroyed, active, track flags, codec, start, capacity, head, live count, producer and delivery cursors, and first and last loss. On stop, the codec and start slots hold fragmentation and duration. Drain emits eight words per gap or item. K refuses a short destination before advancing the cursors. The adapter retains two PathBuf values and executes file commands with host entropy and an exclusive create.

The driver joins the files in `order` after removing import lines and expanding tabs. This works for native and wasm32. No Rust sources generate package code or declarations. The schema operation returns a byte length or −1. Reducer input tags 1, 2 and 3 mean call, stimulus and stream tick. Other tags have no effect. Inputs include the compact, sorted JSON of each checkpoint component and payload. The result contains the replacement session and ordered effects. The original durable value is retained. Discard the output on 4294967295 (grow and retry) or 4294967294 (malformed input). A trap discards the unpublished step and leaves its charge unknown. Only the owner may construct or mutate a session header.

The adapter supplies storage, translates the public Rust types, uses serde to cross the typed JSON boundary and invokes the injected ModuleDoor and platform interfaces. The table includes these host bindings. Public constants in the adapter mirror the K declarations. See `coverage.csv` for the distinction between integrated evidence and ownership.

### lib.rs

| Rust item | K operation or layout |
|---|---|
| `native` | native.lsrk |
| `PACKAGE_ID` | med_declaration.package_id |
| `AudioCodec` | med_capture word 4 and med_admission codec tag |
| `PcmChunk` | med_push and med_item five fields |
| `RecordingOutput` | med_capture words 2–5, med_metadata and med_recording_json |
| `MediaError` | med_capture status, med_host and med_message |
| `CaptureSession` | med_capture header and six-word ring slots |
| `CaptureSession::new` | med_capture op 0 |
| `CaptureSession::start_recording` | med_capture op 1 |
| `CaptureSession::push_pcm_chunk` | med_push |
| `CaptureSession::drain_pcm_tap` | med_drain |
| `CaptureSession::stop_recording` | med_capture op 2 |
| `CaptureSession::destroy` | med_capture op 3 |
| `schema` | med_schema |
| `PCM_TAP_CAPACITY` | med_initial and med_step fallback 32 |
| `MediaReducer` | med_initial and med_step |
| `MediaReducer::initial_state` | med_initial |
| `MediaReducer::step` | med_step |

### native.rs

| Rust item | K operation or layout |
|---|---|
| `MAX_RECORDING_DURATION_MS` | med_duration_limit |
| `MAX_CAPTURE_BYTES` | med_file event 0 cap 67108864 |
| `create_unique_capture_file` | med_file, med_nonce, med_filename and host file operations |
| `MediaEdge` | Injected platform callbacks, unbound mapping below |
| `MediaEdge::start_audio_recording` | Host callback or med_bridge op 0 |
| `MediaEdge::push_pcm_chunk` | Host callback or med_bridge op 3 |
| `MediaEdge::drain_pcm_tap` | Host callback or med_bridge op 7 |
| `MediaEdge::stop_recording` | Host callback or med_bridge op 1 |
| `MediaEdge::capture_photo` | Host callback or med_bridge op 2 |
| `MediaEdge::temp_file_count` | Host callback or med_bridge op 6 |
| `MediaEdge::destroy` | Host callback or med_bridge op 4 |
| `MediaEdge::is_destroyed` | Host callback or med_bridge op 5 |
| `UnboundMediaEdge` | med_bridge and med_unbound |
| `UnboundMediaEdge::start_audio_recording` | med_bridge op 0 |
| `UnboundMediaEdge::push_pcm_chunk` | med_bridge op 3 |
| `UnboundMediaEdge::drain_pcm_tap` | med_bridge op 7 |
| `UnboundMediaEdge::stop_recording` | med_bridge op 1 |
| `UnboundMediaEdge::capture_photo` | med_bridge op 2 |
| `UnboundMediaEdge::temp_file_count` | med_bridge op 6 |
| `UnboundMediaEdge::destroy` | med_bridge op 4 |
| `UnboundMediaEdge::is_destroyed` | med_bridge op 5 |
| `MediaNativeHost` | med_host clock and publication flags plus host path storage |
| `MediaNativeHost::new` | Zeroed state and injected edge |
| `MediaNativeHost::edge` | Borrowed host edge |
| `MediaNativeHost::is_destroyed` | Edge query via med_bridge 5 when unbound |
| `MediaNativeHost::last_audio_path` | med_host word 1 and host path 0 |
| `MediaNativeHost::last_photo_path` | med_host word 2 and host path 1 |
| `MediaNativeHost::set_clock` | med_host event 0 |
| `MediaNativeHost::start_audio_recording` | med_admission and med_host op 0 |
| `MediaNativeHost::push_pcm_chunk` | Edge push via med_bridge 3 when unbound |
| `MediaNativeHost::drain_pcm_tap` | Edge drain via med_bridge 7 when unbound |
| `MediaNativeHost::stop_audio_recording` | med_host op 1 and med_recording_json |
| `MediaNativeHost::take_photo` | med_host op 2 and med_text 24 or 25 |
| `MediaNativeHost::destroy` | Edge and Door teardown, med_bridge 4 when unbound |
| `MediaNativeHost::run_canonical_scenario` | med_scenario |

## Native protocol

med_request retains the pending capture operation, publication state and error choice. med_file issues directory, open, write and remove requests. The host executes those calls and lends the resulting handles and paths. med_fields updates only last in an existing gap object. Absent fields and extra metadata survive the round trip. The checkpoint decoder accepts the struct and five-slot forms of a chunk.

Rust still implements generic serde for AudioCodec, PcmChunk, RecordingOutput. These public trait implementations can receive arbitrary downstream serializers and visitors. The affected source rows remain partial.

## Reproduction

Use the pinned environment with LASER, LASER_LEAN_CHECK, K_PIN, EXACT3_PIN and the offline Rust dependencies. RUST_TREE selects the reference checkout and defaults to EXACT3_BASE outside a lane. CARGO_TARGET_DIR and LASER_CACHE_DIR select build storage. The shared driver in ../media/oracle uses Python 3, clang, Node and Cargo. No step writes into the reference tree.

Run `./check.sh` to verify the vendored Base files, build native and wasm32, run the generated differential, harvest the unmodified Rust vectors and compare the K replay on all four targets. The named faults get separate copies of the affected call paths. The driver verifies every failing test name, checks that bypassing K fails the unmodified Rust suite and runs the package and exact-module-registry with the K adapter. Only a successful run writes evidence.json.

Use `./check.sh generated` for just the seeded differential after the builds. Use `./check.sh mutate` to sample four kmutate faults per local implementation file with seed 1. It runs the committed tests reachable from each changed definition in a temporary copy. An unchanged copy must first pass the whole replay. Raw results go to oracle/kmutate.tsv. Use `./check.sh bench` for seven timed pairs in oracle/baseline.json and `./check.sh combined` for all four packages and the registry in one link. The combined evidence is in ../media/oracle/combined.json.

The excluded scaffolding comprises 408 package-specific Rust oracle lines, 607 Rust adapter lines (212 library and 395 native), 31 benchmark lines, 162 private K test lines and 12 launcher lines. The shared harness adds 388 Python lines, 12 JavaScript lines and 77 Rust template lines. Generated bindings stay in build storage.
