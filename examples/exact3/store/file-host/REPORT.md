# File-host integration

All twelve groups have standalone checks and ledgers. K owns all
behavior in src/debt.rs, src/pool.rs and src/native/retire.rs. The 17 partial
ports still rely on Rust for the operations named below. This is an
experimental port. The Rust store remains the production implementation.

The numbered store now runs the web-host debt ledger in K. The
adapter keeps its backing storage, callbacks and web handle. This
extends the existing partial src/lib.rs row. The [blocker table](BLOCKERS.md)
has a reproducer for each group.

## Coverage

The 45 rung 3 rows comprise 3 complete files (505 lines), 17 partial files
(9,015 lines) and 25 replayed test files (9,414 lines).
The 65 untouched files have no full-file claim. Each row counts
the entire pinned Rust file, including any
remaining Rust in partial rows. See the coverage.csv in each group.
The four nested R4 files keep their original inventory kind. The
test-only module path determines their replay eligibility.

All six cases in r4_tests.rs passed their actual length and version
status to the K layout check. The three-slot file returned the
unsupported version 4 result before any write. Five current layouts
passed the length check. [The trace](native/r4.json) pins both
integrations and the named calls. This accounts for the new 329-line
test row. No additional production file is complete.

| Highest rung | Files | Rust lines |
|---|---:|---:|
| 0 | 65 | 31,518 |
| 1 | 0 | 0 |
| 2 | 0 | 0 |
| 3 | 45 | 18,934 |
| 4 | 0 | 0 |
| Total | 110 | 50,452 |

## Shared K interfaces

[SEAMS.tsv](SEAMS.tsv) ranks 43 boundaries across 18 original partial
files. The largest, Names, covered 6,046 lines in 13 files. K now
drives the name operations and the Unlinked and Retired journal used
by src/native/retire.rs. This frees **one 145-line source file**.
[Identity](identity/header.lsrk) now drives each checked slot read and
stops at the first version accepted by the shared header filter. The
[adoption record](shared/adoptions.tsv) links the new combined result
to the original publication. This moves part of kind.rs into K.
Recovery now uses the shared resolution operation for the scratch
slot. The remaining 39 interfaces are published and tested. Callers still
need to adopt the session table and the other state owners.
The original waiting counts overlap. They do not add to coverage.

[EXPORTS.md](EXPORTS.md) documents 169 stable declarations.
[LEAD-NOTES.md](LEAD-NOTES.md) maps each waiting group to its imports
and replacement operations. [NEEDS.md](NEEDS.md) identifies the
foreign types and functions still required from other store crates.
The new SwIo provider passed a short-read comparison with file-host
across the 4 GiB boundary on both targets. This is a provider test,
with no additional whole-file credit.

[shared/history.tsv](shared/history.tsv) records one combined result
per seam. The first four checks used 335a4d45. Later checks used
3214567e. Every join exercised the cumulative set of interfaces.
The final version 2 report confirms that 83 shared probes passed on
each of native O3, ASan/UBSan and Pilot. The separate [entry audit](entries.json)
ran 1,936 test functions across all twelve replay files in one invocation.
The optimized wasm32 join passed 1,757 tests and 41 expected contract
refusals. It includes all 47,587 committed vectors and 525 retirement
snapshots. No Rust source is required to reproduce the K build.

The retirement comparison checks all effects, observations and errors
after each recorded call. It also compares 1,000,000 generated Unix
leaf paths, in addition to the 18,000,016 generated group inputs below.
Omitting each of five generated bindings and separately replacing
each answer produced ten divergences. The combined integration also
observed all three direct record bindings. They have separate controls
from the existing scalar omission checks.

The [recorded sweeps](shared/sweeps.tsv) cover 47 implementation files.
Of 1,553 edits, 1,517 failed in the recorded sweep and 22 more failed
after boundary tests were added. The [remaining 14](shared/mutation-survivors.tsv)
have equivalence arguments. The [second sweep](shared/rechecks.tsv)
repeated only the 14 sources whose tests changed. It rejected 538 of
543 edits. All five survivors were among the 14 equivalences. The
independent group sweeps below cover the earlier implementation files.

## Combined check

