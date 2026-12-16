# @exact/photos in Laser K

Run `./check.sh` with LASER, LASER_LEAN_CHECK, CARGO_TARGET_DIR, LASER_CACHE_DIR and RUST_TREE set. The benchmark `./check.sh bench` compares MediaStore URI classification in alternating optimized pairs after warmup. Keep raw elapsed times and memory measurements. These are exploratory measurements.

## Interfaces and owners

The load session owns the live request set. The picker owns the policy, counter, attachment publication, cancellation order and cleanup requests. The host performs filesystem calls and lends paths. ModuleDoor owns admission, leases and grants. Reducers consume a borrowed session and durable checkpoint, then publish a new pair and an ordered effect list. The caller supplies backing storage and drops it at teardown. K determines logical size and which updates commit. Text loans are UTF-8. Indices are u32, clocks and byte totals u64.

The staging header stores session, generation, selection limit, published count, filename counter and destroyed bit. The MIME result packs the byte length in the low word and image, video, unsupported, size, short or invalid text in the high word (1–6). K appends PhAsset rows and ID bytes after file writes, and formats the complete array or DoorError from session state. The adapter holds the returned PathBuf and PickedAttachment values for borrowed reads. Wake loans store both FIFO cursors followed by request and lease pairs.

The driver joins the files in `order`, followed by the additional modules in `units/` and their shared imports. It removes import lines and expands tabs. This works for native and wasm32. No Rust sources generate package code or declarations. The schema operation returns a byte length or −1. Reducer input tags 1, 2 and 3 mean call, stimulus and stream tick. Other tags have no effect. Inputs include the compact, sorted JSON of each checkpoint component and payload. The result contains the replacement session and ordered effects. The original durable value is retained. Discard the output on 4294967295 (grow and retry) or 4294967294 (malformed input). A trap discards the unpublished step and leaves its charge unknown. Only the owner may construct or mutate a session header.

The adapter supplies storage, translates the public Rust types, uses serde to cross the typed JSON boundary and invokes the injected ModuleDoor and platform interfaces. The table includes these host bindings. Public constants in the adapter mirror the K declarations. See `coverage.csv` for the distinction between integrated evidence and ownership.

### lib.rs

| Rust item | K operation or layout |
|---|---|
| `native` | native.lsrk |
| `PACKAGE_ID` | ph_declaration.package_id |
| `MediaKind` | ph_mime and ph_validate_android_media_uri tags 1 and 2 |
| `PhotosError` | ph_load, ph_mime, ph_stage, ph_message and host I/O error |
| `validate_android_media_uri` | ph_scan and ph_validate_android_media_uri |
| `PhotosSession` | ph_requests manages queue growth and the sorted load set |
| `PhotosSession::begin_load` | ph_requests op 1 |
| `PhotosSession::cancel_load` | ph_requests op 2 |
| `PhotosSession::in_flight_count` | ph_load count at word 1 |
| `PhotosSession::destroy` | ph_requests op 4 |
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
| `PickedAttachment` | ph_publish and ph_settle with host materialization |
| `validate_mime_and_size` | ph_trim_part and ph_mime |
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
| `NativePhotosHost::destroy` | ph_stage op 5 and ph_requests op 4 with host file cleanup |

## Native protocol

ph_call decides whether to admit, queue, resume, deliver or fail a request. ph_cleanup issues cancellations and removal requests by slot. The binding holds PathBuf and PickedAttachment values while K owns the indices. A one-item test checks a zero count raised to one, publication on write completion and refusal at the limit. The Swift source assertions run on Linux. The additional iOS simulator typecheck under cfg(macos) requires xcrun.

Rust still implements generic serde for MediaKind, PickPolicy, PickedAttachment. These public trait implementations can receive arbitrary downstream serializers and visitors. The affected source rows remain partial.

## Large fields

The shared adapter lends at most 65,536 bytes of UTF-8 per part. For a bounded vocabulary or length refusal K sees a validated first part that already exceeds the maximum. Opaque long JSON strings and keys use escaped handles. The host expands only the handles selected by K. The compact structural JSON and each ordinary array loan still use u32 offsets.

K trims MIME over multiple loans using 64-bit offsets and folds unsupported text in pieces. K compacts each decimal URI run across chunks before applying the MediaStore grammar. Tests cover Unicode whitespace, a long unsupported MIME string, a 262,216-byte URI, a bad suffix, a long asset ID and an offset above 2³².

## Reproduction

On macOS, e7 requires the iPhoneSimulator SDK. When Command Line Tools is the default, select full Xcode for this invocation with `DEVELOPER_DIR=/Applications/Xcode.app/Contents/Developer ./check.sh`.

