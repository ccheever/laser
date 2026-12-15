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

The logical methods above share these entry points. The length-prefixed table holds session-owned bytes. Every update publishes a disjoint new image, with -1 for insufficient output, -2 for malformed input and -3 for a missing key.

| Entries | Implementation |
|---|---|
| schema and manifest | nt_schema |
| channels, triggers, subscriptions and reminder checks | nt_check |
| delivery, route selection, cancellation and destroy | nt_transition and nt_table |
| map and queue storage, lossless push and drain | nt_table |
| action_stream_item and tap routing | nt_action and nt_validate_tap_url |
| reducer | nt_operation and nt_reduce |
| scoped_identifier | nt_scoped_identifier |
| door admission, dispatch, cancellation and wake routing | nt_door, nt_operation and nt_table |

Rust still presents the borrowed route list, translates typed data including payload JSON, constructs public error variants, drives door requests and performs platform calls. It retains the public constant interfaces. See research.md for limits. Oracle Rust totals 608 lines including bench. Adapter Rust totals 795 lines including type declarations. The normal test suite ignores two Swift probes. Run `./check.sh swift` for the extended run, which currently fails on the reference Swift source.

## Reproduction details

Use the lane environment or supply the tool paths above, RUSTUP_TOOLCHAIN from the reference and KPORT pointing to the pin files. Outside that environment provide K_PIN and EXACT3_PIN. The harness records the actual Rust version and hashes the compiler executable. It builds a workspace in the parent of CARGO_TARGET_DIR, checks the resolved packages against the pinned lock and uses Cargo offline with the lock enforced. The setup requires Node for Wasm. On macOS a scratch clang launcher selects the Apple linker for the local SDK.

The harness also includes 297 Python lines, 11 JavaScript lines and a six-line shell launcher. The committed vector text and private K tests are test data. The file oracle/kmutate.tsv records the extra mutation sample separately from the directed edits in evidence.json. To repeat it after the default check, run the following in the sourced environment. Give TMPDIR and PATH the same scratch location and clang launcher as the runner.

\`\`\`sh
export TMPDIR="$(dirname "$CARGO_TARGET_DIR")"
export PATH="$TMPDIR/bin:$PATH"
for file in *.lsrk
do
  kmutate "$file" --max 4 --seed 1 --root . --run 'python3 -B oracle/replay.py' --out "$TMPDIR/$file.tsv"
done
\`\`\`
