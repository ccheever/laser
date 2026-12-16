# notifications in Laser K

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE set. Run `./check.sh bench` for validated tap URL. Compare alternating paired elapsed times after warmup and record peak process RSS. No replacement claim follows from these samples.

## Interface and ownership plan

The table maps public items including their fields and variants by enclosing type. Names are intended entry points or data layouts. See coverage.csv for implementation status. Callers lend UTF-8 bytes and storage. K chooses output lengths and publication order. A capacity refusal discards scratch output and permits retry. The caller releases the backing storage.

### lib.rs

The center owns channels, delivered records, subscription and both bounded queues. Destroy ends streams and drops the subscription. The reducer publishes scheduled IDs and session subscription state.

| Rust | K |
|---|---|
| `native` | `nt_native` |
| `PACKAGE_ID` | `nt_package_id` |
| `ANDROID_MANIFEST_PATH` | `nt_android_manifest_path` |
| `ApnsEnvironment` | `nt_apns_environment` |
| `ChannelConfig` | `nt_channel_config` |
| `LocalTrigger` | `nt_local_trigger` |
| `LocalNotification` | `nt_local_notification` |
| `NotificationActionEvent` | `nt_notification_action_event` |
| `RemotePushPayload` | `nt_remote_push_payload` |
| `PushSubscription` | `nt_push_subscription` |
| `NotificationError` | `nt_notification_error` |
| `CooperativeDelegateHook` | `nt_cooperative_delegate_hook` |
| `COOPERATIVE_HOOKS` | `nt_cooperative_hooks` |
| `NotificationCenterCore` | `nt_notification_center_core` |
| `NotificationCenterCore::default` | `nt_notification_center_core_default` |
| `NotificationCenterCore::upsert_channel` | `nt_notification_center_core_upsert_channel` |
| `NotificationCenterCore::schedule_local` | `nt_notification_center_core_schedule_local` |
| `NotificationCenterCore::delivered_ids` | `nt_notification_center_core_delivered_ids` |
| `NotificationCenterCore::clear_delivered` | `nt_notification_center_core_clear_delivered` |
| `NotificationCenterCore::subscribe_push` | `nt_notification_center_core_subscribe_push` |
| `NotificationCenterCore::unsubscribe_push` | `nt_notification_center_core_unsubscribe_push` |
| `NotificationCenterCore::handle_tap_or_action` | `nt_notification_center_core_handle_tap_or_action` |
| `NotificationCenterCore::receive_remote_push` | `nt_notification_center_core_receive_remote_push` |
| `NotificationCenterCore::drain_actions` | `nt_notification_center_core_drain_actions` |
| `NotificationCenterCore::drain_silent_wakes` | `nt_notification_center_core_drain_silent_wakes` |
| `NotificationCenterCore::destroy` | `nt_notification_center_core_destroy` |
| `action_stream_item` | `nt_action_stream_item` |
| `schema` | `nt_schema` |
| `NotificationsReducer` | `nt_notifications_reducer` |
| `NotificationsReducer::initial_state` | `nt_notifications_reducer_initial_state` |
| `NotificationsReducer::step` | `nt_notifications_reducer_step` |

### native.rs

The host session owns URL policy, scheduled reminders, routes, queued calls and resumed replies. The module door owns lease grants. Cancellation returns newly woken work.

| Rust | K |
|---|---|
| `DoorCallOutcome` | `nt_door_call_outcome` |
| `Woken` | `nt_woken` |
| `LocalReminder` | `nt_local_reminder` |
| `validate_tap_url` | `nt_validate_tap_url` |
| `NativeNotificationsHost` | `nt_native_notifications_host` |
| `NativeNotificationsHost::new` | `nt_native_notifications_host_new` |
| `NativeNotificationsHost::session_id` | `nt_native_notifications_host_session_id` |
| `NativeNotificationsHost::generation` | `nt_native_notifications_host_generation` |
| `NativeNotificationsHost::is_destroyed` | `nt_native_notifications_host_is_destroyed` |
| `NativeNotificationsHost::scoped_identifier` | `nt_native_notifications_host_scoped_identifier` |
| `NativeNotificationsHost::upsert_channel` | `nt_native_notifications_host_upsert_channel` |
| `NativeNotificationsHost::schedule_reminder` | `nt_native_notifications_host_schedule_reminder` |
| `NativeNotificationsHost::cancel_reminder` | `nt_native_notifications_host_cancel_reminder` |
| `NativeNotificationsHost::scheduled_ids` | `nt_native_notifications_host_scheduled_ids` |
| `NativeNotificationsHost::deliver_tap` | `nt_native_notifications_host_deliver_tap` |
| `NativeNotificationsHost::drain_actions` | `nt_native_notifications_host_drain_actions` |
| `NativeNotificationsHost::routed_taps` | `nt_native_notifications_host_routed_taps` |
| `NativeNotificationsHost::call_through_door` | `nt_native_notifications_host_call_through_door` |
| `NativeNotificationsHost::drain_woken` | `nt_native_notifications_host_drain_woken` |
| `NativeNotificationsHost::take_resumed` | `nt_native_notifications_host_take_resumed` |
| `NativeNotificationsHost::cancel_queued` | `nt_native_notifications_host_cancel_queued` |
| `NativeNotificationsHost::destroy_through_door` | `nt_native_notifications_host_destroy_through_door` |
| `NativeNotificationsHost::destroy` | `nt_native_notifications_host_destroy` |