The combined adapter in checks/overlay.py linked 41 sources in
one library. All 94 scalar and three retirement bindings executed
alongside core. The additional ledger trace recorded open, charge,
read, payment and both queries. Refusal and batch pricing were
exercised by the separate differential.
The joined Lean run approved 410 sites and kept 309 runtime checks.
All 36 shared records and 273 fields passed 72 import calls.

* File-host passed 1,013 cases with 118 ignored. This includes six
  passing tests from the original power-cut modules and their one
  deliberately ignored seed.
* The SQLite dependent passed 56 cases with 7 ignored.
* The separate files and descriptors targets with observe enabled
  passed 63 with 52 ignored. These overlap the default suite.
  The strict fill pacing test reached the bound arm of the new K
  browser charge function.
* The core integration also passed two hourly cases. The fault
  explorer injected 5,459 failed operations with zero findings.

See overlay.json for the combined run. The independent checks below
are repeated experiments on the same suite. Their pass counts do not
add to the number of unique tests.

## Independent checks

Laser 3214567e, Exact3 fa6a2bcc, rustc 1.100.1, macOS arm64.
The steering note named update 4. The lane already pinned update 7.
I ran all twelve standalone checks from the refreshed provider
snapshot, with up to four jobs and up to two mutation workers. Every
targeted edit ran again. `FH_RESUME=1 ./check.sh` matched all twelve
local fingerprints and evidence digests, rebuilt the join and checked
each group trace beyond core, including six layout calls in native/r4.json.
The Rust-free build checked all 46 shared production modules. The
root check reused those proofs and reproduced the wasm32 digest. Store rose from 5 to 73 approved
sites with 74 residual checks after the ledger adoption.
The repository check passed all 22 cap tests and checked
2,475 references in 74,427 files with no errors or unchecked references.

The groups replayed 47,587 committed vectors on native, sanitizer
and Pilot builds. Rust and K also compared 18,000,016 generated inputs.
The checks rejected 574 targeted changes and detected 126 omitted
entries. In the eleven scalar groups, changing the return after
dispatch caused all 94 comparisons to fail as expected. These trials
exercise the generated binding and Rust comparison. The integrated
Rust suites use the normal returned values. Each of four ledger
bindings also rejected a skipped call and a wrong answer or edit.
The retirement bindings have separate controls. Core has 28 omission
trials.

A second pass regenerated each fixed-vector test program and
verified all 574 targeted mutation results against their recorded
input and result hashes. Run `python3 -B checks/mutation_inputs.py`.
The earlier independent kmutate sweeps over the groups beyond core
rejected 694 of 711 changes. Their 17 equivalent survivors have
entries in the group mutation-survivors.tsv files. The earlier
core sweeps and their follow-up tests are in research.md.

After adding the ledger I repeated the store sweep across four
files, including the imported rate and debt provider. The
[recorded run](checks/ledger-sweeps.json) rejected 106 of 112 edits.
The six survivors are two arithmetic equivalences and four disabled
test-only seeds, all documented in [the store table](store/mutation-survivors.tsv).
These counts overlap the earlier group sweeps.

| Group | K vectors | Generated | Mutations refused | Omitted calls caught | File-host passed | SQLite passed |
|---|---:|---:|---:|---:|---:|---:|
| core | 39,178 | 1,000,000 | 241 | 28 | 1,007 | 56 |
| identity | 783 | 6,000,000 | 28 | 10 | 1,007 | 56 |
| disk | 541 | 1,000,000 | 20 | 7 | 1,007 | 56 |
| handles | 438 | 0 | 18 | 7 | 1,007 | 56 |
| log | 217 | 2,000,000 | 11 | 6 | 1,007 | 56 |
| segments | 490 | 0 | 28 | 11 | 1,007 | 56 |
| recovery | 1,392 | 1,000,000 | 53 | 13 | 1,007 | 56 |
| fill | 759 | 0 | 27 | 8 | 1,007 | 56 |
| volume | 977 | 1,000,000 | 36 | 13 | 1,007 | 56 |
| native | 525 | 3,000,000 | 29 | 6 | 1,007 | 56 |
| store | 1,439 | 2,000,016 | 56 | 14 | 1,007 | 56 |
| probes | 848 | 1,000,000 | 27 | 3 | 1,013 | 56 |

