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
| BuildRecord::{without_timings,fmt}, BuildStep::elapsed_ms, BuildStatus, BuildPublication | timings, build_text, build_json | K projects ordered build details |
| edit_timing::{start,finish} | timing | K sequences timestamps and append, host owns file and clocks |
| stage::{Stage,write,read,remove,advance} | stage | K chooses requests and encodes snapshot, host executes I/O |
| lease::{now_ms,process_identity}, Holder::current, Lease::contention | process, contention | K checks identity and expiry, host runs ps and clock |
| Registry::{at,machine,list,claim}, Claim::{reclaimed,resource,is_released,release,drop} | registry, lease_key, lease_order, claim, release, store, load | K owns lease decisions under host lock |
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
| Selected::presented_node, PresentedNode::matches, Selection::{from_read,unselected} | presented, matches, select | K validates mounted identity |

## Running and scope

Run `./check.sh` and `./check.sh bench` in this directory. Tests build
the stock oracle and a separate method overlay in the scratch workspace.
See oracle/adapter/integrate.py for the exact bodies bypassed. The
overlay retains Rust data declarations, trait objects, erased plans,
diagnostic objects, generic wire traits, the diagnostic for a malformed stored lease, OS handles and callbacks.
The original tests and dependent sources are unchanged. This is partial
integration. The table above describes the intended interface. Only
the functions listed in the K sources have moved.

K owns the name table, carrier dispatch, manifest lookup and revision
read sequence, source digest and splice, reply buffering, schema checks,
verbs and journal policy. It compares full selection identities, writes
Debug and mount text, emits build records with timing removal and
renders their Display views. K sequences stage and lease operations,
sorts resource indices, reads and writes Stored and visits Stage maps and sequences.
The typed timing writer borrows a byte stack from the end of the output
loan and decides when to sample clocks, append and propagate failures.
The host performs the requested OS operations. A failed write leaves
the previously published file in place.

The K table preserves slot identity on replacement.
Rust stores and drops the opaque callback in each slot. A capacity
refusal leaves the old table and byte count unchanged. The host may
grow both buffers and retry. See research.md for codec limits.

The timing check also runs the unmodified web token_edit_publications
test with EXACT_WEB_EDIT_TIMING set in a private workspace. It compares
the full stage and work sequence with stock, checks each pair of clock
readings and requires that skipping either K timing call removes the trace.
The Rust side lends clocks, environment, file effects and typed Value
tags. K chooses failure messages and writes the work and timing JSON.

## Field transport

The overlay uses handles for timing stages and work keys and values,
and for strings written to Stage and Stored. The K base_quote function
escapes each piece. K still chooses JSON layout and field order.
host_match accumulates a u64 offset across aligned windows, and
host_position continues the byte column across windows. Packed container
shapes, whole JSON parser inputs and unrelated host APIs still have u32
limits. The public serde interfaces remain partial.

The loan length is a u32. Empty text stays empty. The template contains
only grammar bytes and nine-byte handles beginning with @. The grammar
has no literal @. The adapter scans the template once and never rescans
expanded data. It lends up to four bytes first and up to 65,536 bytes
thereafter, ending at a UTF-8 boundary. For quoted pieces it removes the
two temporary framing quotes. K already wrote the outer pair.

The normal check exercises multi-window text, including a four-byte
scalar, escapes and handle-shaped data. For the separate 64-bit probe,
set out to the absolute directory containing the generated ABI after
the full check. Run one probe at a time with room for both input and
output. The commands and result are recorded in oracle/large.json.

    LANE_ABI="$out/host.rs" rustc --edition=2021 -O oracle/large.rs -Lnative="$out" -lstatic=host -o "$out/large"
    "$out/large"

## Independent audit

Use the pinned compiler and Lean checker from LASER and LASER_LEAN_CHECK.
Set CARGO_TARGET_DIR and LASER_CACHE_DIR to writable output directories.
Set RUST_TREE to the pinned reference, with its dependencies available
offline to Cargo. Put llvm-ar on PATH if the system ar lacks rcsD.
Set K_PIN to the compiler revision and EXACT3_PIN to the Rust workspace revision.
Run ./check.sh k-only to build and verify K without the reference.
Run ./check.sh for the full audit and ./check.sh bench for the baseline.
The scratch copy is recreated for each Rust run. The Wasm test stack
is explicitly set to 1 MiB. Snapshot 007 supplies the vendored base files.

