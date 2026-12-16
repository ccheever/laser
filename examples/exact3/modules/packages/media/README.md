# @exact/media in Laser K

Run `./check.sh` with LASER, LASER_LEAN_CHECK, CARGO_TARGET_DIR, LASER_CACHE_DIR and RUST_TREE set. The benchmark `./check.sh bench` compares recording start and stop in alternating optimized pairs after warmup. Keep raw elapsed times and memory measurements. These are exploratory measurements.

## Interfaces and owners

The capture session owns tracks, timestamps, producer and delivery sequence numbers, the PCM ring and gap. The native session owns clock and published path slots. The host supplies filesystem operations, entropy and capture callbacks. ModuleDoor owns admission, leases and grants. Reducers consume a borrowed session and durable checkpoint, then publish a new pair and an ordered effect list. The caller supplies backing storage and drops it at teardown. K determines logical size and which updates commit. Text loans are UTF-8. Indices are u32, clocks and byte totals u64.

The header carries destroyed, active, track flags, codec, start, capacity, head, live count, producer and delivery cursors, and first and last loss. On stop, the codec and start slots hold fragmentation and duration. MedSlot stores a producer sequence and a MedSample. The adapter lends slots as an editable slice. med_offer calculates the next length and moves a wrapped suffix after growth. med_take consumes the user budget across multiple MedDelivery output slices. A zero user budget still delivers one record. A destroyed session refuses new pushes and can drain the retained records. The earlier flat med_push and med_drain entry points retain their replay tests. The adapter retains two PathBuf values and executes file commands with host entropy and an exclusive create.

The driver joins the files in `order`, followed by the additional modules in `units/` and their shared imports. It removes import lines and expands tabs. This works for native and wasm32. No Rust sources generate package code or declarations. The schema operation returns a byte length or −1. Reducer input tags 1, 2 and 3 mean call, stimulus and stream tick. Other tags have no effect. Inputs include the compact, sorted JSON of each checkpoint component and payload. The result contains the replacement session and ordered effects. The original durable value is retained. Discard the output on 4294967295 (grow and retry) or 4294967294 (malformed input). A trap discards the unpublished step and leaves its charge unknown. Only the owner may construct or mutate a session header.

The adapter supplies storage, translates the public Rust types, uses serde to cross the typed JSON boundary and invokes the injected ModuleDoor and platform interfaces. The table includes these host bindings. Public constants in the adapter mirror the K declarations. See `coverage.csv` for the distinction between integrated evidence and ownership.

### lib.rs

| Rust item | K operation or layout |
|---|---|
| `native` | native.lsrk |
| `PACKAGE_ID` | med_declaration.package_id |
| `AudioCodec` | med_capture word 4 and med_admission codec tag |
| `PcmChunk` | MedSample and med_item five fields |
| `RecordingOutput` | med_capture words 2–5, med_metadata and med_recording_json |
| `MediaError` | med_capture status, med_host and med_edge_error |
| `CaptureSession` | med_capture header and MedSlot rows |
| `CaptureSession::new` | med_capture op 0 |
| `CaptureSession::start_recording` | med_capture op 1 |
| `CaptureSession::push_pcm_chunk` | med_offer |
| `CaptureSession::drain_pcm_tap` | med_take |
| `CaptureSession::stop_recording` | med_capture op 2 |
| `CaptureSession::destroy` | med_capture op 3 |
| `schema` | med_schema |
| `PCM_TAP_CAPACITY` | med_initial and med_step fallback 32 |
| `MediaReducer` | med_initial and med_step |
| `MediaReducer::initial_state` | med_initial |
| `MediaReducer::step` | med_profile_step with the build profile, med_step for checked calls |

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

### Checkpoint failures

`med_profile_step` reports refusals relative to `u32::MAX`. Offset 0 means short output and 1 means malformed input. Offsets 2, 5, 6, 7, 8 and 9 identify invalid writes to `recording`, `pendingGap.last`, `recordedBoxes`, `pcmCapacity`, `nextProducerSeq` and `pcmRing`. Offsets 3 and 4 identify checked addition and subtraction overflow. med_index_error identifies the offending parent and writes the full panic text. The Rust binding raises that text. With overflow checks disabled, counter arithmetic wraps. Discard every refused output before retry or propagation. `oracle/refusals.rs` compares both ordinary results and caught panics against the original in the debug profile. The driver also crosses overflow checks with the opposite debug-assertion setting and checks caller-visible state. The generated release comparison exercises wrapping.

K renders the complete MediaError message, including Debug escapes, from the status and variant. The adapter lends scalar-aligned pieces of the detail and retains host PathBuf values for the two borrowed path accessors.

## Large fields

