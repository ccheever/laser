# Core engine windows

This group implements the app module. The following interface is the target.
[Coverage](coverage.csv) records the verified subset. Use the environment
in PORTING.md and run `./check.sh` here. Use `./check.sh bench` for the
paired workload. Keep the original Exact3 source tree read-only.

| Rust item | K counterpart | State owner |
| --- | --- | --- |
| NAV_SNAPSHOT_SCHEMA | CE_NAV_SNAPSHOT_SCHEMA | wire codec |
| WindowWaker | CeWindowWaker | host callback lease, K closed flag |
| ExactApp | CeExactApp | instance registry, scheme and fence |
| NavSnapshot and its four fields | CeNavSnapshot with schema_version, plan_route_digest, auth_epoch, router | decoded snapshot |
| `WindowWaker` | `new`, `close`, `is_closed`, `wake` | `ce_window_waker_new`, `ce_window_waker_close`, `ce_window_waker_is_closed`, `ce_window_waker_wake` | windows |
| `ExactApp` | `new`, `app_scheme`, `set_app_scheme`, `plan` | `ce_exact_app_new`, `ce_exact_app_app_scheme`, `ce_exact_app_set_app_scheme`, `ce_exact_app_plan` | windows |
| `ExactApp` | `auth_epoch`, `fence_snapshot`, `register_window`, `update_window_target` | `ce_exact_app_auth_epoch`, `ce_exact_app_fence_snapshot`, `ce_exact_app_register_window`, `ce_exact_app_update_window_target` | windows |
| `ExactApp` | `unregister_window`, `find_window_by_target`, `window_count`, `broadcast_fence` | `ce_exact_app_unregister_window`, `ce_exact_app_find_window_by_target`, `ce_exact_app_window_count`, `ce_exact_app_broadcast_fence` | windows |
| `NavSnapshot` | `route_table_digest`, `encode`, `decode` | `ce_nav_snapshot_route_table_digest`, `ce_nav_snapshot_encode`, `ce_nav_snapshot_decode` | windows |
| `CoreEngine as Drop` | `drop` | `ce_drop` | windows |
| `CoreEngine` | `set_modal_container_bounds`, `set_dual_screen`, `set_fold_geometry`, `column_rects` | `ce_set_modal_container_bounds`, `ce_set_dual_screen`, `ce_set_fold_geometry`, `ce_column_rects` | windows |
| `CoreEngine` | `set_webpage_origin`, `set_window_name`, `attach_app`, `take_window_intents` | `ce_set_webpage_origin`, `ce_set_window_name`, `ce_attach_app`, `ce_take_window_intents` | windows |
| `CoreEngine` | `pop_window_intent`, `target_content_identifier`, `sync_auth_fence`, `seen_auth_epoch` | `ce_pop_window_intent`, `ce_target_content_identifier`, `ce_sync_auth_fence`, `ce_seen_auth_epoch` | windows |
| `CoreEngine` | `export_nav_snapshot`, `restore_nav_snapshot` | `ce_export_nav_snapshot`, `ce_restore_nav_snapshot` | windows |
| CoreEngine::sync_window_target | ce_sync_window_target | attached registration |
| CoreEngine::broadcast_auth_fence_if_attached | ce_broadcast_auth_fence_if_attached | app issues, origin records epoch |

The app holds a plan lease. The registry owns session order and optional
targets. Registration replaces and closes the old callback before unlocking.
Collection borrows the registry, retains live siblings in order and hands
the host a wake list. Recheck closure before each call outside the lock.
The host provides mutexes, atomics and callback lifetimes. Fence publication
pairs a saturating epoch with a URL before any collection. Window teardown
releases one registration. The session owns the router, guard evaluation
and projection. Windows owns the decision to request those operations,
intent order, the seen epoch and restore admission. A failed decode discards
scratch. Callers lend storage, publish only successful results and keep
the previous state on ordinary capacity refusal.

Time a batch of identical live and closed WindowWaker probes on both
optimized implementations. Report raw pairs and memory without a speed gate.
The initial Rust probe has 44 lines. Generated bindings are build output.
