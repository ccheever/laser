# @exact/device in Laser K

Run `./check.sh` with LASER, LASER_LEAN_CHECK, CARGO_TARGET_DIR, LASER_CACHE_DIR and RUST_TREE set. The benchmark `./check.sh bench` compares battery normalization in alternating optimized pairs after warmup. Keep raw elapsed times and memory measurements. These are exploratory measurements.

## Interfaces and owners

The monitor owns two independent window deadlines, snapshots and settlement. The native session owns its monotonic clock, queued and waiting reads, replies and event log. The host supplies CPU and OS facts and the edge callbacks. ModuleDoor owns admission, leases and grants. Reducers consume a borrowed session and durable checkpoint, then publish a new pair and an ordered effect list. The caller supplies backing storage and drops it at teardown. K determines logical size and which updates commit. Text loans are UTF-8. Indices are u32, clocks and byte totals u64.

K converts the DevReading record to and from the monitor header. The header holds start time, clock mode, destruction, settlement, packed network, battery bits and flags, then two armed/deadline pairs. Network uses bits 0–2 for connection, 3–4 for optional reachability, 5 for data saving and 6 for expense. Request tables are a count and sorted pairs. Wake loans are head, tail and FIFO pairs. K numbers live replies densely from one. Taking a reply removes its ID and retargets the last handle to the vacated slot. The adapter materializes event values, moves the corresponding opaque reply with swap_remove and lends the projected fields to dev_finish for the pending HostReply pair. Logical reply length follows live requests and backing capacity follows their high-water mark.

The driver joins the files in `order`, followed by the additional modules in `units/` and their shared imports. It removes import lines and expands tabs. This works for native and wasm32. No Rust sources generate package code or declarations. The schema operation returns a byte length or −1. Reducer input tags 1, 2 and 3 mean call, stimulus and stream tick. Other tags have no effect. Inputs include the compact, sorted JSON of each checkpoint component and payload. The result contains the replacement session and ordered effects. The original durable value is retained. Discard the output on 4294967295 (grow and retry) or 4294967294 (malformed input). A trap discards the unpublished step and leaves its charge unknown. Only the owner may construct or mutate a session header.

The adapter supplies storage, translates the public Rust types, uses serde to cross the typed JSON boundary and invokes the injected ModuleDoor and platform interfaces. The table includes these host bindings. Public constants in the adapter mirror the K declarations. See `coverage.csv` for the distinction between integrated evidence and ownership.

### lib.rs

| Rust item | K operation or layout |
|---|---|
| `native` | native.lsrk |
| `PACKAGE_ID` | dev_declaration.package_id |
| `NETWORK_SETTLE_BOUND_MS` | dev_bound_ms |
| `ConnectionKind` | dev_network_state_json connection tag 0–4 |
| `NetworkSnapshot` | dev_monitor word 4 |
| `BatterySnapshot` | dev_battery and dev_monitor words 5–6 |
| `StaticDeviceInfo` | OS, architecture and dev_logical_cpus |
| `read_host_device_info` | Host OS, architecture and dev_logical_cpus |
| `normalize_android_battery` | dev_battery |
| `DeviceMonitorSession` | dev_monitor 11-word state |
| `DeviceMonitorSession::new` | dev_tick op 0 |
| `DeviceMonitorSession::push_network` | dev_tick op 1 |
| `DeviceMonitorSession::push_battery` | dev_tick op 2 |
| `DeviceMonitorSession::settled_network` | dev_tick op 3 |
| `DeviceMonitorSession::is_settled` | dev_tick op 4 |
| `DeviceMonitorSession::poll_network_clock` | dev_tick op 5 |
| `DeviceMonitorSession::poll_battery_clock` | dev_tick op 6 |
| `DeviceMonitorSession::network_armed_deadline` | dev_tick op 7 |
| `DeviceMonitorSession::destroy` | dev_tick op 8 |
| `DeviceMonitorSession::is_destroyed` | dev_tick op 9 |
| `schema` | dev_schema |
| `DeviceReducer` | dev_initial and dev_step |
| `DeviceReducer::initial_state` | dev_initial |
| `DeviceReducer::step` | dev_step |

