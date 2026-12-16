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
| Running::checked_edit, edit_token | ses_host_edit, ses_host_offer | Host edits supplies the checked change. Hold the stage until commit or release. Shared serial advances on publication |
| Running::record | ses_host_record | Running routes the request and owns admission, text reads and progress |
| Running::reopen | ses_host_reopen | Candidate owns provisional work. Swap only after matching observations and reads, close the loser |
| Running::admit_wait, holds, Hold::{Met,Pending,Refused} | ses_host_admit_wait, ses_host_holds, SesResult | Waiter owns the frozen revision and observation. Poll borrows only a held host |
| Running::detach, adopt | ses_host_detach, ses_host_adopt | Transfer ownership to the worker and back. Revoke wake before transfer and close displaced host |
| Running::close, Drop | ses_host_close | Drain names in key order, invalidate wake keys before disposal |
| ReplayLaunch::{hosts,carrier,app,scratch}, candidate | SesReplayLaunch, ses_host_candidate, ses_host_complete | One attempt owns provisional directory and candidate handles. Transfer both on success. Close a failed relaunch before releasing the directory |
| Sent::{Record,SecureType,Styled,ReopenedToken,Inverse,Reply,Carrier,Selection}, test-only SeededSecureType | SesSent and test projection | Per-host log owns stable payload references. The secure marker has no input payload |
| Sent::digest_input, is_edit, admits, replayed | ses_host_digest, ses_host_is_edit, ses_host_admits, ses_host_replayed | Borrow one event and receipt. Check disposition before reply verdict |
| Held::ensure_replayable, replay_record, reply, event | ses_host_barrier, ses_host_replay_record, ses_host_reply, ses_host_event | Held owns ordered releases, secure cut, points, edits and prior observation references |
| Running::check_host_journal | ses_host_audit | Borrow the journal for the check only |

The host performs file operations, random and clock reads, channel sends and
registered carrier calls. The adapter holds physical handles across suspension.
See NOTES.md for joining with the session library.

Run `./check.sh` with the lane environment or the variables in PORTING.md.
The default check copies the reference tree into scratch, captures stock
journal answers, builds both K targets and runs the differential tests.
It builds the CLI and runs exact-session and exact-session-host-engine
twice, first with stock Rust and then with the hosting overlay. It writes
evidence.json and exits nonzero on any unfiltered failure. Keep the
reference and the output directory separate.

| Command | Purpose |
|---|---|
| `./check.sh library` | Build native and Wasm without reading Rust sources |
| `./check.sh portable` | Verify, replay committed cases, run generated input checks and reject seeded changes |
| `./check.sh bench` | Time alternating digest calls and a control, save bench.json |
| `./check.sh sweep releases.lsrk` | Sample mutations of an implementation file in scratch |
| `python3 -B oracle/join.py --replay` | Build and replay on both targets with the lead assembler and the landed groups |

## Implementation boundaries

K stores the ordered name index as a byte buffer and cumulative ends.
It chooses the payload position for lookup, insertion, displacement and
removal. Rust moves the parallel typed carrier slots. The numeric transfer
operations in hosts.lsrk are separately tested with session descriptors.
The adapter uses the name index for actual host transfers.

K also owns the scoped release chains, checkpoint digest updates, event
projection into the point table, secure cut and redaction, replay routing,
candidate cleanup and the commit or rollback sequence for a staged offer.
The Rust projection retains the typed journal and observations, emits Debug
for structured fields, supplies wire JSON, performs source edits and keeps
the alias and callback objects. Its storage loans grow in Rust. The typed
payload graph, worker lifetime, I/O and diagnostic construction still
prevent replacing the entire module. See research.md for the limits of
the test evidence.

There are 390 Rust lines of oracle and benchmark scaffolding and 450
Rust lines in oracle/adapter. The 271-line Python installer also contains
Rust fragments. These counts exclude the generated bindings, upstream
Rust tests and copied dependency files. None counts toward coverage.