The core omission checks changed 26 outcomes. The independent
call marker detected both remaining omissions. The real-file
probes compared 45 metadata and read observations and 74 control
operations, including observer failures. See core/evidence.json.

## Timing and memory

The 11 paired samples each used 579 inputs for 592,896 native
admission calls. The median was 1,819,500 ns for Rust, 2,399,042 ns
for K and 1,819,750 ns for the Rust repeat. K took about 32% longer
on this workload. Peak process usage was 2,260,992 bytes for both
executables. The shared host produced large outliers.
These measurements cover admission only. See [benchmark.json](benchmark.json)
and `./check.sh bench`.

## Portability and remaining work

The crate targets Unix. The supplementary wasm32 build at -O0
passed 652 tests over 39,178 core observations, including 107
arena-backed disk histories. Run python3 -B checks/wasm.py. The
earlier arena-free ./check.sh wasm still passes 543 tests over
39,071 observations. Compiler update 6 resolved the old optimized
wasm32 link failure on this graph.

The production join and all 46 shared production modules have zero
reported counterexamples. The combined test fixture has 126 approved
sites and 108 residual checks. The standalone scalar falsifier reports
58 unsupported cross-module calls in test and refusal probes. The
specific diagnostic is checked for each finding. The graph-aware
Pilot arm executes the positive tests. See research.md and the lane's
BLOCKERS.md for a reproducer and the remaining limitations.

Platform effects, the native descriptor and volume tables, error and
callback payloads, web stream state and the external recorder still
need integration. The web-host K provider supplies both pricing and
ledger operations. The Unix suites ran on macOS. Linux and Android allocation
traces and real device power cuts were not run. The group sections
below detail the live Rust owners and host boundaries. See the
[reproduction commands](BLOCKERS.md) for each group.

## Core integration

K owns pacing and admission in src/debt.rs and the tear unit in
src/pool.rs. It also selects numbered file failures, computes tears,
replays the disk model, classifies names, accounts for work and
orders publication, reads, positioned writes, creation, metadata,
resizing and sync. The reader holds a u64 cursor and a single
previous effect. It crossed 4 GiB in a synthetic boundary test.
The largest real file tested directly was 1,048,583 bytes.

Two core source files remain partial.

* In src/fault.rs, Rust keeps the callback, trace, test schedules and
  reference model. Reconstructing the K image from its history has
  quadratic cumulative cost. The current provider limits writes
  and truncation to 16 MiB.
* In src/native/names.rs, Rust still retains OS handles, paths,
  error text, event payloads, the simulated medium, lease and
  platform operations including allocation and read advice. Tests
  exercised macOS on arm64. Linux-specific effects remain unverified.

## Identity

K recognizes live SQLite headers, the additional staged application id,
supported native versions, reserved leaves and marker contents. It
decides when a staging name fits, when a directory listing is foreign
and whether preparation still owes the immediate parent.

The header controller starts with an empty history and requests open.
The adapter reports success, absence or failure in one byte. Each
completed read adds the little-endian u32 version from the web decoder,
65536 for no version, or 65537 for an error. K uses the imported
header_accept predicate to decide whether to stop. It requests a
16-byte read at the next 4096-byte boundary only when a slot remains.
The two callers have one or seven slots. A read failure keeps its
original OS error. No later read may mask the error or an accepted
version. The file closes on return.

The separate header oracle runs the original checked_header function
with controlled open and read completions. It compares the next requested
offset as well as terminal results. Header checksums and raw short
read decoding still belong to the web provider. The native log search
uses fh_native_version when the slots file is missing.

The ancestor state machine starts with an empty completion prefix.
Each operation extends it by one byte. A success or false is 0, true
is 1 and a host failure is 2. The request number selects an operation
and path. The adapter keeps the namespace and ancestor leases, paths
and first error alive for the duration of the command.

| Request | Operation |
|---|---|
| 1–3 | Claim namespace, probe final name, verify pending marker |
| 4–6 | Check hidden marked stage, check published witness, choose recovery destination |
| 7–9 | Locate, probe or make a staging directory |
| 10–12 | Claim the directory and identify a pre-existing ordinary stage |
| 13–16 | Read and check staged entries, validate witness, install marker |
| 17–20 | Move aside, move into place, sync parent, roll back on sync failure |
| 21–22 | Promote marker, sync final directory |