## Implemented interface

K manages indices, stream headers, action bytes and request order. The host lends typed payloads and storage.

| Entries | Implementation |
|---|---|
| schema and manifest | nt_schema |
| channels, triggers, subscriptions and reminder checks | nt_check |
| delivery, route selection, cancellation and destroy | nt_transition and nt_table |
| map and queue storage, lossless push and drain | DbBinding, db_lookup, db_bind, nt_table, nt_enqueue, nt_take, nt_batch, door_stream and nt_fifo |
| action_stream_item and tap routing | nt_action and nt_validate_tap_url |
| reducer | nt_operation, nt_payload, nt_layout and nt_reduce |
| scoped_identifier | nt_scoped_identifier |
| door admission, dispatch, cancellation and wake routing | nt_dispatch, nt_real, nt_door and nt_wake_queue |

Rust presents borrowed data, dispatches the external module door, converts public JSON and schema values and formats errors. Two ignored Swift cases fail on the pinned upstream sources.

See AUDIT-RESPONSE.md for the reviewed boundaries, mutation results and compiler identity check.

nt_message renders channel, trigger and reminder validation failures. See messages.lsrk.

## Reproduction details

The harness needs Rust 1.100.1, the pinned Laser and Lean tools, Node, RUST_TREE, K_PIN and EXACT3_PIN. It also accepts KPORT pointing at the pin files. The reference build resolves the registry closure offline, compares dependency versions and checksums with the pinned lockfile and builds with Cargo offline and locked. The macOS launcher selects the SDK linker. The base refresh check rejects stale or edited shared files.

The release example compares the adapter with a second package containing the unchanged Rust source. The fault probe then runs a separate test binary once as a control and once per skipped entry. Supplemental boundary tests run only in that binary. The default crate and dependent suites retain the original tests. See evidence.json for the test inventories, comparisons, hashes, proof sites and directed mutations.

### Standalone build

Run `./check.sh k` without RUST_TREE or EXACT3_BASE to build the committed K for native64 and wasm32. The full check uses RUST_TREE, falling back to EXACT3_BASE. Use an absolute CARGO_TARGET_DIR for persistent outputs. With no target directory the runner creates a temporary one. The scratch linker, generated vectors and evidence go under `$CARGO_TARGET_DIR/exact3-modules/notifications/`. The benchmark writes baseline.json there too. The check requires generated vectors to match oracle/vectors.txt byte for byte. It leaves the checkout unchanged.

Scaffolding comprises 917 Rust oracle lines including the benchmark, 1,095 adapter lines, 612 Python lines, 14 JavaScript lines and 15 shell lines. These counts exclude generated bindings and test data.

The additional fault trials are in oracle/kmutate.tsv. See oracle/kmutate-pins.tsv for the compiler and hashes of each sweep. Run this only for changed implementation files, passing their names as arguments in the same environment. check.sh verifies the current hashes in oracle/replay-inputs.json. After reviewing new ledger and source hashes, run `python3 oracle/inputs.py --record "$K_PIN"` to refresh the current input manifest before the full check. Each unchanged copy must pass. The default sample tries up to 40 faults per file. Timeouts are reported separately. Each surviving change has a test or an explanation in mutation-survivors.tsv.

```sh
export TMPDIR="$CARGO_TARGET_DIR/exact3-modules/notifications"
export PATH="$TMPDIR/bin:$PATH"
for file in "$@"
do
  kmutate "$file" --max 40 --seed 1 --timeout 28 --root . --jobs 2 --fast "python3 -B oracle/focus.py $file" --run 'python3 -B oracle/replay.py --wasm' --out "$TMPDIR/$file.tsv"
done
```
