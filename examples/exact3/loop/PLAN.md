# exact-loop parallel port

The pin has 107 Rust files and 43,294 physical lines. [GROUPS.tsv](GROUPS.tsv)
partitions every file once in integration order. Each writer owns the directory
named by its group, including local coverage, tests, build order and evidence.
The lead owns schedule/ and these top-level files. Keep the three scheduler rows in
the top-level coverage.csv. The lead also owns units/ and its local rows. Each other group carries its own rows.
Until a group lands its coverage.csv, the top-level file keeps an untouched
rung 0 row for each of its paths. The combined check requires every pinned
file in exactly one ledger.
Use the pinned tree for the test oracle. Never edit a Rust test. The tests
in a group can exercise several other owners. Their final integration needs
all of them even when their first vectors can be harvested independently.

## Frozen interface

[types.lsrk](types.lsrk) is the sole definition site for shared records
and tagged sums. SHA-256
`0b609fc363afd21f38b5adfaefd706a6aaa7314d6a95223b3d9673d91ee7fa90`.
Changes go through the lead. Copy unchanged next to staged consumers,
then use `from "types.lsrk" import LoJob` and the other names needed.
With compiler update 3 all 89 frozen records can be imported directly
and passed to and returned from another module. The combined check
constructs each one in one module, returns it through a second, checks
all 503 fields, and tests LoSpan in every landed group. Keep the public
host ABI on scalars and slices. Never concatenate types.lsrk with group
code. Keep private helpers and constants in one module. Only fragments
within that module need joining. Use lo_GROUP_ for functions, LO_GROUP_
for constants and test_lo_GROUP_ for tests. See LLP 0040.001.000 and
LLP 0041.004. K source files are capped at 1,500 lines.

A public row is a projection. K checks ranges and tags before constructing
private live state. One word per field in declaration order on Slice[u64],
signed fields as bits. Scalars keep the widths in types.lsrk. Floats use raw
binary64 bits. Durations use LoDuration, file sizes and accounting use u64.
Use u32 indices into the operation's typed tables. A text ID indexes an
LoSpan in validated UTF-8 bytes. Path bytes from the OS may be opaque.
A list or map ID indexes an LoSpan in element or ordered LoEntry rows.
An option ID indexes its payload table, including for numeric options.
Missing ID is 0xffffffff. Ranges use start and count, checked by subtraction.
Do not retain a borrowed slice across a callback. Acquiring a result also
transfers its backing tables to the caller until explicit release.

Flags are 0 or 1. Tags start at zero in the following orders.

| Row | Variants |
|---|---|
| LoPlatform | Linux, Macos |
| LoTier | Hourly, Daily, All |
| LoPruning | BeforeRun, Skip, Only |
| LoProcessorClass | PerformanceMajority, Uncalibrated |
| LoPhase | Preparation, Run |
| LoPhaseError | Failure(reason, optional log), TimedOut(log, prefix) |
| LoInvocation | Qualification, Integration(revision, refused, admission), Fixture |
| LoEvidence | Measured, Apportioned |

## Progress and host calls

Use `lo_GROUP_step(action: u32, operation: u32, input: Slice[u8], edit state: Slice[u64], edit bytes: Slice[u8], reply: Slice[u64]) -> u32`
for effectful entries. Operation numbers are one-based in the group table
below. Input for a typed call is its little-endian word projection followed by
its tables. Each group documents subsidiary table locations and private words.
Action 0 starts zeroed state. 1 returns a completion. 2 requests cancellation.
Words 0..10 hold LoRequest. Words 11..15 hold LoProgress. Output starts
at output_start, and published counts committed bytes. The return is the
request op. Zero finishes. A completion carries six LoCompletion words and
the host writes returned bytes only to the requested range.

Reserve op 1 for growing initialized storage without changing its prefix,
2 open, 3 read, 4 write, 5 close, 6 stat, 7 list, 8 rename, 9 unlink,
10 sync, 11 lock, 12 spawn, 13 poll, 14 wait, 15 signal, 16 clock,
17 environment, 18 mkdir, 19 readlink, 20 callback. Name additional
OS calls with the group and assign numbers from 32 in its private driver.
A nested K operation uses its own state and returns a typed result. Rust
must never decide selection, parsing, retry, command construction or cleanup.

