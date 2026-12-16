# Session launch

The interface below covers the launch group in [PLAN](../PLAN.md).
Names describe target entry points. [Coverage](coverage.csv) distinguishes
implemented paths from planned ones. The Rust checkout stays unchanged.

| Rust item | K entry or shared descriptor | State owner and transfer |
|---|---|---|
| start, embed, start_with, start_for | ses_start_for | Begun selects the app, prepares before claiming and hands the live listener to accept only after ready. |
| Started::{New,Attached}, Handle | SesStarted, SesHandle | A new handle owns the actor and accept threads and a sender. Attached owns none. |
| Handle::join, Handle::check_host_journal | ses_launch_join, ses_launch_journal | Handle consumes threads in order. A journal check owns one reply channel and discloses no entry. |
| Verifier, Launch | SesVerifyCall, SesCarriers | Jobs and carriers retain callback registrations. The platform invokes them. |
| copy_app | ses_launch_copy, ses_launch_walk | One traversal owns source and destination paths. Skip .exact directories only. |
| Resolved::{state,state_schema,screen,resolved,style_trace} and CoreEngine implementation | ses_launch_read | The engine lends snapshots. Style owns tracing. Reads leave the checkpoint unchanged. |
| resolved | ses_launch_resolved, ses_launch_view | Launch reads light colour or first two child frames and owns the formatted answer. |
| Carries::{take_calls,dispatch_type,replay_event,replay_clock_step,finish_journal_replay,scene_generation,restore_scene_generation,deliver_recorded} and CoreEngine implementation | ses_launch_engine | Engine owns generation and event effects. Resident saves each admitted reply before transfer. |
| Carries::{collected,fixed,end} | ses_launch_origin | Origin retains writer and pending edits until end. Ordinary engines have no writer. |
| Carries::{from_session,replay_design_token} and CoreEngine implementation | ses_launch_rebuild | A compile session keeps overlays. Only the resident publishes the candidate. |
| close, after_close | ses_close, ses_after_close | Client owns one request. Launch selects the end report, gives run errors priority and publishes ordered warnings or one failure. |
| core_engine_for, core_engine_for_capture, core_engine_for_capture_session | ses_launch_maker | The maker keeps the app entry and session identity across reopen. Capture errors retain host attribution. |
| core_engine, calling, session_identity | ses_launch_identity, ses_launch_mint | Launch hashes raw path bytes. The platform supplies PID and time for private captures. |
| start_app, start_app_verifying, start_app_with_data | ses_start_app, ses_start_app_verifying, ses_start_app_with_data | Launch selects a single startup and verifier. Only a collection receives data storage. |
| startup::start_chosen, SuitePlan, AppPlan, start_process_app, app_calls | ses_start_chosen, SesAppPlan, ses_launch_suite, ses_start_process, ses_app_calls | Suite caches an ordinary plan and source map only. A collection is freshly prepared. Transfer on dispatch, signal ready once. |
| api, authored, cli, client, edit, request_json, test_driver | session/api and the commands, transport, editing, checks and driver groups | Re-exports retain provider ownership. |
| DevelopmentLocations, Provenance, Hosts | SesLocations, SesSources, SesHeld | Sources retains provenance. Hosting owns running hosts. |
| built_carrier, AppCarriers, CarrierChannel, CarrierStarts, Carrying, Starts | ses_built_carrier, SesCarriers, SesCarrier, SesStartCounter, SesCarrying, SesLaunch | Carriers owns generation, mailbox and process registration. |
| default_dir, id, socket | transport directory operations | Transport owns canonical paths. Launch owns the claimed socket through teardown. |

The internal actor entry is ses_serve. It holds one inbox, attached
read halves, waiting conditions and held results until delivery or shutdown.
Workers finish before the final inbox drain. The actor ends the engine,
removes the socket, replies and bounds the flush before exit.

Run ./check.sh with the environment in PORTING.md. The timing
baseline pairs optimized Rust and K on a repeated digest of identical
session bytes, checking each output, alternating first position and
recording process peak memory. This excludes compilation and socket I/O.

## What runs

The implementation files are listed in sources.order. The generated
archive exports the launch entry points used in oracle/adapter. The
adapter installs in a disposable copy under CARGO_TARGET_DIR. It adds a
separate Cargo package for the generated unsafe bindings and links the
archive by content hash. Neither original workspace is patched in place.

* identity.lsrk computes FNV continuation, the Unix PID and timespec
  bytes, the socket extension and both odd session IDs. A chunk
  boundary preserves zero even though a fresh digest uses it as a sentinel.
* close.lsrk renders the run result and the ordered warning spans.
* resolved.lsrk searches the projected scene and writes colour, gap,
  or the unsupported property diagnostic. A u64 cursor requests one
  borrowed row at a time, retaining the first frame and raw f32 bits.
  Repeated side insertions replace the prior colour. Unknown properties
  and long close reasons use 64 KiB loans at a K-supplied offset.
