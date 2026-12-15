# iOS session host

Experimental Laser K port. This table defines the target interface, including
private module exports used by sibling modules. A planned name gives no
coverage credit. See [coverage](coverage.csv) for implemented operations.
All local K names below have the `ios_` prefix. Borrowed UTF-8 slices live
for a call. Indices are u32, clocks, byte counts and revisions u64. An effect
request is suspended until the driver returns its completion. Only the driver
holds OS handles and invokes foreign callbacks. No global mutable state.

| Rust surface | K operation | Intended owner |
|---|---|---|
| Ios, Ios::launch_at, launch | session, launch_at, launch | The session owns the lease, draft key, publications, connection, revisions and pending retirement. A failed launch unwinds its acquired resources. |
| Ios::device_id | device_id | Borrow the live device slot until release. |
| ResidentIos, into_inner, From<Box<ResidentIos>> for Launched | resident, into_inner, scoped | Transfer sole ownership to the caller or scoped carrier. |
| IsolatedSimulator, create, id, launch | isolated, lease_isolated, device_id, launch | The test lease transfers directly into the session. |
| Host::about, send, send_journaled, Drop::drop | about, dispatch, receipt, close | Session publishes the answer, disposition and revisions. Close releases the listener, carrier and device once. |
| ScopedStyle::calls, StagedStyle::staged_style | calls, staged_style | Borrow the carrier. Commit only after candidate validation. |
| HostedCalls::set_wake, wake, replay_point, observe, reopen | set_wake, notice, point, observe, reopen | K owns the event and edit prefixes and call cursor. The host owns the wake and reached callbacks. Failed replay retains both prefixes. |
| pool::Simctl::run, Platform | sim_request | Driver executes the requested operation. Registry and simulator hold durable resources. |
| Device, id, lease, lease_isolated, borrow_ready | device, device_id, reserve, lease_isolated, borrow | Pool owns creation intents and claims. Borrowed devices keep foreign apps. |
| Device::install, uninstall, ensure_uninstalled, documents | install, uninstall, ensure, documents | Device owns two bundle slots. Only assigned slots authorize uninstall. |
| Device::live, start, foreground, stop | live, start, foreground, stop | Device tracks launched processes. Host executes process operations. |
| Device::is_closed, delete, Drop::drop | closed, release | Claim release revokes PID authority even on subsequent reap failure. |
| design::prepare, prepare_in | prepare, fold | Compile session owns overlays. K stages changed string IDs and publishes only a compatible plan. |
| edit::CompilerInputs::read, check | inputs, check_inputs | Session owns ordered relative paths. Driver supplies file observations. |
| prepare_style, replace_publication, Ios::private_source, replacement | prepare_style, replace, source, replacement | K checks preimage and selects the inactive bundle. Compiler owns compilation results. |
| Ios::relaunch, edit_style, edit_token, finish_retirement, with_candidate | relaunch, style, token, retire, candidate | K owns candidate, active and retiring slots. Commit swaps once. Restore the old listener only after verification. |
| carrier::Carrier::new, retire, pending, arm, answer, Exchange | carrier, drain, pending, arm, exchange | K owns pending tickets, reply FIFO, answer number and the one in-flight request. |
| Ios::set_carrier_wake, carrier_notice, adopt_calls, call_exchange, settle_through_release, record_with_calls | set_wake, notice, adopt, exchange, pump, record | K cancels before release, orders replies and retains outstanding failures. |
| replay::Reached, PendingCalls, CheckpointEdit, Entry, Recorded, compare | reached, pending_calls, edit, entry, recorded, compare | Journal owns logical capabilities, calls and accepted edits. Secure input stores a marker only. |
| Ios::record_event, reached, play | event, reached, play | K binds replies by ticket and request and checks ordered outcomes before adoption. |
| WakeSeed, IdleProbe, Carrier::probe and idle, CheckpointSeed, CheckpointProbe, checkpoint_probe, Entry::journaled_build | test fixtures | Test driver owns counters, seed injection and notifications. |
| main, borrowed_launch_refusal_and_release_preserve_foreign_apps | leases_command, borrowed-device fixture | Apple tool owns the command. The test driver exercises a real simulator. |

## Checks

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, K_PIN,
EXACT3_PIN, RUST_TREE and CARGO_TARGET_DIR set. The named baseline for
`./check.sh bench` is pool idle expiry. Alternate optimized Rust and K
over the same timestamps, compare output checksums, report raw elapsed
nanoseconds and process peak RSS. No performance gate.

The first slice isolates Pool::expired. Oracle scaffolding is 18 Rust
lines plus the benchmark and driver. K owns expiry. All other behavior
still runs in Rust.