K increments sequence per effect and checks sequence and handle generation
on resumption. Execute once. A stale completion cannot advance the job.
Status 0 succeeds, 1 refuses, 2 cancels, 3 requests capacity, 4 waits.
Record the first error before releasing all acquired resources. Charge
attempts as they occur, including a refused attempt. Retain committed work
through later failure. Cancellation still drains child groups and closes
owned handles. A trap discards unpublished state with unknown charge. On a
crash reopen durable state, including visible renames. Never reissue a
completed side effect. Compare these paths separately with Rust.

## Writers and dependency order

All groups have a first independent task against captured rows or host
completions. The needs column orders integration. Start with the first
local task even if another producer is still open. Keep unavailable calls
explicit and local to test drivers and report every stand-in. The few
bidirectional Rust imports split at immutable rows. Plans receive unit
projections, dispatch receives a replay layout, and timing audits receive
the command projection. An upstream group never drives its caller.

| Group | Step operations or pure interface in order | K owner and publication |
|---|---|---|
| schedule | probes, next, dependencies, defaults, slots, limit, reserved, early_name | A scan borrows LoJob rows. It charges the visit budget, publishes one index or none and drops scratch. Caller owns the active set. |
| process | capture, run, reap, lease, environment | Process job retains group identities, deadlines, logs and lease generation until wait and close. Only its own groups can be signaled. |
| inventory | inventory, snapshot, lock projection, lock check, implementation key, cache IO | Invocation owns LoWork, listings, counts, links and tree bytes. Freeze before lending inputs. Retire on snapshot release. |
| policy | owners parse, lookup, coverage, authorization, pieces transition, replay bounds | Policy owns main's prefix table and shared rows. Publish after validation. Release after authorization. Use vendor/piece_table. |
| storage | lock, prune, space, capture, publish, remove logs | Run owns locked roots, directory traversal handles and spools. Transfer named logs only on publication and remove uncommitted spools on exit. |
| artifacts | plan, evidence, workspaces, guard, prepare, shell, private targets | Plan owns command tokens and evidence counts. Guard holds target leases through execution and reaping. Discard mismatched plans. |
| units | load, validate, select, price | Unit catalog owns parsed declarations, closure, budgets and triggers. Publish checked indices and lend to the invocation. |
| trace | parse, coverage, begin, finish, refresh | Observation job owns before image, temporary log and ordered writes. Replace requested rows only on successful finish. |
| replay | timings, layout, simulate, audit | Replay owns recorded readings, LoDispatch projections, pending list and visit counter. Publish measured and apportioned runs separately. |
| defects | shape, classify, run, record | Candidate run owns platform selection, seed, witness bytes and digest. Publish per revision and stop on interruption. |
| dispatch | tier, subset, deadlines, hourly | Run owns commands, dependency edges, active workers, target reservations and command records. Release slots even on panic. Publish subset and full runs separately. |
| checks | validate, inspect, format, exemptions, cache | Revision owns compiled rules, scope and packs. Preserve finding order and only publish complete cache entries. |
| receipts | inputs, key, lookup, history, qualification | Projection owns ordered input keys, tool digests and causes. Gate requests publication immediately after a clean unchanged pass. |
| gate | gate, report, evaluate, integrate | Gate owns private index, budgets, locks and verdict. Release after report transfer, retaining prior earned receipts. |
| queue | submit, check, check admission | Single writer holds lease, merged tree and temporary worktree through verification. Publish ref only on successful submit. Preserve cleanup refusal. |
| cli | parse, measure, selections, landing, execute | Invocation owns flags, sampling state and response bytes. Release after final output or diagnostic. |

### Unit workspace imports

Stage process before units. The workspace probe imports
lo_process_reason from the same process.lsrk used in the combined
graph. The standalone unit build stages only the policy fragment,
omitting its unused text import. Keep one set of record declarations.

### Scheduler projection