End states are success (0), hidden marked stage (30) or host failure
(31). Failed parent sync retains its own error even when rollback
fails. The Rust differential runs the original method in ancestor.rs
with controlled replies. The integrated adapter performs real host
operations including locking and renaming.

Rust still owns directory traversal and alias resolution, pending and
seen sets, enumeration, lease lifetimes, marker installation internals,
long stage hashing, selector and header decoding, store-kind search
order and public error payloads. The adapter borrows exact-length
headers only after the original reads succeed. It projects valid UTF-8
leaves or the original empty fallback. Short reads and invalid path
handling outside those contracts remain Rust. The state machine is
bounded by the original operation graph, with no fixed storage limit
in K. These are partial source files.

## Disk

K reads raw directory leaves. A u32 result is a canonical file number,
4294967296 skips an unrelated leaf and 4294967297 refuses a numeric
alias. For example, +0 is an alias, while +4294967296 does not parse.
A non-ASCII byte cannot be a decimal digit, including a byte from an
invalid UTF-8 sequence. The oracle compiles the original OsStr parser.

The lease step orders the selector and symlink probes. A non-waiting
request skips both. A selector suppresses the symlink lookup. These
decisions preserve the original short-circuit order. The host executes
the chosen lock operation. K also decides when to sync names and
whether the next action removes or creates a file. After each successful
write prefix it derives the new file length and held total. It saturates
free-space multiplication at the u64 maximum.

Rust owns directory enumeration, descriptor and lease lifetimes,
inventory storage, speculative creation, file requests, retry loops,
callbacks, filesystem effects, error payloads and native dispatch.
The complete disk surface depends on the volume implementation.

## Handles

K checks device and inode identity before a reopen, includes both
permanent descriptors in the total and detects the first use since
call start. The eviction step returns 0 at the target size, 1 to skip
a candidate in this pass and 2 to check its sync and metadata before
closing. The gather cursor carries unread progress across contiguous
buffers. A return of u64::MAX means the first buffer is still partial.
A real Rust slice is at most isize::MAX bytes.

The replacement for src/native/retire.rs keeps a K NameJournal and the
initialized bytes it indexes. A NameJob is live until completion or the
first failed effect. The K steps select metadata, log length or the
known run length, request space, plan the barriers and commit the unlink.
An unsuccessful sync leaves outstanding names intact. A barrier on a
different directory has no effect. K computes the held total, selects
the Unix leaf, and updates idle, sweep and sync observations.

The host converts the surrounding volume's Entry into the four input
kinds, lends the requested capacity, supplies the seed switches and
executes the requested stat, armed barrier and unlink. It converts leaf
bytes to a lossy String for the observer. Outside retirement, the
descriptor map, opening and retry loop, volume and web bindings still
live in Rust. See [the shared contract](../EXPORTS.md).

## Log

K decodes the epoch and first record from the fixed prefix borrowed by
Seg::begun. This loan is internal to a full unit. Rust still slices the
image and owns its backing storage. K computes append ends, allocation
growth, the reserved position after an uncopied group and the record
cutoff when rebuilding a segment.

Close starts by asking whether the group is open. A positive answer
requires cover, barrier and settlement. After either path it asks the
stream for a floor, then orders write, barrier and publication if one
was supplied. K consumes one reply per effect. The adapter preserves
the error and the floor bytes. It never advances the published end
after a failed barrier. The oracle extracts the original close method
and runs it against a recording stream. Failure prefixes are injected
into the resulting operation traces.

Rust retains web Group encoding and replay, image allocation and copy,
repair vectors, file and stream identity, floor payloads and the
remaining methods. The combined build checks K declarations. The
integrated group uses the Rust web stream.

## Segments

K rejects invalid physical extents and end bounds before the file read.
It compares the number of discovered segments against the root's named
count after the caller compares the identity tuples. The only permitted
surplus is one segment after a root naming just one. A shared frozen
frame adds two units to the covered prefix. A prior chain or a sync
through that prefix avoids a redundant barrier.