The shared adapter lends at most 65,536 bytes of UTF-8 per part. For a bounded vocabulary or length refusal K sees a validated first part that already exceeds the maximum. Opaque long JSON strings and keys use escaped handles. The host expands only the handles selected by K. The compact structural JSON and each ordinary array loan still use u32 offsets.

The host lends short prefix and extension markers to med_filename and expands the returned bytes with the original UTF-8 pieces. The shared test compares a long filename failure. PCM drains use at most 4,096 output rows per loan. The test checks one gap and all 8,200 retained chunks.

## Reproduction

Set `LASER`, `LASER_LEAN_CHECK` and `K_PIN` from the pinned compiler environment. Select `CARGO_TARGET_DIR` and `LASER_CACHE_DIR` outside the sources. The shared driver in `../media/oracle` uses Python 3, clang, Node, a wasm linker and Cargo. For the Rust comparison use the pinned `RUSTUP_TOOLCHAIN`, cached offline dependencies and `RUST_TREE` or `EXACT3_BASE`. A Rust tree without Git metadata also needs `EXACT3_PIN`.

Run `./check.sh k` with `RUST_TREE` unset for the native library, Lean verification and wasm32 build. It uses the committed K sources and writes `k-only.json`. A toolchain linker lookup may use `rustc --print target-libdir`.

Run `./check.sh` for the full check. It verifies vendored Base bytes, runs a generated differential against the original crate, regenerates the Rust vectors in scratch and checks the exact bytes against `oracle/vectors.txt`. The replay runs on three Laser arms and Node wasm32. Each named fault must fail its selected test. The original package tests must fail twice, once with native K calls disabled and once with all K calls disabled. The successful run must reach the expected package entries. The driver changes one successful binding result per original suite run. Each run must identify the changed result in at least one failing original test. See rung3.wrong_answer_controls in evidence.json. The driver checks the compiler pin and requires a complete version 2 report for each Laser test file. The successful package and registry runs record K entry counts in `evidence.json`. The integration call graph bounds what those entry points can reach. It does not establish that every conditional branch ran.

`./check.sh generated` runs the seeded comparison after building. `./check.sh mutate` uses seed 1 and up to 40 mutations per local implementation file. Each unchanged copy runs the full committed replay. The fast stage selects tests whose call graph reaches the edit. Survivors face the whole committed replay. `oracle/kmutate.tsv` preserves the fresh discovery run. `oracle/mutations` pairs named tests with source edits. `mutation-survivors.tsv` explains equivalent changes and pins their source hashes.

The full check verifies oracle/mutation-pins.tsv against the pin, source, joined local units and order, vendor tree, private tests, vectors, replay scripts and result rows. Group hashes cover sorted paths and SHA-256 digests. See ../media/oracle/sweep.py. Each discovery survivor is listed in `oracle/resolutions.tsv` with the failing test name or equivalence reference. The suffix `_faultN` is the zero-based row in `oracle/mutations`. Where the discovery tool omitted the operator column, the named gate can test several positions on the same line. A timed-out mutation is recorded separately. The Node runner now stops a looping WebAssembly replay after 60 seconds.

`./check.sh bench` measures seven alternating optimized pairs after warmup. On macOS it reads peak bytes from BSD time, and on Linux it reads KiB from GNU time. `TIME_BIN` can select the executable. `./check.sh combined` tests all four packages and the registry linked together.

All outputs go under `$CARGO_TARGET_DIR/audit_media` or `$CARGO_TARGET_DIR/audit_combined` for the combined run. The driver never refreshes the tracked copies. To retain a successful run, copy `evidence.json` to the package root and `baseline.json` to `oracle/`. The combined report belongs in `../media/oracle/combined.json`.

Excluded scaffolding includes 577 package-specific Rust oracle lines, 659 Rust adapter lines, 31 benchmark lines, 377 private K test lines and 5 launcher lines. The four packages share 704 Python lines, 20 JavaScript lines, 94 Rust template lines and 135 Rust lines for chunk transport. Generated bindings stay in build storage.


## Additional unit checks

The original discovery vectors and file hashes are unchanged. Each new K file has a matching directory under `oracle/`. Its `cases.lsrk` is the discovery corpus. The regular check also runs any `regressions.lsrk` and appends any `compare.rs` to the unmodified Rust comparison executable. It checks the stored discovery inputs and result hashes, including dependencies.

For a changed unit, run `./check.sh mutate NAME` with its file stem. This stages only that file as editable, with the original kernel and imported units as prerequisites. It writes the two TSV files below the package audit directory in CARGO_TARGET_DIR. A survivor makes discovery exit nonzero. Review each survivor, add a regression or explain equivalence and keep the original discovery output with its pin. Shared Debug escaping is swept once under Media. The committed endpoint bytes are reproducible with the pinned rustc and `../media/oracle/debug/table.rs`.