### native.rs

| Rust item | K operation or layout |
|---|---|
| `DeviceEdge` | Host callback interface, implemented by the monitor |
| `DeviceEdge::read_info` | Host OS and CPU facts through dev_logical_cpus |
| `DeviceEdge::push_network` | dev_tick op 1 |
| `DeviceEdge::settled_network` | dev_tick op 3 |
| `DeviceEdge::poll_network_change` | dev_tick op 5 |
| `DeviceEdge::destroy` | dev_tick op 8 |
| `DeviceEdge::is_destroyed` | dev_tick op 9 |
| `RealDeviceEdge` | dev_monitor and host OS facts |
| `RealDeviceEdge::new` | dev_tick op 0 |
| `RealDeviceEdge::read_info` | Host OS and CPU facts through dev_logical_cpus |
| `RealDeviceEdge::push_network` | dev_tick op 1 |
| `RealDeviceEdge::settled_network` | dev_tick op 3 |
| `RealDeviceEdge::poll_network_change` | dev_tick op 5 |
| `RealDeviceEdge::destroy` | dev_tick op 8 |
| `RealDeviceEdge::is_destroyed` | dev_tick op 9 |
| `HostReply` | dev_route zero pending, dev_publish reply slot |
| `DeviceNativeHost` | dev_event, dev_route, dev_queue, dev_wakes and dev_publish |
| `DeviceNativeHost::new_real` | dev_tick op 0 and zeroed queues |
| `DeviceNativeHost::new` | Injected edge and empty queue loans |
| `DeviceNativeHost::advance_clock` | dev_event op 0 and edge poll |
| `DeviceNativeHost::observe_network` | dev_tick op 1 via edge |
| `DeviceNativeHost::emitted_network_changes` | dev_append writes DevEvent pages and a borrowed JSON projection |
| `DeviceNativeHost::is_destroyed` | Edge query, dev_tick op 9 |
| `DeviceNativeHost::awaiting_count` | dev_queue op 0 on awaiting |
| `DeviceNativeHost::take_reply` | dev_publish take |
| `DeviceNativeHost::get_info` | dev_command 1 and dev_route |
| `DeviceNativeHost::get_network` | dev_command 2 and dev_route |
| `DeviceNativeHost::settle_pending` | dev_queue ops 3 and 2 with edge read and Door delivery |
| `DeviceNativeHost::resume` | dev_wakes and dev_route event 2 with Door callbacks |
| `DeviceNativeHost::destroy` | dev_route event 4, dev_queue clear, edge and Door teardown |
| `DeviceNativeHost::run_canonical_scenario` | dev_script and dev_command |
| `device_info_json` | dev_device_info_json |
| `network_state_json` | dev_network_state_json |

## Native protocol

The dev_request frame keeps the action and request id while the edge or Door runs. dev_shift removes a complete pair at each step. dev_batch copies a complete pending batch before clearing it. A short loan leaves the live batch intact. A request woken during delivery goes into the next batch. K quotes raw OS and architecture strings with base_quote. The normalized battery level is compared by bits including signed zero, infinities, NaN payloads and subnormal inputs.

Rust still implements generic serde for ConnectionKind, NetworkSnapshot, BatterySnapshot, StaticDeviceInfo. These public trait implementations can receive arbitrary downstream serializers and visitors. The affected source rows remain partial.

## Large fields

The shared adapter lends at most 65,536 bytes of UTF-8 per part. For a bounded vocabulary or length refusal K sees a validated first part that already exceeds the maximum. Opaque long JSON strings and keys use escaped handles. The host expands only the handles selected by K. The compact structural JSON and each ordinary array loan still use u32 offsets.

OS and architecture are quoted by K across UTF-8 chunks, with quote boundaries removed by the host. The external test checks both returned values, including an emoji split by the nominal chunk size, controls, quotes, backslashes and literal marker bytes.

## Reproduction

