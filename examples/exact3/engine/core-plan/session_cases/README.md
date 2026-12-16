# Session test replay

This group owns fixtures only. Its eleven paths define no public library
items. The table includes the restricted test helpers. The original tests
remain the oracle. All production names below belong to the session group
or the provider listed. See the [plan](../PLAN.md) for the owner ABI.

| Rust test path or helper | K interface exercised or needed | State and authority |
|---|---|---|
| tests/state.rs | cp_session_launchable, cp_session_mount, cp_session_advance, cp_session_values | CpSession owns the clock and staged intents. Rust observes the published graph and revision after refusal and retry. |
| tests/events.rs | cp_session_preflight, cp_session_param, CpSession 16 and 17 | K selects arguments and stages time. Rust lends event values, runs remaining expressions and retains the earlier reader. |
| tests/routes.rs | cp_session_guard_writes, cp_session_window_url, CpSession journal | K selects writes and journal order. Eval owns router identity, inspection owns closed style admission and the product supplies its callback. |
| src/state/settings_tests.rs | cp_settings_start, cp_settings_next, cp_settings_answer | CpSession retains the cursor. The test store owns its read and write log. Save follows acceptance. |
| src/state/budget_tests.rs | cp_session_region_work and mounted region operations | Session selects work. Region providers charge rows in document order and the turn owns rollback. |
| src/state/component_work_tests.rs | session/components.lsrk and cp_mounted_instances | K selects component contexts. The graph retains frames and counters. |
| src/state/data_work_tests.rs | session/answers.lsrk and cp_image_read | K selects pending replies and graph reads. The data book owns member identities. |
| src/state/door_tests.rs | session/answers.lsrk and settlement | The book owns capability, cancellation, credit and retry. K selects the delivery order. |
| src/state/landed_tests.rs | session/region_work.lsrk, cp_mounted_install | K selects work and installation. Fetch owns decoding. Lists and regions retain payloads and position information. |
| src/state/remount_tests.rs | cp_image_read and mounted region operations | Session selects reads. Data owns outstanding tickets across generations. |
| src/state_work_tests.rs | cp_image_insert, cp_image_read, cp_session_values | Session collects ordered subscriptions and stages writes. Core owns commit and epochs. Rust checks graph counters, layout and allocator observations. |
| work_tests::subtree_size | no production counterpart | Test counts Rust keyed nodes recursively. |
| work_tests::allocations, allocation_work, count_install | no production counterpart | Test allocator owns thread-local counters. |
| work_tests::abort_action | session action and settlement adapters | Rust test injects a refused core turn. |

## Checks

Run `./check.sh` with RUST_TREE, CARGO_TARGET_DIR, LASER, LASER_CACHE_DIR
and LASER_LEAN_CHECK set as in [PORTING.md](../../../PORTING.md).
Use `./check.sh bench` for the clock workload. Measure alternating optimized
runs over the same deltas, compare statuses and clock bits, and retain raw
elapsed nanoseconds and peak process memory. The first pair warms up.

The replay owns only temporary input and result buffers. It drops them
after each trace. No local production bodies or adapter are planned.