Pack spans in a u64 with start in the high half and count in the low half.
LoJob is nine words. Exclusive and reads span a Slice[u64] of resource name
spans into text. Publisher dependencies and command labels stay with the
caller. LoPublication has an optional publisher byte span (all ones for
absence) and a prebuilt range in the name array. Rows retain original indices,
including missing units. Dependencies return one u32 per prebuilt in row
order. Later publishers of the same name win.

Pass the same jobs, names, text, pending and active lists throughout a scan.
lo_schedule_probes computes the requested visits before callbacks.
lo_schedule_next receives available u64 credit, a debug excess flag and a
checked-addition flag. It returns a u32 index or 0xffffffff and writes
visits, remaining credit and status to three words. Status 0 ends a scan,
1 cancels and 2 signals checked slot overflow. The denied probe counts.
No candidate survives cancellation. Eligibility and prerequisite completion
remain with dispatch and replay. These entries are synchronous and need no host step.

## Evidence boundary

Group checks run independently. Final integration needs a combined overlay
and a real dependent. The pin lists zero dependent crates. The package binary
is useful extra coverage, and cannot establish that dependent rung.


## Combined check

`bash check.sh build` is the joined measure. It needs no Rust tree, runs
no test and finishes in under a minute. It stages types.lsrk, the
published shared modules and one joined base module (fields, number and
text, plus the 16-word 007 TOML reader and its siblings), and makes one
sibling module per landed group from its `order`. It builds them as one
graph for native and wasm32 with Lean, together with the process
services archives. It exits 0 only when every build succeeds.

Run `bash check.sh` here after each merge. The root driver runs the
schedule comparison and adapter, then checks each landed group in
GROUPS.tsv order. Each group with a check runs from its directory in a
disposable copy with its own Cargo target. Its result goes into the
combined entry of evidence.json. A copied file left unchanged by a group
check is flagged and excluded from fresh results. Missing groups stay listed as
absent. A directory with K but no check is an integration failure.

In each directory put the production source names in `order`, one
relative path per line, dependencies first. The default is sorted
top-level .lsrk files. That sequence forms a sibling module named
GROUP.lsrk in scratch. Import shared rows from types.lsrk once per
module and public group calls from the corresponding sibling. The lead
driver merges repeated import lists. Put external vendor staging needs
in NOTES.md. Keep the group's standalone test harness separate.

The combined graph builds as a native static library and a Wasm module
with Lean. The driver runs the three test arms, invokes the record probe
on Wasm and compares the scheduler, process and unit vectors through
that same combined Wasm. Generate bindings for both lead modules from the native
graph. In a separate indexed workspace install both adapters over the
same static library, run the union of their original cases and both
contracts, then disable one operation per group and require failure.
The record checks are test-only. They do not establish that the
other groups' business operations call one another at run time.

### Update 4 and typed collections

The import result covers individual record values. Compiler 9d7587d8
accepts local numeric row slices and rejects both Slice[LoJob] and
SlabView[LoJob] when LoJob comes from the declaration module. Use the
word projection for shared collections. Keep the declaration separate
and unchanged. There is no need to join for a single record parameter
or result.

### Process readers in the common archive

The main graph deduplicates fields, number and text by byte equality
against the lead's snapshot. Import the original modules. The nested
process reader uses the group's order and services files together.
Build this second library with the nested_ symbol prefix. Build
vendor/base/digest.lsrk from process separately for base_sha256. The
root oracle/services.py links all three libraries to exercise the
original configuration driver with the joined process step, nested
includes at flag 83, digest at flag 89 and channel decoding.

### Compiler update 5

The 91ed8193 compiler and rebuilt Lean checker allow a private record
with a bounded array inside a single graph. Keep the existing flat
declarations for cross-module calls. No layout or group assignment
changes. Use the current compiler for the full check. Keep earlier
evidence separate when the compiler changes during a run.

### Compiler update 6 and the joined base module

335a4d45 lets a sibling take Slice[LoJob] from the host. A local array
of an imported record still needs a local row, so the word projections
stay the shared interface. The combined graph and the unit build stage
one base.lsrk: vendor/base fields, number and text followed by the six
vendor/toml modules, import lines dropped. Imports of any of those file
names are rewritten to base.lsrk. Groups keep importing the original
file names. The process services archive still uses the separate 006
files and its 13-word reader with the nested_ prefix.
