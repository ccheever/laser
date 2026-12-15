# Session host

Interface plan at the Exact3 pin. See coverage.csv for the implemented subset.
Names below use the host_ prefix in K. Each call borrows inputs, including
UTF-8 strings. A session owns all persistent objects, callback handles and
their release. A failed call cannot publish its temporary buffer.

| Rust | K boundary | Owner |
|---|---|---|
| Diagnostic, CapabilityInfo, Completion, Site, Ticket, Verdict, Work, ScrollMotion, ScrollPosition | imported facts | diag and engine API |
| ENGINE, Host::{about,send,replay_copy,send_journaled} | engine name and dispatch requests | session owns carrier |
| same_request, read_reply | same_request, reply | K compares request fields and charges complete chunks, reader owns pending bytes |
| StyleChange::{Set,Remove}, From conversions, DialRange, Located, ReplayDrafts, Through, Unrouted::{from,refusal} | wire records and tags | session owns payloads |
| Record::{set_token,verb}, StateRead::check_schema | set_token, verb, schema | K operation table and schema guard |
| SourcePosition::resolve_column | column | K UTF-8 cursor, caller supplies source |
| Answered::{reply_verdict,admits_event}, Answer::edit_reloaded, Revisions, Applied | verdict, admits, reload | K journal decision and revision pair |
| About::refusal, superseded_edit | diagnostic | K constructs refusal fields |
| BuildInput::{changed,fmt}, splice_range | changed, input_text, splice | K computes old extent and byte positions |
| BuildRecord::{without_timings,fmt}, BuildStep::elapsed_ms, BuildStatus, BuildPublication | timings, build_text | K projects ordered build details |
| edit_timing::{start,finish} | timing | K sequences timestamps and append, host owns file and clocks |
| stage::{Stage,write,read,remove,advance} | stage | K chooses requests and encodes snapshot, host executes I/O |
| lease::{now_ms,process_identity}, Holder::current, Lease::contention | process, contention | K checks identity and expiry, host runs ps and clock |
| Registry::{at,machine,list,claim}, Claim::{reclaimed,resource,is_released,release,drop} | lease_key, claim, release | K owns lease decisions under host lock |
| Copy, Launch, BoundLaunch, HostWake, ReplayHost, CheckReached, ReplayCheck, Reopened, ReplayPoint, StyleAccepted | callback handles, replay records | carrier owns callbacks and payloads |
| StagedStyle::staged_style, CandidateStyle::replay_candidate, StagedStyleAt::{staged_style_at,replay_style_at,scoped_calls}, ScopedStyle::calls | carrier requests | session owns candidate |
| InPlaceStyle::{edit_holder,send_style,send_token,send_inverse,ready,decide_edit,position,replay_checkpoint,replay_style_at} | in-place requests | carrier owns pending edit |
| CheckedStyle, CheckedToken, CompiledStyle::{new,plan} | plan and callback handles | caller owns borrowed plan and closures |
| HostedCalls::{replay_point,observe,reopen,set_wake,wake} | mailbox requests | carrier owns mailbox |
| JournalDisposition, JournalReceipt::keep, Launched::{from,calls,staged,staged_at,replay_candidate}, Host implementation | carrier | K selects dispatch |
| Hosts::{carrier,carrier_with_in_place_style,carrier_with_candidate_style,carrier_with_staged_style,with,carries_in_place_style,carries,launch,launch_resident} | register, launch | K registry, host executes constructors |
| SourceSplice::apply, revision, revision_of | apply, revision | K checks preimage and digest, host reads app |
| selection::Target::matches, Mount::fmt, Query::{candidate,change}, Candidate | target, mount, candidate, change | K journal proposal |
| Identity::fmt, SourceIdentity, Stale, Found::place, Place::at, Absence | identity, place, selection tags | K keeps source spans |
| StaleSelection::{use_changed,message,new,at} | stale | K chooses and renders reason |
| Selected::presented_node, PresentedNode::matches, Selection::{from_read,unselected} | presented, matches, selection | K validates mounted identity |

## Running and scope

Run `./check.sh` and `./check.sh bench` in this directory. Tests build
the stock oracle and a separate method overlay in the scratch workspace.
See oracle/adapter/integrate.py for the exact bodies bypassed. The
overlay retains Rust data declarations, trait objects, erased plans,
diagnostics, record and wire serialization, registry I/O and callbacks.
The original tests and dependent sources are unchanged. This is partial
integration. The table above describes the intended interface. Only
the functions listed in the K sources have moved.

K owns the name table, manifest lookup, splice, position, source digest,
revision, schema, comparison, verb and event policies. It also owns refusal text, mount display,
selection proposals, build display, stage path
and JSON reads and writes, lease keys, expiry, contention, release
decisions, typed work serialization and timing row assembly. The host
owns the buffers, handles, clocks, staging paths and lock. A rejected line chunk is left unread. A failed edit
does not publish its temporary replacement. The K request functions
describe transitions independently of the host. The adapter connects
only a subset of those transitions.

Scaffolding includes 834 lines of Rust oracle, 39 benchmark lines and
293 Rust adapter lines plus 278 lines of adapter generator and Rust fragments. The
remaining Rust under test is the pinned reference.

The driver in oracle/run.py is 141 lines. The Wasm runner is 11 lines.
Private checks add 58 K lines. All counts exclude generated bindings
and generated vectors. The K table preserves slot identity on replacement.
Rust stores and drops the opaque callback in each slot. A capacity
refusal leaves the old table and byte count unchanged. The host may
grow both buffers and retry. See research.md for codec limits.

## Independent audit

Use the pinned compiler and Lean checker from LASER and LASER_LEAN_CHECK.
Set CARGO_TARGET_DIR and LASER_CACHE_DIR to writable output directories.
Set RUST_TREE to the pinned reference, with its dependencies available
offline to Cargo. Put llvm-ar on PATH if the system ar lacks rcsD.
Run ./check.sh k-only to build and verify K without the reference.
Run ./check.sh for the full audit and ./check.sh bench for the baseline.
The scratch copy is recreated for each Rust run. The Wasm test stack
is explicitly set to 1 MiB. Snapshot 002 supplies the unchanged base files.
