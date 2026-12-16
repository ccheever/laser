# Session test replay

This group owns fixtures only. Its eleven paths define no public library
items. The table includes the restricted test helpers. The original tests
remain the oracle. All production names below belong to the session group
or the provider listed. See the [plan](../PLAN.md) for the owner ABI.

| Rust test path or helper | K interface exercised or needed | State and authority |
|---|---|---|
| tests/state.rs | cp_session_launchable, cp_session_mount, cp_session_advance, cp_session_values | CpSession owns the clock and staged intents. Rust observes the published graph and revision after refusal and retry. |
| tests/events.rs | cp_session_preflight, cp_session_param, CpSession 16 and 17 | K selects arguments and stages time. Rust lends event values, runs remaining expressions and retains the earlier reader. |
| tests/routes.rs | cp_session_guard_writes, cp_session_url, CpSession journal | K selects writes and journal order. Eval owns router identity, inspection owns closed style admission and the product supplies its callback. |
| src/state/settings_tests.rs | cp_settings_start, cp_settings_next, cp_settings_answer | CpSession retains the cursor. The test store owns its read and write log. Save follows acceptance. |
| src/state/budget_tests.rs | cp_session_region and mounted region operations | Session selects work. Region providers charge rows in document order and the turn owns rollback. |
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

Use `./check.sh replay` with the K tools, a cache, a target directory and
Node to test just the committed inputs without the Rust tree. It leaves
the full evidence file alone. The default check harvests fresh answers
using the pinned Rust toolchain, verifies the committed vectors, runs the
portable tests and compares reference and K-backed Cargo results. Set
EXACT3_PIN and LASER_COMMIT when the toolchain and source tree are
archives without Git metadata or the coordinator's compiler pin file.
It writes evidence.json and propagates package failures, including the
pinned census discrepancy. See [research.md](research.md) for counts
and projection limits.

The session group's overlay in `../session/oracle/adapter` owns the ABI
bridge. The oracle adds probes only in scratch. The clean package run
uses the bridge without those probes. The host supplies contracts,
storage and fixture assertions. K executes the session decisions, store
protocol, clock transitions and direct router validation under test.
No new production entry point or shared declaration is introduced.

## Scaffolding

The local harness has 1,207 lines including check.sh, the benchmark,
Rust observers, Python drivers and K test templates. Its five data files
have 254 lines. This group writes zero lines of production adapter.
The separate unchanged engine/core-route snapshot includes 366 lines
under its oracle. All of this is excluded from ported lines.

At this integration revision the borrowed session adapter directory
contains 2,983 lines of Rust and 1,525 lines of Python. The lead owns
those files and their coverage.
