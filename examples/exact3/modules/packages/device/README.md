# @exact/device in Laser K

Run `./check.sh` with LASER, LASER_LEAN_CHECK, CARGO_TARGET_DIR, LASER_CACHE_DIR and RUST_TREE set. The benchmark `./check.sh bench` compares battery normalization in alternating optimized pairs after warmup. Keep raw elapsed times and memory measurements. These are exploratory measurements.

## Interfaces and owners

The monitor owns two independent window deadlines, snapshots and settlement. The native session owns its monotonic clock, queued and waiting reads, replies and event log. The host supplies CPU and OS facts and the edge callbacks. ModuleDoor owns admission, leases and grants. Reducers consume a borrowed session and durable checkpoint, then publish a new pair and an ordered effect list. The caller supplies backing storage and drops it at teardown. K determines logical size and which updates commit. Text loans are UTF-8. Indices are u32, clocks and byte totals u64.

The monitor header holds start time, clock mode, destruction, settlement, packed network, battery bits and flags, then two armed/deadline pairs. Network uses bits 0–2 for connection, 3–4 for optional reachability, 5 for data saving and 6 for expense. Request tables are a count and sorted pairs. Wake loans are head, tail and FIFO pairs. The adapter materializes event values and reply slots.

The driver joins the files in `order` after removing import lines and expanding tabs. This works for native and wasm32. No Rust sources generate package code or declarations. The schema operation returns a byte length or −1. Reducer input tags 1, 2 and 3 mean call, stimulus and stream tick. Other tags have no effect. Inputs include the compact, sorted JSON of each checkpoint component and payload. The result contains the replacement session and ordered effects. The original durable value is retained. Discard the output on 4294967295 (grow and retry) or 4294967294 (malformed input). A trap discards the unpublished step and leaves its charge unknown. Only the owner may construct or mutate a session header.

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
| `DeviceMonitorSession::new` | dev_monitor op 0 |
| `DeviceMonitorSession::push_network` | dev_monitor op 1 |
| `DeviceMonitorSession::push_battery` | dev_monitor op 2 |
| `DeviceMonitorSession::settled_network` | dev_monitor op 3 |
| `DeviceMonitorSession::is_settled` | dev_monitor op 4 |
| `DeviceMonitorSession::poll_network_clock` | dev_monitor op 5 |
| `DeviceMonitorSession::poll_battery_clock` | dev_monitor op 6 |
| `DeviceMonitorSession::network_armed_deadline` | dev_monitor op 7 |
| `DeviceMonitorSession::destroy` | dev_monitor op 8 |
| `DeviceMonitorSession::is_destroyed` | dev_monitor op 9 |
| `schema` | dev_schema |
| `DeviceReducer` | dev_initial and dev_step |
| `DeviceReducer::initial_state` | dev_initial |
| `DeviceReducer::step` | dev_step |

### native.rs

| Rust item | K operation or layout |
|---|---|
| `DeviceEdge` | Host callback interface, implemented by the monitor |
| `DeviceEdge::read_info` | Host OS and CPU facts through dev_logical_cpus |
| `DeviceEdge::push_network` | dev_monitor op 1 |
| `DeviceEdge::settled_network` | dev_monitor op 3 |
| `DeviceEdge::poll_network_change` | dev_monitor op 5 |
| `DeviceEdge::destroy` | dev_monitor op 8 |
| `DeviceEdge::is_destroyed` | dev_monitor op 9 |
| `RealDeviceEdge` | dev_monitor and host OS facts |
| `RealDeviceEdge::new` | dev_monitor op 0 |
| `RealDeviceEdge::read_info` | Host OS and CPU facts through dev_logical_cpus |
| `RealDeviceEdge::push_network` | dev_monitor op 1 |
| `RealDeviceEdge::settled_network` | dev_monitor op 3 |
| `RealDeviceEdge::poll_network_change` | dev_monitor op 5 |
| `RealDeviceEdge::destroy` | dev_monitor op 8 |
| `RealDeviceEdge::is_destroyed` | dev_monitor op 9 |
| `HostReply` | dev_route zero pending, dev_publish reply slot |
| `DeviceNativeHost` | dev_event, dev_route, dev_queue, dev_wakes and dev_publish |
| `DeviceNativeHost::new_real` | dev_monitor op 0 and zeroed queues |
| `DeviceNativeHost::new` | Injected edge and empty queue loans |
| `DeviceNativeHost::advance_clock` | dev_event op 0 and edge poll |
| `DeviceNativeHost::observe_network` | dev_monitor op 1 via edge |
| `DeviceNativeHost::emitted_network_changes` | dev_event count and typed host event list |
| `DeviceNativeHost::is_destroyed` | Edge query, dev_monitor op 9 |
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

## Reproduction

Source the lane environment first. Use the pinned Rust tree and toolchain, offline Cargo dependencies, Python 3, Node, clang and the Lean checker. The package script delegates to the shared driver in `../media/oracle`. It builds in CARGO_TARGET_DIR, locks a disposable copy of RUST_TREE, runs the reference tests and records Rust answers. It replays the cases on three test arms and wasm32, injects the named faults, replaces only the package implementation in the copy and compares passing test names and test source bytes before running exact-module-registry. It writes `evidence.json` after all checks succeed. Use `./check.sh mutate` for a separate deterministic kmutate sample of four faults per implementation file against `oracle/vectors.txt`. Its output is `oracle/kmutate.tsv`. Run `./check.sh bench` for the raw seven-pair baseline in `oracle/baseline.json`.

The shared harness adds 209 lines of Python for the audit driver, 17 for the mutation replay and 12 of JavaScript for wasm32. Each launcher is eight lines. Use `./check.sh combined` to link all four packages with a single copy of each shared K file and run all four suites and the registry together. The combined output is in `../media/oracle/combined.json`.

Excluded scaffolding totals 205 lines of Rust oracle, 508 lines of Rust adapter (193 library and 315 native), and 23 lines of benchmark. The K-only refusal and state tests occupy 74 lines. Compiler-generated bindings are temporary.
