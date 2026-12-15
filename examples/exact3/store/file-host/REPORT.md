# File-host integration

Results recorded for core, identity, disk, handles, log, segments, recovery, fill, volume, native, store, probes. See each group's coverage.csv and NOTES.md for exact ownership and remaining Rust.
The table counts whole Rust files including the full length of partial files.
Rust cases that have no evidence for every input remain uncredited.

| Highest rung | Files | Rust lines |
|---|---:|---:|
| 0 | 69 | 33,031 |
| 1 | 0 | 0 |
| 2 | 3 | 1,979 |
| 3 | 38 | 15,442 |
| 4 | 0 | 0 |
| Total | 110 | 50,452 |

## Identity

K recognizes live SQLite headers, the additional staged application id,
supported native versions, reserved leaves and marker contents. It
decides when a staging name fits, when a directory listing is foreign
and whether preparation still owes the immediate parent.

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

Retirement returns two independent bits. The first requires carrying
previous unlinks before removal. The second requires a directory sync
afterwards. Equality at four files and 16 MiB is allowed. An oversized
first unlink requires only the second barrier. The differential executes
the original private Rust method with recording sync and unlink effects.
The seeded fifth-unlink and immediate-sync paths enter K too. For logs
K retains the larger of allocation and physical length.

Rust owns the ordered maps, descriptor cells, open and retry loop, sync
and metadata checks, syscall and observer results, list of outstanding
paths, lengths sum, error strings and effects. Actual failures stop the
original caller before any later effect. The test harness exercises the
integrated replacements against the original volume and web engine.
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

Rust owns slot storage and encoding, lease and log maps, the durable
publication sequence, observed failures, directory sweep and physical
repair. The adapter projects Option tags and scalar values from the
current Rust owners. A single K result selects the next branch.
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
The reference history generator and oracle remain in Rust.## Store

K decides whether a debt-only probe waits and whether a bulk offer
must consult run space. It evaluates the log and space thresholds and
the reserved replay room. The maintenance controller counts held
turns, recognizes the transition out of service and chooses the flush
path. After a slice it requests the due probe, idle work, or a fresh
due result in order. A refused rest settles its original failure
without another probe.

The log, service cells and web handle remain in Rust. The adapter
performs each callback, stores the updated cells and propagates error
payloads. The browser debt path is external to this crate.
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
and benchmark drivers without an all-case replay.## Core integration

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

## Native evidence

The 18-source native join used Laser 2f0700f0, Exact3 fa6a2bcc and
rustc 1.100.1. Run ./check.sh from examples/exact3/store/file-host.
The results below are in evidence.json and core/evidence.json.
The full rerun at 61e3b747f reproduced both files byte for byte.
Rustfmt and the repository checks passed, including 22 budget tests
and 1,673 references.

* Lean approved 284 sites and left 194 runtime checks with zero
  counterexamples. All 36 records and 273 fields passed the import
  probe, including 72 argument and return calls across modules.
* The 652 tests replayed 39,178 observations on optimized native,
  ASan/UBSan with forced checks and Pilot. All 241 targeted changes
  failed at least one test. The separate independent sample on the
  revised reader rejected all 40 changes.
* The Rust file-host suite passed 1,007 tests with 117 ignored.
  The SQLite dependent passed 56 with seven ignored. All 1,187
  default names and outcomes matched stock. Running two hourly
  cases separately brought the total to 1,065 passes and 122 still
  ignored. The error explorer reported 5,459 failed operations and
  zero findings.
* The integrated probe matched 45 metadata and read observations and
  74 creation, resize, directory and sync observations. It compared
  37 real reads, one live identity, 87,381 exhaustive path spellings
  and one million generated path pairs.
* The omission check covered 28 K binding entries. Early returns
  changed 26 outcomes. The guard detected the absent calls to
  fh_draw_valid and fh_service_default even when the return values
  matched. Only the four named production files changed in the Rust
  overlay. The 514 remaining files and all 51 projected registry
  entries matched the pin.
* Eleven admission pairs ran 592,896 calls each. Median time was
  1,831,000 ns in Rust and 3,015,875 ns in K. The Rust repeat median
  was 1,833,458 ns. Peak process sizes were 2,260,992 and 2,244,608
  bytes respectively. This is a pacing benchmark on a shared host.
  See benchmark.json and ./check.sh bench.

## Portability and next integration

The native build works without a Rust checkout via ./check.sh build.
Read-only shared records can cross sibling function boundaries.
Mutable record arguments, arena parameters and shared private helpers
still need a common root. Pricing uses local K arithmetic because
u128 is unavailable. See the lane BLOCKERS.md for minimal cases.

The crate targets Unix. The extra ./check.sh wasm replay passed 543
tests on 39,071 observations at -O0. All 36 record probes also ran in
wasm32. The full build failed with `unknown type name 'LaserArena'`.
The 107 disk-model observations excluded from wasm.json stay in the
native tests. The optimized subset also failed with
`undefined symbol: __multi3` on a guarded product.

The web snapshot through f871cbfb9 covers groups A through J and a
native policy file in K. The web-host debt include is still absent.
PLAN.md gives the dependency order. The combined join checks
declarations and calls. Each integration test run replaces one
group in isolation.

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