The replacement decisions include the ordinary and forced thresholds,
an empty live segment, the barrier on the old file, allocation rounded
to one MiB with two units reserved and compaction at idle. K preserves
the early return when flushing a frozen segment or freezing a live one.

Rust owns the segment and file maps, tuple comparisons, web chain
decoder, staged allocations and buffers, layout and root publication,
barrier execution and original error payloads. K consumes scalar
observations of these objects. The generated Rust code leaves the
original errors at each rejected branch.

## Recovery

The slot scan protects the first, durable and retained heads. It picks
the first vacancy or the lowest generation with stable tie-breaking.
Slot 4 denotes no slot. The checked generation step reserves the
all-ones result for StorageFull. A sync can reuse its former durable
slot as witness only if it is outside the anchor. K compares durable
coverage against the current root and both named ends.

K derives certification ends for shared and separate logs, clamps
the newer head by the chain, accepts only the named zero-tailed
chain without a cut, checks space for a deferred floor and chooses
which copy to resume. A clean chain needs no resume. A retry cannot
re-admit the same covered group.

The K publication controller first requests the root's ends for a
write or sync. Resolution uses the decoded head and its layout. A lone
class member stays in place while a spare receives its copy. A pair
requires room for both generations before the first write. The first
successful write updates the slot array, then the barrier authorizes
the durable replacement. A failed witness preserves that replacement.
A failed restatement restores the pending class for retry.

| Request | Effect |
|---|---|
| 0, 1 | Finish or propagate the outstanding error |
| 2, 3 | Refuse generation exhaustion or an unresolved class |
| 4, 5 | Restore the class before reporting exhaustion or the failed effect |
| 6 | Ask the volume for the synced log ends |
| 7, 8, 12 | Put an ordinary head, a flagged head or a flagged copy of the class |
| 9 | Publish the first write and request the barrier |
| 10 | Advance the durable slot and put the witness |
| 11 | Publish the completed final write |

The adapter loans a web Slot, the hydrated layout and the four live
volume slots. It still materializes the fields sent to the codec and
holds the Resolution object across calls. Rust owns the file effects,
error payloads, lease and log maps, directory sweep and physical repair.
The source file remains partial.

The separate comparison in oracle/volume.rs compiles one host with the
original heads.rs and a second with the exact replacement. A seeded
case compares both attempts, including the error kind and text, ordered
requests, offsets, slot contents, durable index, saved layout, protection
and generation. A cut can fail the ends lookup, either put or the barrier.
The second attempt has no injected failures. The scalar oracle obtains
the next request from the original trace at each reachable prefix.

## Fill

K selects room, aligns the fill start, checks the half-room threshold
and tracks witness debt identity, request counts and maintenance bytes.
The request that first observes debt leaves the count at zero. Request
eight and a write past 4 MiB are different deadlines. The reference
sets AHEAD to zero on Apple. The differential suite also passes the
Linux and Android room size and both seeded and ordinary minima.

Rust still owns the mutable log, the window storage, the stream and
barriers, selection of candidate maintenance writes, fill scheduling
and the writes and allocation themselves.

## Volume

K caps the initial read at the format size. It keeps a failed version
check ahead of any length error and calls the web provider's
sw_slots_length to distinguish the old three-head layout from damage.
The adapter preserves the exact version error. On successful decode K
selects a requested epoch or the saturating successor of the recorded
one. A requested epoch can equal the recorded value. The implicit
successor still goes through the web validate_epoch operation.

K checks the log and run filename grammar, including canonical decimal
notation and u32 bounds. The caller supplies one Unix leaf. The
volume check imports the core decimal helper. The joined build has one
definition.

K checks membership and measured entries, rounds the live log's end,
keeps floor space with saturation, and chooses Busy, Full, success or
a resize before admission. It chooses the first byte to reserve for a
run, propagates an absorbed error on success, and gives a recorded stop
priority over unwinding a failed operation. Only failed calls without a
stop roll back newly made paths.

Rust still computes the web reservation and owns the volume, maps,
leases, manifest decoding, file I/O, error payloads and unwind loop.

## Native