Set `LASER`, `LASER_LEAN_CHECK` and `K_PIN` from the pinned compiler environment. Select `CARGO_TARGET_DIR` and `LASER_CACHE_DIR` outside the sources. The shared driver in `../media/oracle` uses Python 3, clang, Node, a wasm linker and Cargo. For the Rust comparison use the pinned `RUSTUP_TOOLCHAIN`, cached offline dependencies and `RUST_TREE` or `EXACT3_BASE`. A Rust tree without Git metadata also needs `EXACT3_PIN`.

Run `./check.sh k` with `RUST_TREE` unset for the native library, Lean verification and wasm32 build. It uses the committed K sources and writes `k-only.json`. A toolchain linker lookup may use `rustc --print target-libdir`.

Run `./check.sh` for the full check. It verifies vendored Base bytes, runs a generated differential against the original crate, regenerates the Rust vectors in scratch and checks the exact bytes against `oracle/vectors.txt`. The replay runs on three Laser arms and Node wasm32. Each named fault must fail its selected test. The original package tests must fail twice, once with native K calls disabled and once with all K calls disabled. The successful run must reach the expected package entries. The driver changes one successful binding result per original suite run. Each run must identify the changed result in at least one failing original test. See rung3.wrong_answer_controls in evidence.json. The driver checks the compiler pin and requires a complete version 2 report for each Laser test file. The successful package and registry runs record K entry counts in `evidence.json`. The integration call graph bounds what those entry points can reach. It does not establish that every conditional branch ran.

`./check.sh generated` runs the seeded comparison after building. `./check.sh mutate` uses seed 1 and up to 40 mutations per local implementation file. Each unchanged copy runs the full committed replay. The fast stage selects tests whose call graph reaches the edit. Survivors face the whole committed replay. `oracle/kmutate.tsv` preserves the fresh discovery run. `oracle/mutations` pairs named tests with source edits. `mutation-survivors.tsv` explains equivalent changes and pins their source hashes.

The two post-discovery MIME tests in oracle/regressions.lsrk run on all four replay arms and as named faults. Their SHA-256 is recorded separately in evidence.json. The full check verifies oracle/mutation-pins.tsv against the pin, source, joined local units and order, vendor tree, private tests, vectors, replay scripts and result rows. Group hashes cover sorted paths and SHA-256 digests. See ../media/oracle/sweep.py. Each discovery survivor is listed in `oracle/resolutions.tsv` with the failing test name or equivalence reference. The suffix `_faultN` is the zero-based row in `oracle/mutations`. Where the discovery tool omitted the operator column, the named gate can test several positions on the same line. A timed-out mutation is recorded separately. The Node runner now stops a looping WebAssembly replay after 60 seconds.

`./check.sh bench` measures seven alternating optimized pairs after warmup. On macOS it reads peak bytes from BSD time, and on Linux it reads KiB from GNU time. `TIME_BIN` can select the executable. `./check.sh combined` tests all four packages and the registry linked together.

All outputs go under `$CARGO_TARGET_DIR/audit_photos` or `$CARGO_TARGET_DIR/audit_combined` for the combined run. The driver never refreshes the tracked copies. To retain a successful run, copy `evidence.json` to the package root and `baseline.json` to `oracle/`. The combined report belongs in `../media/oracle/combined.json`.

Excluded scaffolding includes 382 package-specific Rust oracle lines, 652 Rust adapter lines, 21 benchmark lines, 269 private K test lines, 16 post-discovery K test lines and 5 launcher lines. The four packages share 704 Python lines, 20 JavaScript lines, 94 Rust template lines and 135 Rust lines for chunk transport. Generated bindings stay in build storage.


## Additional unit checks

The original discovery vectors and file hashes are unchanged. Each new K file has a matching directory under `oracle/`. Its `cases.lsrk` is the discovery corpus. The regular check also runs any `regressions.lsrk` and appends any `compare.rs` to the unmodified Rust comparison executable. It checks the stored discovery inputs and result hashes, including dependencies.

For a changed unit, run `./check.sh mutate NAME` with its file stem. This stages only that file as editable, with the original kernel and imported units as prerequisites. It writes the two TSV files below the package audit directory in CARGO_TARGET_DIR. A survivor makes discovery exit nonzero. Review each survivor, add a regression or explain equivalence and keep the original discovery output with its pin. Shared Debug escaping is swept once under Media. The committed endpoint bytes are reproducible with the pinned rustc and `../media/oracle/debug/table.rs`.