Each check runs refresh.py against the checkout's shared base directory.
For a standalone copy, set EXACT3_BASE_K to that directory. Each check
rebuilds the string Debug escape intervals for every Unicode scalar and
compares them to K. The generated examples link the emitted static library
and compare it with the unmodified Rust crate before the overlay runs.
The overlay also injects early returns one entry at a time. The trace must
diverge or an original assertion must fail. See evidence.json for the
individual probes. Generated data and compiler bindings are excluded
from the following counts.

Use separate CARGO_TARGET_DIR values for simultaneous checks of
different packages. Cargo can replace a dependency while rustdoc from
another workspace still needs it. The drivers leave the checkout unchanged. They print the path of each
new report under \`$CARGO_TARGET_DIR/exact3-proofs/host/\`. The committed
\`evidence.json\` and \`bench.json\` record the reviewed run. Without
CARGO_TARGET_DIR the driver creates a private temporary directory.
The K-only path needs no rustc or reference tree.

To check runtime entry coverage, set CARGO_TARGET_DIR and run
`python3 -B oracle/trace.py`. The probe instruments a disposable Wasm
copy, runs all committed tests, and fails if a local implementation
function was never entered. The release build has no instrumentation.

The full check runs fixed cases, generated comparisons, integration
and mutation checks before linking the Wasm suite. A failed link still
fails the command and leaves the earlier evidence available. K-only
builds require both native and Wasm output.

For each changed implementation, run the probe from this directory.

    kmutate FILE.lsrk --root . --jobs 2 --seed 1 --max 40 --fast 'python3 -B oracle/fast.py' --run 'python3 -B oracle/replay.py'

The first failing fixed case stops the fast replay. Unresolved samples
go to the full Wasm replay. The named list in oracle/mutations.tsv uses
the same fast probe with a three-arm fallback. The driver checks its
compiler, joined suite and input hashes before reusing oracle/faults.json.
Remove that file in a disposable copy to force a fresh named run.
oracle/sweep-inputs.json records the original compiler and replay inputs
for the independent samples. The check verifies the recorded digest,
each sampled source and its raw TSV. Older samples retain their original
join and compiler provenance.

The raw runs predate some guard tests. In oracle/rechecks.tsv each
surviving change is paired with the test that subsequently caught it or
a reference to mutation-survivors.tsv. A repeated operator can occur at
several positions on one line. Each matching position was checked.

## Scaffolding

| Source | Lines |
|---|---:|
| Rust oracle and generator, excluding bench | 1544 |
| Benchmark | 39 |
| Rust adapter | 817 |
| Python adapter including embedded Rust | 466 |
| Python harness, replay and entry probe | 484 |
| Wasm runners | 27 |
| K replay and private checks | 712 |

## Recorded run

Compiler 3214567e49a7c269f30b969994aa3e2fde1541a2
and rustc 1.100.1 (20ddd0171 2026-11-25) ran on macOS-27.0.1-arm64-arm-64bit.
The Rust reference was fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
The check replayed 315 Rust vectors and
55 private cases through all three test arms
and Wasm. All 110 hand-selected faults were refused.
The separate kmutate runs refused 395 of 440 changes initially.
Follow-up tests caught 38 more. The remaining 7 are equivalent.
The negative controls detected 8 early returns and the same number of stock-body substitutions.

| Generated comparison | Inputs |
|---|---:|
| lease_load | 1,000,000 |
| lease_store | 1,000,000 |
| stage_read | 1,000,000 |
| stage_json | 1,000,000 |
| design | 1,000,000 |
| splice | 1,000,000 |
| read_reply | 1,000,000 |
| work | 1,000,000 |
| timing_json | 1,000,000 |

The mutation samples for edit_timing.lsrk and loan.lsrk used the compiler above.
The unchanged implementations retain their samples from
91ed8193ec878057442a32463ff2c33e4a7b57be. The full hand-selected
mutation suite ran with the current compiler.
The 1 supplemental tests in oracle/guards.lsrk are included on every arm and Wasm.
Stock and overlay token_edit_publications matched on 1139 timing rows. The overlay file matched all 131,776 K bytes. Neither bypass produced a row.
