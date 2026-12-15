# @exact/device in Laser K

Run `./check.sh` with LASER, LASER_LEAN_CHECK, CARGO_TARGET_DIR, LASER_CACHE_DIR and RUST_TREE set. The benchmark `./check.sh bench` compares battery normalization in alternating optimized pairs after warmup. Keep raw elapsed times and memory measurements. These are exploratory measurements.

## Interfaces and owners

The monitor owns two independent window deadlines, snapshots and settlement. The native session owns its monotonic clock, queued and waiting reads, replies and event log. The host supplies CPU and OS facts and the edge callbacks. ModuleDoor owns admission, leases and grants. Reducers consume a borrowed session and durable checkpoint, then publish a new pair and an ordered effect list. The caller supplies backing storage and drops it at teardown. K determines logical size and which updates commit. Text loans are UTF-8. Indices are u32, clocks and byte totals u64.

The table names the planned K operations and wire layouts. Fields and variants travel with their enclosing type. See coverage.csv for implementation status.

### lib.rs

| Rust item | K operation or layout |
|---|---|
| `native` | `dev_native` |
| `PACKAGE_ID` | `dev_package_id` |
| `NETWORK_SETTLE_BOUND_MS` | `dev_network_settle_bound_ms` |
| `ConnectionKind` | `dev_connection_kind` |
| `NetworkSnapshot` | `dev_network_snapshot` |
| `BatterySnapshot` | `dev_battery_snapshot` |
| `StaticDeviceInfo` | `dev_static_device_info` |
| `read_host_device_info` | `dev_read_host_device_info` |
| `normalize_android_battery` | `dev_normalize_android_battery` |
| `DeviceMonitorSession` | `dev_device_monitor_session` |
| `DeviceMonitorSession::new` | `dev_device_monitor_session_new` |
| `DeviceMonitorSession::push_network` | `dev_device_monitor_session_push_network` |
| `DeviceMonitorSession::push_battery` | `dev_device_monitor_session_push_battery` |
| `DeviceMonitorSession::settled_network` | `dev_device_monitor_session_settled_network` |
| `DeviceMonitorSession::is_settled` | `dev_device_monitor_session_is_settled` |
| `DeviceMonitorSession::poll_network_clock` | `dev_device_monitor_session_poll_network_clock` |
| `DeviceMonitorSession::poll_battery_clock` | `dev_device_monitor_session_poll_battery_clock` |
| `DeviceMonitorSession::network_armed_deadline` | `dev_device_monitor_session_network_armed_deadline` |
| `DeviceMonitorSession::destroy` | `dev_device_monitor_session_destroy` |
| `DeviceMonitorSession::is_destroyed` | `dev_device_monitor_session_is_destroyed` |
| `schema` | `dev_schema` |
| `DeviceReducer` | `dev_device_reducer` |
| `DeviceReducer::initial_state` | `dev_device_reducer_initial_state` |
| `DeviceReducer::step` | `dev_device_reducer_step` |

### native.rs

| Rust item | K operation or layout |
|---|---|
| `DeviceEdge` | `dev_device_edge` |
| `DeviceEdge::read_info` | `dev_device_edge_read_info` |
| `DeviceEdge::push_network` | `dev_device_edge_push_network` |
| `DeviceEdge::settled_network` | `dev_device_edge_settled_network` |
| `DeviceEdge::poll_network_change` | `dev_device_edge_poll_network_change` |
| `DeviceEdge::destroy` | `dev_device_edge_destroy` |
| `DeviceEdge::is_destroyed` | `dev_device_edge_is_destroyed` |
| `RealDeviceEdge` | `dev_real_device_edge` |
| `RealDeviceEdge::new` | `dev_real_device_edge_new` |
| `RealDeviceEdge::read_info` | `dev_real_device_edge_read_info` |
| `RealDeviceEdge::push_network` | `dev_real_device_edge_push_network` |
| `RealDeviceEdge::settled_network` | `dev_real_device_edge_settled_network` |
| `RealDeviceEdge::poll_network_change` | `dev_real_device_edge_poll_network_change` |
| `RealDeviceEdge::destroy` | `dev_real_device_edge_destroy` |
| `RealDeviceEdge::is_destroyed` | `dev_real_device_edge_is_destroyed` |
| `HostReply` | `dev_host_reply` |
| `DeviceNativeHost` | `dev_device_native_host` |
| `DeviceNativeHost::new_real` | `dev_device_native_host_new_real` |
| `DeviceNativeHost::new` | `dev_device_native_host_new` |
| `DeviceNativeHost::advance_clock` | `dev_device_native_host_advance_clock` |
| `DeviceNativeHost::observe_network` | `dev_device_native_host_observe_network` |
| `DeviceNativeHost::emitted_network_changes` | `dev_device_native_host_emitted_network_changes` |
| `DeviceNativeHost::is_destroyed` | `dev_device_native_host_is_destroyed` |
| `DeviceNativeHost::awaiting_count` | `dev_device_native_host_awaiting_count` |
| `DeviceNativeHost::take_reply` | `dev_device_native_host_take_reply` |
| `DeviceNativeHost::get_info` | `dev_device_native_host_get_info` |
| `DeviceNativeHost::get_network` | `dev_device_native_host_get_network` |
| `DeviceNativeHost::settle_pending` | `dev_device_native_host_settle_pending` |
| `DeviceNativeHost::resume` | `dev_device_native_host_resume` |
| `DeviceNativeHost::destroy` | `dev_device_native_host_destroy` |
| `DeviceNativeHost::run_canonical_scenario` | `dev_device_native_host_run_canonical_scenario` |
| `device_info_json` | `dev_device_info_json` |
| `network_state_json` | `dev_network_state_json` |

