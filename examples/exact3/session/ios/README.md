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
| main, borrowed_launch_refusal_and_release_preserve_foreign_apps | main, lease_json, borrowed-device fixture | K owns the command and JSON publication. The test driver exercises a real simulator. |

## Current ownership

Seven source files have working K counterparts for part of their behavior.
The table above describes the intended interface. The actual exported names
and controllers are in the linked [coverage rows](coverage.csv). The device
fixture remains platform code. Keep the Rust backend for production.

* The driver lends disjoint initialized storage for one call. Prefix sizes,
  resource flags, progress, request numbers and cursors returned by K are
  private. Repeat a storage request with the old prefix intact. Publish only
  a successful result. Discard unpublished work on trap and treat the charge
  as unknown. Effects completed before the trap may already be visible.
* K controls the launch and reinstall steps. Run a requested operation once
  and return its completion before the next step. The driver holds process,
  filesystem, simulator and socket handles. Rust still owns the Ios object,
  background work, simctl inventory decode, claim persistence, listener
  operations, callbacks and parts of the retry and cleanup paths.
* K orders the PID, ticket and input sets, processes ownership objects,
  selects device candidates, frames socket reads, checks response envelopes
  and advances replay cursors. Rust supplies typed payloads and retains the
  journal, channel, legacy formats and diagnostic fallbacks.
* K stages plan bytes in a private arena and checks structure before
  publication. Rust calls the contract compiler and supplies typed edits,
  source observations and the active publication. K decides selected
  preconditions and candidate transitions. Rust holds the live resources.
* The leases driver supplies directory entries, paths, files, allocation,
  OS error text and process I/O. The Apple device K job determines traversal. Its JSON writer serializes
  the array in observed order. iOS K separates diagnostics and retries short loans. Tests cover bounded JSON and short paths.

### Implemented entry points

The entries below are compiled in the connected library. Names omit
`ios_`. A call trace in evidence.json indicates a completed ABI return,
including ordinary errors. Unobserved functions have no integration credit.

| Rust module | Exported K operations |
|---|---|
| carrier ([carrier.lsrk](carrier.lsrk)) | `ticket`, `batch`, `exchange`, `attempt`, `pending`, `record`, `window`, `take`, `pump`, `deliver`, `next_call`, `response` |
| design ([design.lsrk](design.lsrk)) | `change`, `fold`, `values`, `prepare` |
| edit ([edit.lsrk](edit.lsrk)) | `preimage`, `replacement`, `token`, `relaunch`, `drafts`, `candidate`, `edit_accept` |
| lib ([lib.lsrk](lib.lsrk)) | `dispatch`, `receipt`, `launch_at`, `key`, `connect`, `line`, `disconnected`, `answer`, `verify_previous`, `close`, `receive` |
| main ([main.lsrk](main.lsrk)) | `main`, `lease_json`, `usage` |
| pool ([pool.lsrk](pool.lsrk)) | `expired`, `rank`, `reserve`, `wait`, `reap`, `boot`, `boot_failure`, `release`, `clean`, `install`, `authority`, `container`, `watch`, `lock`, `resource`, `row`, `delete`, `pid` |
| replay ([replay.lsrk](replay.lsrk)) | `outcome`, `event`, `reuse`, `compare`, `request`, `reopen`, `prefix`, `play` |
| design ([design/plan.lsrk](design/plan.lsrk)) | `plan` |
| lib and pool ([registry/launch.lsrk](registry/launch.lsrk)) | `setup`, `reinstall`, `stop` |
| pool and edit ([registry/registry.lsrk](registry/registry.lsrk)) | `read_row`, `inputs`, `check_input` |

See the [file samples](oracle/mutation-runs.tsv) for the K text hashes,
compiler revisions and fault results. Earlier exploratory samples are
retained separately.

## Checks

From this directory use the port environment, including LASER,
LASER_LEAN_CHECK, LASER_CACHE_DIR, K_PIN, EXACT3_PIN, RUST_TREE,
RUSTUP_TOOLCHAIN and CARGO_TARGET_DIR. Point TMPDIR into scratch.
Use the locked, populated offline Cargo cache, Python 3, Node and git.
Integration also needs the Apple build tools and iOS simulator SDK.
Run sequentially. Each invocation shares the ios-check target directory.

* `./check.sh` rebuilds K, checks vendored inputs against the checkout,
  regenerates and compares vectors in a private copy of Exact3, runs
  native, sanitizer, Pilot and Wasm checks, faults and a mixed Cargo overlay.
  See [evidence](evidence.json) for commands, counts and integration limits.
  The registry module and combined library are checked at the start of the
  integration phase. No rung 3 claim follows from a partial overlay.
* `./check.sh stock-resident` runs the unmodified resident test alone,
  restoring the scratch Rust workspace. It writes [stock-resident.json](stock-resident.json).
  The default check and this control both exit nonzero at the pin.
  See [the report](REPORT.md) for the two Rust failures and test exclusions.
* `./check.sh k-only` builds from the Laser tree without Rust source.
* `./check.sh bench` measures one million idle expiry decisions per sample,
  alternates optimized K and Rust, compares checksums and records elapsed
  nanoseconds and peak RSS in [bench.json](bench.json).

The local implementation has 1,020 K lines. Excluded scaffolding comprises
1,226 adapter lines, 1,196 Python, JavaScript and Rust driver and harness
lines directly under oracle, 601 K test lines and 5 shell lines. Vectors,
generated bindings and vendored code are separate. See [research](research.md)
for the oracle boundary, sampled faults, failures and pending dependencies.
