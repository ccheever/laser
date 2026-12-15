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

## Native protocol

The dev_request frame keeps the action and request id while the edge or Door runs. dev_batch copies a complete pending batch before clearing it. A short loan leaves the live batch intact. A request woken during delivery goes into the next batch. K quotes raw OS and architecture strings with base_quote. The normalized battery level is compared by class for NaN and by bits otherwise, including signed zero and subnormal inputs.

Rust still implements generic serde for ConnectionKind, NetworkSnapshot, BatterySnapshot, StaticDeviceInfo. These public trait implementations can receive arbitrary downstream serializers and visitors. The affected source rows remain partial.

## Reproduction

Use the pinned environment with LASER, LASER_LEAN_CHECK, K_PIN, EXACT3_PIN and the offline Rust dependencies. RUST_TREE selects the reference checkout and defaults to EXACT3_BASE outside a lane. CARGO_TARGET_DIR and LASER_CACHE_DIR select build storage. The shared driver in ../media/oracle uses Python 3, clang, Node and Cargo. No step writes into the reference tree.

Run `./check.sh` to verify the vendored Base files, build native and wasm32, run the generated differential, harvest the unmodified Rust vectors and compare the K replay on all four targets. The named faults get separate copies of the affected call paths. The driver verifies every failing test name, checks that bypassing K fails the unmodified Rust suite and runs the package and exact-module-registry with the K adapter. Only a successful run writes evidence.json.

Use `./check.sh generated` for just the seeded differential after the builds. Use `./check.sh mutate` to sample four kmutate faults per local implementation file with seed 1. It runs the committed tests reachable from each changed definition in a temporary copy. An unchanged copy must first pass the whole replay. Raw results go to oracle/kmutate.tsv. Use `./check.sh bench` for seven timed pairs in oracle/baseline.json and `./check.sh combined` for all four packages and the registry in one link. The combined evidence is in ../media/oracle/combined.json.

The excluded scaffolding comprises 267 package-specific Rust oracle lines, 546 Rust adapter lines (198 library and 348 native), 23 benchmark lines, 175 private K test lines and 12 launcher lines. The shared harness adds 388 Python lines, 12 JavaScript lines and 77 Rust template lines. Generated bindings stay in build storage.