Set `LASER`, `LASER_LEAN_CHECK` and `K_PIN` from the pinned compiler environment. Select `CARGO_TARGET_DIR` and `LASER_CACHE_DIR` outside the sources. The shared driver in `../media/oracle` uses Python 3, clang, Node, a wasm linker and Cargo. For the Rust comparison use the pinned `RUSTUP_TOOLCHAIN`, cached offline dependencies and `RUST_TREE` or `EXACT3_BASE`. A Rust tree without Git metadata also needs `EXACT3_PIN`.

Run `./check.sh k` with `RUST_TREE` unset for the native library, Lean verification and wasm32 build. It uses the committed K sources and writes `k-only.json`. A toolchain linker lookup may use `rustc --print target-libdir`.

Run `./check.sh` for the full check. It verifies vendored Base bytes, runs a generated differential against the original crate, regenerates the Rust vectors in scratch and checks the exact bytes against `oracle/vectors.txt`. The replay runs on three Laser arms and Node wasm32. Each named fault must fail its selected test. The original package tests must fail twice, once with native K calls disabled and once with all K calls disabled. The successful run must reach the expected package entries. The driver changes one successful binding result per original suite run. Each run must identify the changed result in at least one failing original test. See rung3.wrong_answer_controls in evidence.json. The driver checks the compiler pin and requires a complete version 2 report for each Laser test file. The successful package and registry runs record K entry counts in `evidence.json`. The integration call graph bounds what those entry points can reach. It does not establish that every conditional branch ran.

`./check.sh generated` runs the seeded comparison after building. `./check.sh mutate` uses seed 1 and up to 40 mutations per local implementation file. Each unchanged copy runs the full committed replay. The fast stage selects tests whose call graph reaches the edit. Survivors face the whole committed replay. `oracle/kmutate.tsv` preserves the fresh discovery run. `oracle/mutations` pairs named tests with source edits. `mutation-survivors.tsv` explains equivalent changes and pins their source hashes.

The full check verifies oracle/mutation-pins.tsv against the pin, source, joined local units and order, vendor tree, private tests, vectors, replay scripts and result rows. Group hashes cover sorted paths and SHA-256 digests. See ../media/oracle/sweep.py. Each discovery survivor is listed in `oracle/resolutions.tsv` with the failing test name or equivalence reference. The suffix `_faultN` is the zero-based row in `oracle/mutations`. Where the discovery tool omitted the operator column, the named gate can test several positions on the same line. A timed-out mutation is recorded separately. The Node runner now stops a looping WebAssembly replay after 60 seconds.

`./check.sh bench` measures seven alternating optimized pairs after warmup. On macOS it reads peak bytes from BSD time, and on Linux it reads KiB from GNU time. `TIME_BIN` can select the executable. `./check.sh combined` tests all four packages and the registry linked together.

All outputs go under `$CARGO_TARGET_DIR/audit_device` or `$CARGO_TARGET_DIR/audit_combined` for the combined run. The driver never refreshes the tracked copies. To retain a successful run, copy `evidence.json` to the package root and `baseline.json` to `oracle/`. The combined report belongs in `../media/oracle/combined.json`.

Excluded scaffolding includes 306 package-specific Rust oracle lines, 561 Rust adapter lines, 23 benchmark lines, 266 private K test lines and 5 launcher lines. The four packages share 704 Python lines, 20 JavaScript lines, 94 Rust template lines and 135 Rust lines for chunk transport. Generated bindings stay in build storage.


## Additional unit checks

The original discovery vectors and file hashes are unchanged. Each new K file has a matching directory under `oracle/`. Its `cases.lsrk` is the discovery corpus. The regular check also runs any `regressions.lsrk` and appends any `compare.rs` to the unmodified Rust comparison executable. It checks the stored discovery inputs and result hashes, including dependencies.

For a changed unit, run `./check.sh mutate NAME` with its file stem. This stages only that file as editable, with the original kernel and imported units as prerequisites. It writes the two TSV files below the package audit directory in CARGO_TARGET_DIR. A survivor makes discovery exit nonzero. Review each survivor, add a regression or explain equivalence and keep the original discovery output with its pin. Shared Debug escaping is swept once under Media. The committed endpoint bytes are reproducible with the pinned rustc and `../media/oracle/debug/table.rs`.
