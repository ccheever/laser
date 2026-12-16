# Resident host journals

The table specifies the hosting interface. See coverage.csv for the implemented
subset and evidence.json for what has run. The resident serializes calls for
one session. Pool references start at one and live through the operation.
A callback borrows an immutable input until its matching completion. Journal
positions count events from zero. A checkpoint names the prefix of that length.

| Rust item | K counterpart | State and lifetime |
|---|---|---|
| Hosts (re-export) | exact-session-host registry | Caller retains registrations for the life of Running |
| Running, new, owner, dir, sent | SesRunning, ses_host_new, owner, dir, sent | One session owns the registry reference, directories, sender, serial and progress count |
| Running::get, Held | ses_host_get, SesHeld | Name index owns a launched carrier only after the first successful observation |
| Running::why_build | ses_host_build | Borrow an existing publication, never launch on a read |
| Running::hear | ses_host_hear | Compare the active registration before waking. Only a newly observed turn advances sent |
| Running::checkpoint | ses_host_checkpoint | Borrow the last published count and digest. Missing hosts have no checkpoint |
| Running::selection | ses_host_selection | Held publishes the identity and point together and trims both on replay |
| Running::checked_edit, edit_token | ses_host_edit, ses_hosting_offer | Host edits supplies the checked change. Hold the stage until commit or release. Shared serial advances on publication |
| Running::record | ses_host_record | Running routes the request and owns admission, text reads and progress |
| Running::reopen | ses_host_reopen | Candidate owns provisional work. Swap only after matching observations and reads, close the loser |
| Running::admit_wait, holds, Hold::{Met,Pending,Refused} | ses_host_admit_wait, ses_host_holds, SesResult | Waiter owns the frozen revision and observation. Poll borrows only a held host |
| Running::detach, adopt | ses_host_detach, ses_host_adopt | Transfer ownership to the worker and back. Revoke wake before transfer and close displaced host |
| Running::close, Drop | ses_host_close | Drain names in key order, invalidate wake keys before disposal |
| ReplayLaunch::{hosts,carrier,app,scratch}, candidate | SesReplayLaunch, ses_host_candidate, ses_host_launch_complete | One attempt owns provisional directory and candidate handles. Transfer both on success. Close a failed relaunch before releasing the directory |
| Sent::{Record,SecureType,Styled,ReopenedToken,Inverse,Reply,Carrier,Selection}, test-only SeededSecureType | SesSent and test projection | Each one-event window borrows a relative payload slot. The secure marker has no input payload |
| Sent::digest_input, is_edit, admits, replayed | ses_hosting_digest, ses_host_is_edit, ses_host_admits, ses_host_replayed | Borrow one event and receipt. Check disposition before reply verdict |
| Held::ensure_replayable, replay_record, reply, event | ses_host_barrier, ses_host_replay_record, ses_hosting_reply, ses_host_event | Held owns ordered releases, secure cut, points, edits and prior observation references |
| Held::publish_splice, truncate_journal | ses_host_commit, ses_host_rewind, ses_hosting_edit_row | Keep numeric cursors and edits with their checkpoint prefix. A reset clears prior barriers |
| RestoredReleases::verified, issued, publish | ses_host_alias_insert, ses_host_translate | Sorted alias rows retain the last verified pair for a ticket until the next replay |
| Held::remember, release_position | ses_host_remember, ses_host_observe, ses_host_find, ses_host_position | Scoped chains and plain ordered release rows live through rewind |
| Running::check_host_journal | ses_host_audit | Borrow the journal for the check only |

The host performs file operations, random and clock reads, channel sends and
registered carrier calls. The adapter holds physical handles across suspension.
See NOTES.md for joining with the session library.

Set LASER, LASER_LEAN_CHECK, K_PIN, EXACT3_PIN and RUST_TREE as in
PORTING.md. Use a writable CARGO_TARGET_DIR and LASER_CACHE_DIR or let
the check create temporary output. The library mode needs no Rust tree.
The default check copies the reference tree into scratch, captures stock
journal answers, builds both K targets and runs the differential tests.
It builds the CLI and runs exact-session and exact-session-host-engine
twice, first with stock Rust and then with the hosting overlay. It writes
evidence.json with both exit codes and the names of all failing tests.
The regression check rejects a linked-only failure, a changed test inventory,
a lost test summary, a CLI build failure or an unexpected Cargo exit.
The separate integrated flag requires every package to pass on both builds.
Keep the reference and the output directory separate.

| Command | Purpose |
|---|---|
| `./check.sh library` | Build native and Wasm without reading Rust sources |
| `./check.sh portable` | Verify, replay committed cases, run generated input checks and reject seeded changes |
| `./check.sh generated` | Run 1,000 differential cases on the library from the most recent build |
| `./check.sh bench` | Time alternating digest calls and a control, save bench.json |
| `./check.sh sweep releases.lsrk` | Sample mutations of an implementation file in scratch |
| `python3 -B oracle/join.py --replay` | Build and replay on both targets with the lead assembler and the landed groups |
| `python3 -B oracle/join.py --dependencies --replay` | Join waits, carriers, jobs, editing/lines, host_edits and hosting |

## Implementation boundaries

K stores the ordered name index as a byte buffer and cumulative ends.
It chooses the payload position for lookup, insertion, displacement and
removal. Rust moves the parallel typed carrier slots. The numeric transfer
operations in hosts.lsrk are separately tested with session descriptors.
The adapter uses the name index for actual host transfers.

K owns the scoped release chains, plain release list, alias map, numeric
journal history, replay cursors and edit descriptors. The caller lends the
storage and truncates it to K's selected lengths. K writes the disposition
and verdict errors, joins candidate paths as Unix bytes and decides the
launch, cleanup and staged offer sequence. The adapter borrows the
host_edits lookup for a saved splice. Its Rust provider exposes the
private argument flag through a single-edit lookup at publication.

K handles checkpoint positions as u64. The bridge lends one event at a
time and splits long digest inputs into pages. Each later page extends
the same digest. Rust retains typed payloads and callback state, polls
carrier readiness, validates replacement candidates, classifies Answered
and serializes Identity for comparison. See research.md for limits.

The oracle and benchmark Rust files total 634 lines. The Rust fragments
under oracle/adapter total 630 lines. The 310-line Python installer also
contains Rust snippets. These totals omit generated bindings, upstream
tests and copied dependencies. They contribute no coverage credit.