* startup.lsrk owns the prepare and process continuations, plan tag,
  the published suite descriptor, refusal routing and the order of
  launch requests. The typed loan is cloned only for a K publication
  or hit. A second publication cannot replace the first.
* actor.lsrk selects attachment, retries stale name claims, admits
  connection sequences, routes job messages, decides when to probe and
  release replies, and orders the actor drain and close.
* index.lsrk owns the ordered mapping of connection IDs to native
  slots. The compressed binary trie reuses released leaves and branches
  without shifting any other stream. streams.lsrk retains the original
  flat API for independent checks against the same BTreeMap.
* walk.lsrk owns directory traversal and failure unwinding. The host
  lends active ReadDir and PathBuf resources keyed by depth.
* queue.lsrk owns both FIFO lists, free lists, sequence numbers,
  absolute deadlines, earliest wake lookup and first-probe state.
  ses_launch_poll walks the wait queue and issues a host check, probe,
  busy reply or timeout. It advances only after deciding to retain
  a row or after the actor acknowledges a send attempt. Each actor
  lends one arena per list. No admission can interleave with a scan.

The interface table also includes targets still held in Rust. They
include engine traits and maker closures, worker joins, host journal
transport, physical files, the typed plan and source map, JSON
envelopes, native inbox and sender ownership, opaque wait conditions and held results, operations on the resident and hosts.
The ABI probe returns early from each generated entry in turn.
The separate public controls discover changed functions in the installed
sources. Each gets a build that challenges a K result. An ordinary call
must match stock and a challenged call must change the observation.
Skipping K or invoking it and returning the recorded stock answer must
each break that second comparison. The session ID observation is its
low bit because the clock varies. Private actor paths have narrower
coverage than the public controls. The suite hit has a separate
private check. A second private check compiles the installed digest
body and challenges the initial and continuation calls independently.
Recompiling a mid-suite edit must break the real
test_driver case. Skipping the call or supplying a Rust cache hit
after the call must both defeat that forced failure.

## Reproduction

Use the pinned environment and set RUST_TREE to the original workspace
for Rust comparisons. The check reserves a private build directory and
a short socket directory. Set LAUNCH_EVIDENCE to a distinct report
path when preserving multiple simultaneous runs from one checkout.
The default report is replaced atomically. From this group run the
following commands.

| Command | Scope |
|---|---|
| `./check.sh all` | Run rung 2, both Cargo packages on stock and linked copies, and the bypass checks. Exit zero requires parity. See integration_passed and the failed outputs in evidence.json for absolute Cargo status. |
| `./check.sh rung2` | Regenerate the Rust vectors, compare them to the committed file, run generated checks, ABI skips and every targeted fault, validate the sweep records and write rung2.json. |
| `./check.sh replay` | Run all frozen tests on Pilot, optimized native and the sanitizer build. |
| `./check.sh k-only` | Use frozen vectors, no Rust checkout, and execute the native, sanitizer, Pilot and wasm32 cases. |
| `./check.sh joined` | Assemble the other groups in the lead's published order, append launch if needed and build the combined archive and Wasm file in scratch. Requires the full session directory. |
| `./check.sh origin-control` | Exercise the concrete launcher with app.ts removed or data/Cargo.toml present. Both use the pinned Wait and Calls assertions. The separate report is origin-control.json. These are changed inputs and earn no replay credit. |
| `./check.sh bench` | Print paired timings and write bench.json. |
| `./oracle/sweep.sh queue` | Sample a changed file with at most 40 mutations and two jobs. Review oracle/retested/queue.tsv and update the ledger before recording a new sample. |

In a Darwin lane a Cargo runner limits writes to the lane. The unchanged
test support helper uses a literal /tmp directory. The supplementary
lane_fixture run points only that helper at TMPDIR. The six assigned test
files stay unchanged. Submission to the lead requires the independent
stock and linked results, including all failures.

## Scope and size

The implementation contains 954 lines, excluding the unchanged providers.
Line counts below are physical lines including whitespace. None of the
scaffolding contributes to ported coverage.

| Scaffolding | Lines |
|---|---:|
| Rust adapter under oracle/adapter | 868 |
| Adapter installation, projection and tool support in Python | 248 |
| Rust oracles, probes and timing driver | 1271 |
| K test helpers and private state cases | 786 |
| Python harness outside the adapter | 1230 |
| Wasm runner, mutation shell and check.sh | 70 |

Vector and sample files are data. Generated bindings, compiled output
and the disposable workspace stay outside the checkout. The portable
suite has no Rust source dependency. The complete check expects the
pinned Cargo products, cached dependencies and native session services.