The partition accumulator uses two u64 limbs. The next high limb
includes the old low limb shifted by 24 and the carry from multiplying
by 315. The adapter loans at most 65,536 bytes of one segment at a
time and reassembles the result as u128. K adds the account domain,
chooses which lengths to include, writes their little-endian bytes
into the hash and selects the offset or prior state. Empty strings
still have a first loan. Each generated hash case also runs both full
public functions against their originals, including text split within
a UTF-8 scalar, empty names and control characters.

K recognizes selector and incarnation leaves, rejects the reserved
stage suffix, chooses republication and marker cleanup and determines
the pass in which directories must be judged before removal. Rust
retains directory handles, leases, path resolution, the callback and
batch contents, web initialization and I/O.

The inventory labels four nested r4_tests files as src. They compile
only under cfg(test) on the parent explore_tests module. Preserve the
inventory kind. A replayed status here describes the Rust cases only.
The reference history generator and oracle remain in Rust.

The six direct cases in r4_tests.rs pass the layout size to the K
volume check. The three-slot case stops before partition operations.
The five current files pass this check. The volume and native runs
retain the original Rust assertions on all later behavior. See
native/r4.json and run python3 -B checks/trace.py native from the
crate root after both standalone integrations.

## Store

K decides whether a debt-only probe waits and whether a bulk offer
must consult run space. It evaluates the log and space thresholds and
the reserved replay room. The maintenance controller counts held
turns, recognizes the transition out of service and chooses the flush
path. After a slice it requests the due probe, idle work, or a fresh
due result in order. A refused rest settles its original failure
without another probe.

K uses the web-host provider's wh_rate for numbered stores. For the
observe API it combines that rate with the peak size and pressure
limit to bound the number of held slices. K rounds up the final
partial slice and saturates the result at the u64 limit.

The web-host K provider also owns the 14 ledger words. K processes
open, charge, refusal, read and payment, answers both queries and
prices the final entries of a batch. The adapter borrows lengths,
supplies Pace and lends the backing array. The log, service cells,
web handle, callbacks and error payloads remain in Rust.

The comparison runs the pinned web-host debt.rs and the adapter on
separate state. After each operation it checks every ledger word,
the owed flag and state at 0, 4096 and 4097 bytes. It also checks
batch pricing after replacement and deletion. File-host always
uses seed zero. Provider-only test modes are outside this contract.

## Probes

K reads the decimal edit grammar as a byte stream. Each field accepts
one optional leading plus and at least one digit. A delete uses a
single minus in place of length and word. State 12 refuses a malformed
token, a key above u32::MAX, a length above 8192 or a word above
u64::MAX. The adapter stores three running field values and returns
the Rust Edit with K's chosen shape. This interface does not depend
on the total string length fitting u32.

K selects findings for each matching prefix and compares the two
readers' verdicts. Rust supplies map equality and error classification,
matches the durable prefix, maps results to the public strings and
performs the actual guest I/O. The integration includes the pinned
guest as a test module so its original ledger and reader cases run
without a power cut. It leaves the deliberately failing ignored seed
ignored. There is no claim of hardware power-loss testing.

The remaining rows cover host measurements, profiling, SQLite sync
and benchmark drivers without an all-case replay.

## Earlier failed checks and recovery

The following excerpts preserve failures before the passing checks.
The lane's BLOCKERS.md and the crate's research.md give the reproductions,
input changes and limitations.

* The full workspace stopped with `failed to get ibex-bc` and
  `you are in the offline mode (--offline)`. A projected store workspace
  and one missing-package fetch for hashlink 0.12.3 and nix 0.31.4
  allowed offline locked runs.
* The first capture stopped with `FileNotFoundError: [Errno 2] No such file or directory: 'oracle/vectors.txt'`.
  The Rust answers are now committed and regenerated for comparison.
* Darwin rejected `ar: illegal option -- D` and
  `ld64.lld: error: could not load TAPI file` with `unknown architecture`
  for arm64e.x1-macos. The current compiler accepts the system archive tool. The driver selects the Apple linker.
  The first transitive adapter link gave `error[E0463]: can't find crate for fh_k`.
  Supplying the dependency search path resolved it.
