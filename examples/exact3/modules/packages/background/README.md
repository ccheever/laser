# exact-pkg-background

The port targets the package at Exact3 fa6a2bcc. See coverage.csv for the current evidence.
The Rust edge lends compact UTF-8 buffers and projects typed values. K decides
what to store, discard, publish or return to the caller. Every edit builds an
unpublished successor. On capacity refusal the caller can retry from the same
snapshot. A trap discards scratch and leaves the cost unknown. The caller drops
the backing storage after the last borrow.

## Interface

| Rust public surface | K counterpart | Owner |
|---|---|---|
| native | native.lsrk and door.lsrk | one host per session |
| PACKAGE_ID, MIN_SYNC_INTERVAL_MS | BG_PACKAGE, BG_MIN | read-only |
| TaskConstraints (unmetered, charging, discretionary) | registration boolean fields | caller then schedule |
| SyncRegistration (task_id, min_interval_ms, constraints) | UTF-8 key, u64 interval, flags | caller then schedule |
| BackgroundError (Destroyed, RedirectGrantDenied, InvalidRedirectUrl, InvalidConstraint, UnknownTask) | tagged refusal with hop and URL, message or task | producing call |
| validate_redirect_chain | bg_redirect | K checks borrowed origins in hop order |
| schema | bg_schema | K owns the package declaration and Android predicate |
| BackgroundReducer, L1Reducer::initial_state, step | bg_initial, bg_step | K creates session and durable revisions plus ordered effects. L1 owns crash and replay |
| validate_sync_registration | bg_validate | caller lends task and interval |
| registered_sync_ids | bg_ids | K projects durable task keys and intervals |
| native::DoorCallOutcome (Settled, Queued), Woken | settlement and waiter tags, ordered request and lease pairs | door grants leases, K routes wakes |
| WEB_DECLARED_REFUSAL | BG_WEB | read-only |
| HeadlessWakeBudget (max_duration_ms, max_items), Default | budget pair, bg_default | K host |
| WakeOutcome (Drained, Unknown, BudgetExhausted) | tagged counts and interruption reason, bg_wake | K history |
| AccountSchedule (account_id, registration) | account and registration row | K schedule map |
| NativeBackgroundHost, new | bg_native, bg_new | K session snapshot |
| session_id, generation, is_destroyed | session, generation and destroyed projections | K session |
| scoped_task_id | bg_scoped | caller receives formatted string |
| register_sync, unregister_sync, cancel_account_schedules | bg_schedule | K updates or filters by exact account |
| active_task_ids, wake_history | ordered keys and history projections | K session, Rust caches borrowed history view |
| run_headless_wake | bg_wake | K charges item and elapsed budgets before appending one outcome |
| call_through_door | bg_call | K requests admission, queues or runs and asks for delivery |
| drain_woken, take_resumed | bg_drain, resumed projection and reset | K consumes FIFO and routes foreign grants |
| cancel_queued, destroy_through_door | bg_cancel | K withdraws requests and rechecks live grants |
| destroy | bg_destroy | K clears schedules and history |

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR and RUST_TREE set. `./check.sh bench` compares registration
validation on identical ASCII, Unicode, empty and out-of-range inputs.
Alternate optimized Rust and K after warmup, compare every result and report
raw nanoseconds and memory. This baseline cannot establish shipping parity.