* Earlier compiler probes reported `[LSR0203]` for a record argument across
  modules, `[LSR0101]` for u128, `[LSR0105]` for a mixed-width shift
  and `function 0 failed Lean cutpoint check` for a quotient used as
  a loop bound. A joined function root, local K pricing arithmetic,
  an explicit shift width and a named loop bound address them.
* The initial oversize, needless and unlimited mutations each returned
  `{"ok":true,"passed":20,"failed":0}`. The record_charge mutation
  returned `{"ok":true,"passed":22,"failed":0}`. The revised mutations
  and new seed, extent and refusal boundaries detect all four.
* Scalar probes found division by zero at (4294967295, 0) and
  (2147483647, 4294967295, 0). Positive denominator preconditions
  eliminated both. The extra counter-limit replay originally returned
  `{"ok":false,"passed":2,"failed":1}`. Explicit release rollover now
  agrees with Rust. Nine vectors and five mutations guard those edges.

* The isolated metadata check found a refused NotFound callback
  incorrectly treated as a missing file. The observed result was
  `Ok(())` instead of `Err(NotFound)`. K now separates observation
  failures from operating-system lookup results. Using separate Cargo
  targets also removed a synthetic observer test from the stock
  test binary. research.md records the failures and corrected counts.

* The old wasm32 error `unknown type name 'LaserArena'` was resolved
  by compiler update 4. The optimized __multi3 failure was resolved by update 6.
* The volume helper initially failed with `[div_zero]`. It now guards
  the divisor. A hash mask mutation initially passed 60 tests.
  Boundary vectors at the first fifteen carries now reject it.
* Native integration first failed with `E0425: cannot find function
  name_hash in this scope`. The unframed publication hash now uses
  the same K accumulator. The compiler transition triggered
  `AssertionError: inputs changed during check` for fill, volume and
  native. Fresh runs replaced those mixed results.


* The initial update 6 join failed its zero-counterexample check on
  test fixtures. The scalar falsifier reported
  `Unsupported("cross-module call ... requires PilotState::new_program")`.
  The fixture check now classifies only this exact unsupported case
  and runs the full graph. Production keeps the zero-counterexample rule.
* A mutation replaced the pending-map decrement with zero. I stopped
  that nonterminating sample, bounded the shift count, and reran the
  edited file. The repository gate also reported
  `spawnSync python3 ETIMEDOUT`. The reference validator and the
  unchanged gate passed on retry. The fifth join was interrupted by
  the compiler transition. All twelve groups ran again on 3214567e.

* During the header integration, four runs of the repository check hit
  the shared 60-second budget with `spawnSync python3 ETIMEDOUT`.
  The separate validator found zero errors. The unchanged `npm run check`
  passed in 27.32 seconds on retry, including 22 cap tests and the
  reference scan of 60,957 files.

* The first recovery build failed with LSR0203, “missing type
  `PendingClass` required by import from `resolution`”. Importing
  that type exposed “missing type `FhResolution` required by import
  from `resolution`”. Both types are now explicit imports. The
  comparison and the three test arms passed after this correction.
  The kmutate runs reporting survivors exited nonzero. The equivalent
  edits appear in the corresponding mutation-survivors.tsv files.
* The first store report retained 37 results from 38 targeted edits.
  The label flush occurred twice. Renaming the charge edit flush_units
  keeps both outcomes. The summary now checks every non-core mutation
  label against the recorded results and rejects duplicates.

* An isolated store probe with a new target directory failed with
  `FileNotFoundError` when creating its fh child. The driver now
  creates missing parents. All ten changed-answer trials passed on
  the next probe and in the full store check.

* The first independent ledger sweep reported `40 seeded, 35 refused,
  0 timed out, 5 SURVIVED`. Disabling credit earned before a charge
  exposed a gap in the fixed tests. The extra history now checks that
  4,097 bytes earn 2,048 units, then spends that credit. The rerun
  rejected that edit. The four remaining changes affect only provider
  test seeds. The first sweep setup also failed with
  `AttributeError: module 'mutate' has no attribute 'consumer_files'`.
  A helper with the same name briefly started an extra test run
  alongside four jobs. I corrected the import before running the sweep.
* The local merge of 31a620780c printed `packfile ... index unavailable`.
  The merge succeeded. Git confirmed ancestry
  and reported zero missing objects in the new range.
