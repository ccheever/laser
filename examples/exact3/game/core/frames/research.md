# Frame experiments

The primary baseline times 2,000 copies, orders, deduplications and
full result checks of two ascending 500-index runs overlapping by 250.
Alternate arm order and keep the first pair cold. See bench.csv.
The K specialization uses in-place heap sort for unordered u32 targets.
The stable key and permutation scratch in game/data serves arbitrary
types. Equal target indices have no separate identity. The Rust arm
uses the actual shared sort and reusable scratch. Both reuse a Vec of
1,000 u32s. K uses no extra heap. The initial paired process peaked
at 2,304 KiB on Linux. Compiler, allocator and boundary effects are
combined and shared machine noise is uncontrolled. No parity claim.

The first harness link failed with E0463 for exact_game_core because
Cargo put dependencies below build directories. The harness now reads
artifact locations from Cargo JSON. A piped diagnostic also hit a broken
pipe when head exited. The recorded checks capture full output.

## Committing frame state

The K specialization joins Reads' recorder and Looks' immutable
transaction. Game values are u64 words. Interning uses one claim per
declaration. The pool rejects counter or generation exhaustion before
reuse. Aborting walks accepted claims in reverse. Retirement consumes a
claim before dropping its reference. The scope bank changes only after
Looks accepts the whole publication. Compared seven frames at a shared
global call site and exercised withdrawal, duplicate declaration,
cancellation and log exhaustion. The representative test checks live
claim multiplicity after retirement. The initial wasm test gate failed
on gc_frames_world with 1,081 of 1,458 sites approved. Moving the
attempt into gc_frames_step let the same tests pass. No compiler edits.

The relation of reads to scopes is a compact table searched linearly.
The large Rust cost tests still use the host's ordered index. Frozen
types with nested flags and spans require the planned join. The shared
column specialization uses the real Reads column recorder and a checked
sum. A generic Rust callback still needs its host result storage.

## Test boundary and counterexamples

The unmodified core tests and Drift use a scratch overlay. The frame
adapter forwards scope validation, wake and retry decisions, fault
bits, saturation, declaration retention, duplicate checks, sorted
target selection and the fold action. The full K frame transaction
runs separately on recorded values. No runtime move of a Rust Box,
Rc, loan, closure or destructor across the K boundary is assumed.

Kmutate ran with seed 1 and three edits per file. The first ordering
attempt was interrupted. In the completed six-file sample, seven
changes survived. The replay now observes the decision to sort even
when the output order is equal, selects a strict subset of membership,
starts a turn with an empty prior bank, distinguishes rows sharing
a column, checks that a failed prepare cannot allocate and checks both
release capacity and a real staged deadline. The retained edits include
two additional faults in heap child choice and deduplication.

## Release and integration boundary

The adapter overlays only production sources in a fresh scratch copy.
Core and Drift run through generated native bindings. The three release
measurements import the original test files as modules and run with
the release adapter. The Rust host still provides the type-erased Look
and Key implementations, mutable equality, callbacks, panic handling,
proof runs and development counters. The unmodified adapter tests check
the selected K decisions in context. Their counts cannot establish a
whole-file replacement for this specialization.

The provider boundary matters for cost. group.users is a prepared
map and ScopeTable is sparse. The local four-word relation avoids
holding Rust references but scans users, and the staging table scans
existing declarations. Ordering and deduplication are in place. The
membership and declaration scans can grow quadratically. There is no
claim about high-index page retention, allocations at rest or private
comparator counts. The local K value pool and relation are specific to
the immutable game. Consumers must supply the mark stream and storage.
The general host integration needs typed game implementations and the
store's PreparedMap, Staging and Sparse operations.

Native record imports still do not cover the whole nested exchange
vocabulary in this join. A stored slice field gave LSR1001 and a
function type in an argument gave LSR0005 on both 378c10b8 and
2f0700f0. Explicit slice loans with span cursors and statically
selected writers handle this game. The general function, destructor
and unwind tests remain in Rust.

## Canonical key bytes and clock boundary

The session slab uses the same gd_bytes and gd_put as Delivery's
vendor copy of game/data, with an up-front size check for the ordinal.
The consumer retains the span until rows and changes expire. Exact3's
Writer and Owner agree on the twelve samples, including an empty
channel, a NUL, multibyte text, and ordinal u32::MAX. No external
libraries are required. The initial focused replay omitted the
declaration of gc_frames_full and failed with LSR0102. The focused
replay now uses the whole production library.

One of three kmutate edits to the writer takes a redundant error path.
With the early return deleted, the offset passed to gd_put is GD_NONE
and there can be no space for the four bytes. See
[mutation-survivors.tsv](mutation-survivors.tsv). Retained faults
include disabled UTF-8 validation and an exclusive upper clock limit.
The clock probe runs the four timestamps around 2^32 + 1 in the
present_reads case and checks the negative control on both routes.
It checks private wake behavior without the store's incremental index.

## Scope turns and pending breaks

The repeated helper trace uses the Scene from scope_turns. After the
initial frame, 100 edits alternate with 100 resting calls. K projects
the Shown look, rerun count and sorted output on every call, through
the immutable Looks store. Ring tracks and Other stay outside this
projection. The headless trace imports the three routes from
present_machine. To find the current generation for the respawn route,
the harvester uses World.alive on the possible generations because
the fixture uses a private store field. The oracle crate stays untouched.
The projections compare the two published queues at eight and 64 ticks
and check the reuse of the drained queue. They do not measure Rust
allocation or reproduce an unwind from a user comparison.

The additional wasm replay first failed Lean certification with
488 of 892 sites approved for the test library. Moving the sort
into a helper still failed with 489 of 900. Calling the same body
explicitly for the three original turns also removed the loop's
continue edge. The new replay then passed with 507 of 903 sites
approved. This change only affects the oracle.

## Earlier baseline before the fold and edit machines

With 2f0700f0 the release library on both targets had 427 approved
sites and 335 residual sites. The combined core build with these
sources had 5,038 approved and 4,215 residual per target. The two
replay programs passed 56 and 21 checks on the optimized native,
forced sanitizer and Pilot arms and under Node on wasm32. The 297
vector records cover 30 orders, seven shared-location frames, eight
folds, 28 outside-read frames, twelve canonical keys, twelve break
snapshots and 200 repeated-turn frames. See [evidence.json](evidence.json)
for both source hashes and individual mutation witnesses.

An earlier run of [the timing workload](bench-earlier.csv) under Update 3
had medians of 470.09 ms for Rust and 214.33 ms for K per 2,000
iterations. Maximum RSS of the paired process was 2,304 KiB again.
The workloads share scratch where applicable. These are measurements
of target ordering on a loaded host, with no simulation or sparse
mark gathering in the timing loop.

## Update 3 audit

The production join and replay fixtures contain no variable-needle
eq_at, i64 slice, floating arithmetic or unchecked external declaration.
No Frames path was named in SILENT-FINDINGS. The compiler refused no
duplicate declaration in either join. The largest new local loan is a
1,024-element u32 array in the sparse replay. The checked wasm32 builds
and Node runs use the standard stack. Plain imports still do not cover
nested session records and tags. The prescribed ordered join supplies
Reads, Looks and the game/data codec through the lead's providers.

### Shared column

The former one-off fold action could not decide when to start a query,
what to do after a failed callback, or when to install the result. The
new machine issues those requests and checks the persistent slot code
again at exhaustion. A nested call can publish before the outer one.
The old OnceCell implementation is absent from the adapter. The Rust
payload loan is a Cell storing the machine's publication code with the
opaque Copy payload. No Rust code tests cache readiness. The host
executes the caller's own operation and the external query requested
by K. The checked sum specialization uses the same machine.

The replay covers the 32 and 256 member inputs, empty columns, a
checked overflow and retry, exhausted recorder capacity, 224 small
state/event/slot combinations and an out-of-range triple. The separate
typed game exercises a borrowed result, empty query, failed second
row, retry, repeated reads and recursive initialization. It uses
the public interface on both builds. A first attempt to borrow a
self-referencing test closure failed with E0597. The test checks that
the concrete closure needs no drop glue before using ManuallyDrop
to express its one-shot circular borrow. The callback consumes the
link before it recurses.

For a mutation sample, set FRAMES_CORE to the absolute path of the
parent group directory before invoking kmutate. Its copy contains
only this group. Use the same compiler and cache environment as the
main check.

```sh
export FRAMES_CORE="$(cd .. && pwd -P)"
kmutate shared.lsrk --root . --run './check.sh folds'
```

The [40 sampled edits](oracle/mutations/shared.tsv) produced 37 refusals.
Three equivalent edits are explained in [the ledger](mutation-survivors.tsv).
The constant entry response, the ignored earliest flag on a column
and the known terminal state of the closed sum follow from their
call sites. The generic machine still tests reentrant completion.

### Read edits and storage

Publication passes the lengths and the trim flag to K. K asks for
prefix, suffix and membership comparisons by index and emits removals
before insertions. The Rust harness takes the set-difference loop
from publish.rs and the two sizes and operation sequence from the
private read test. It replaces the mutation sinks with edit logs.
Twenty-eight traces compare kind, operand and order on both paths.
The global scope is fixed. Distinct member rows map to their indices
and Before(t) to 500+t, preserving equality and ordering in this
domain. The input to the edit loop is the recorder's deduplicated
list. The repeated read is also exercised through the unmodified
core test.

The private comparison uses the real Store PreparedMap in development
mode. Whole replacements settle 33 and 257 entries respectively.
The six seeded cases compare every ordered key, equality with the
whole replacement and replay count. A private K index maintains
separate published and spare banks for this one reader. It has no
general typed key insertion or abandoned-epoch recovery. Likewise the
three sparse traces use the real Sparse with a minimal scope payload.
The original Rust assertions check pointer equality. The K projection
checks that the row is still at the original loan offset after 512
insertions and that mutating its reads reaches the same slot. Directory
reclamation and the nested-capacity measurements are still missing.

Four writer traces compare release masks for a large key followed by
two short keys. The seed retains the writer. Rust measures whether
the final capacity is at most 32 bytes. K observes the length peak
and release decision. The actual allocator belongs to the typed host.
Neither the dense arrival counters nor the warm one-lookup allocation
law is established by this test.

### Earlier verification boundary

The combined library built 146 joined sources at 2f0700f0. Both targets
approved 5,042 of 9,265 sites with 4,223 residual checks. The Frames
build approved 431 with 343 residual on each target. All successful
returns are marked once per exported adapter binding in the scratch
test build. The check compares that set to the generated ABI and
separately requires a result assertion to fail for each injected
early return. There is no serde codec in the adapter.

The generator compares one million inputs each for name writing,
ordered key writing and ordinal recovery. The input channels include
513,285 valid and 486,715 invalid UTF-8 byte strings. It checks every
destination byte, untouched guards, one-byte-short buffers and
ordinal limits. These projections do not cover arbitrary Rust Key
implementations. The large-writer capacity and typed payload tests
are separate from the byte generator.

### Earlier results

All 120 tests ran on native optimized, forced sanitizers, Pilot and
Node wasm32. The main program has 58 entries, the additional program
49 and the storage checks 13. The full check uses 338 vector records
and refuses 34 retained source changes. The extra five lines of the
typed trace compare callback count, both successful reads, the inner
result, the panic payload and the cached value. The K-backed game
matched the stock game.

The core adapter passed 887 default tests and Drift passed 16. Of 19
ignored core tests, the three measurements in the assignment were run
separately and passed. The ten assigned test files account for 98
default passes and those three measurements. All 17 forwarded ABI
entries returned at runtime. Skipping any single entry failed a result
assertion. The whole-file integration claim is limited to shared.rs.
Both replayed test files remain at rung 2 because the frame driver
and typed store are still partial.

The supplemental checks were added while the main suites were running.
They ran in the same fresh work directory after the main command and
checked the library and main replay digests before extending the
receipt. The current check.sh runs both stages. The group ledger
matches all 16 paths assigned by GROUPS.tsv with no other group
claiming one. An earlier aggregate run failed on Delivery's older receipt. The lead
updated the ledger validation before the clean archive run.

## Independent audit preparation

### Reproduction

The audit started with the coordinator's Update 3 toolchain. Frames
has no entry in SILENT-FINDINGS. The exact compiler pin and observed
Rust version are in [evidence.json](evidence.json). Generate a clean
archive of the whole Laser repository so the group providers are
present. From its Frames directory follow the [check instructions](README.md).
The wrapper builds in scratch, discovers Rust libraries and their
search directories in Cargo artifact messages and uses the toolchain
on PATH. It keeps intermediate results separate from the final receipt.
The host here was Linux x86-64. macOS arm64 remains untested.

The combined core release join passed on both targets with 170 sources,
5,960 Lean-approved sites and 4,866 residual checks. The Frames-only
build with RUST_TREE unset passed with 449 approved and 348 residual
checks on each target. The aggregate validator read 166 unique paths.
It preserves the root assignment's extra line per file. The 16 group
rows use the exact wc -l counts from the pinned Rust files. The
tracked group and aggregate files are a separate issue. The older
core/coverage.csv still repeats all 16 rows. Only the lead can
remove those copies. See [the request](NOTES.md).

### Boundaries

The driver validates mark alignment, row widths and tag ranges before
using a mark. A malformed bank fails before a conflicting turn or a
short destination. Non-clock outside reads win over simultaneous
deadline wakes. The first refusal survives cancellation. Writer tests
distinguish entity look types from instance ownership and check which
declaration survives a conflict. The K tests include malformed
edit completions, exhaustion on just one side of a suffix, competing
publication failures, stale free-slot bytes, exhausted generations and
claim counts. The typed fold adapter translates the K reentrant request
back to the Rust panic and preserves the inner published result.

An initial settings fixture failed with LSR0109 because its arguments
were out of declaration order. The corrected constructor follows
GcSettings. The initial mutation setup for driver and targets failed
with FileNotFoundError when a subtree archive was addressed relative
to the repository root. The rerun used the directory containing each
implementation as the mutation root.

### Mutation sample

From the Frames directory with the ordinary compiler environment set,
use the following commands. Each command runs against the copied K
implementation. Provider files come from the parent group directory.
Use a scratch path for any --out report. A surviving mutation makes
kmutate exit nonzero.

```sh
export FRAMES_CORE="$(cd .. && pwd -P)"
kmutate shared.lsrk --root . --run './check.sh folds'
for file in keys targets driver scopes present publish; do
    FRAMES_SUBJECT="$file" kmutate "$file.lsrk" --root . --run './check.sh mutation'
done
```

The [saved samples](oracle/mutations/) contain the default seed and
limit runs, with durations and source excerpts omitted. Shared used
the fold replay. The other six used development wasm32 with Node.
Keys used only its codec cases. Publication and the first driver and
target snapshots included the extra cases. Scopes and present used
the main replay. Later runs may refuse more edits because the tests
grew after each sample. The initial key run had 26 refusals in 28
trials. Removing the size check could let a sentinel-length key
modify the destination. The revised writer checks the numeric cursor
before writing. Its tests reach both sides of the limit without
allocating a four-gigabyte buffer. Its 24 new trials replace the
earlier 28 in the totals.

| File | Sampled | Initially refused | Caught by added cases | Equivalent |
| --- | ---: | ---: | ---: | ---: |
| driver | 40 | 36 | 4 | 0 |
| keys | 24 | 23 | 0 | 1 |
| present | 40 | 37 | 2 | 1 |
| publish | 40 | 36 | 4 | 0 |
| scopes | 40 | 37 | 2 | 1 |
| shared | 40 | 37 | 0 | 3 |
| targets | 40 | 37 | 3 | 0 |
| Total | 264 | 243 | 15 | 6 |

The main replay rejected all 15 changed programs after the new tests
were added. The full check matches each saved survivor against a live
mutation witness or an [equivalence argument](mutation-survivors.tsv).
The samples give no exhaustive guarantee.

### Paired target ordering

The [eight Update 3 pairs](bench-update3.csv) from the archive gave medians of
129.20 ms in Rust and 49.73 ms in K for 2,000 overlapping orders.
The host reported a 19,200 KiB peak resident set for the child process
via wait4. That figure can include the launcher footprint. It cannot
attribute memory to one implementation. The earlier baseline used an
external timing tool. Shared-host load and the measurement method
differ between runs. Neither timing exercise measures the full game.

### Clean archive result

The initial clean run failed the registration test included from
render-core. The suite binary reported 558 passed, one failed and 17
ignored. Removing the version lookup had selected the default Bun.
The failure was “Bun 1.3.14 is older than the pinned Bun 1.4.5”.
The adapter now checks the versioned installation described by the
game, using HOME and the packageManager pin from the reference tree.
The same registration test passed in isolation and in the full rerun.

The full rerun started from git archive 9a07b0e73 with fresh build
directories. All 78 files in the archived Frames directory had
identical digests before and after the Rust-free and full checks.
The [receipt](evidence.json) was copied from scratch after verification.
It records 74 main, 50 additional and 13 storage tests. All 137 ran on
optimized native, ASan/UBSan, Pilot and wasm32. There were 338 committed
vector records, 49 retained changes refused by replay and 1,000,000
generated inputs per byte operation. All 486,715 invalid UTF-8 channels
agreed with Rust on refusal.

The scratch adapter passed 887 default core tests and 16 Drift tests.
Core ignored 19 by default. The ten assigned test sources accounted for
98 passes and three ignored measurements, which ran separately in
release and passed. Each of the 17 bindings returned during integration,
and all 17 injected early returns failed their result probes. The five
typed fold observations matched Rust. Only shared.rs has a whole-file
runtime replacement. The remaining driver, storage and typed Look
obligations are unchanged.

## Independent review and Update 4

See [the finding-by-finding response](AUDIT-RESPONSE.md). The seven
source samples in [seed13](oracle/mutations/seed13/) used the commands
above with `--seed 13`. The current compiler reran the retained edits
from both samples. No production answer was contradicted by the review.
The old tracked root duplicates have been removed. The compiler change
occurred after the review and during sampling. A first aggregate run
stopped with `AssertionError: ('delivery', '2f0700f0c59dbe568fb89bcc0548a577065dcede')`.
The group path and count validation is independent of that check.

## Retained rows and dependency edits

The independent review found a second delta implementation in
`judge_publish_retained`. It was correctly disclosed as Rust. Both
paths now use the same K requests. In the release-only branch the
adapter supplies trim=true, performs the requested typed comparisons,
and applies the requested map edits. The release fixture changes a
timer threshold from 2 to 4 at tick 1. K's completion request is
observed inside the retained branch. The six [stock outcomes](oracle/retained.txt)
include sleep at tick 2, one change at tick 4 and sleep at tick 5.
The first overlay attempt failed with ValueError, substring not found,
because the earlier writer rule had already replaced the following
line. The section boundary now matches the forwarded writer call.

### Immutable slot path

The first oracle filter `instance_edits` selected zero tests. The
module is named `present::instance_edit_tests`. The current harvest
requires a nonempty, successful run for that module and present_cost.
It extracts unseeded counts from both original Rust binaries, checks
the second independent lookup measurement, and compares the eight
[retained vectors](oracle/warm.txt). Columns give the workload, number
of staged rows, changed rows, expected publication writes and probes.
The instance vectors model Changed and Kept under one owner. The
writes cases derive the changed prefix from the measured report.
For entity vectors each staged row changes.

The K planner checks strictly increasing slots, validates each birth
and compares one immutable token per slot. Equal rows consume no edit
space. For a change it copies the four key words, slot, saved birth,
scope and new token into a Looks edit. It records a release only if
the former previous version exists. A private copy of the Looks header
tracks preparation. The shared publisher preflights log, edit and
retirement space before writing. Success installs the header. A stale
hint, active transaction or short retirement list leaves the old
serial, epoch and rows unchanged. Four retained edits test duplicate
slot acceptance, reversed equality, missing staging and a lost header
write. Kmutate refused 40/40 sampled edits using the same seed 13
and `FRAMES_SUBJECT=warm` in the mutation command.

The new compiler supports byte arena loans. Calling as_slice on an
Arena[u64] produced LSR0107. The four-arm replay lends 32 rows at a
time, including a partial tile, and checks prior values, releases,
event keys and the visible serial. The native ABI comparison separately
lends all rows in one call and checks every descriptor for each case.
The largest input is 64,000 rows. This addresses retained slot work
only. Warm-up, changed-key fallback, general owner indexing, seeded
extra searches, typed allocation accounting and release timing still
depend on the Rust game. The test does not infer a full game's
allocation count from the planner's use of borrowed slices.

## Update 4 measurements

The [eight paired rounds](bench-update4.csv) from archive 4487bc594 gave
105.35 ms Rust and 45.04 ms K medians for the same 2,000 overlapping
orders. The combined process peaked at 19,200 KiB according to wait4.
This is the ordering kernel on a shared Linux host. The extra retained
path was outside the timed loop. The merged core build joined 187
sources. Both targets approved 6,383 sites with 5,165 residual checks.

## Update 6 baseline

The complete unmodified group check at b6a8643bd7 passed with compiler
335a4d45. Each target approved 482 sites with 371 residual. All 151
tests and 63 live edits ran again. Core passed 887 cases, Drift 16,
and the assigned ignored measurements passed separately in release.

The original seven default samples ran on 2f0700f0. Seed 13 started
on 2f0700f0 and crossed to 9d7587d8 during the publication, present
and scopes sweeps. Per-trial hashes were not recorded at that transition.
The retained-row sample ran on 9d7587d8. These historical samples are
kept separately from new Update 6 trials.

## Typed preparation in the private game

The largest remaining file is present_prepare.rs. Its Fragile Look
compares by value but drops by both value and copy number. The new
[copies provider](copies.lsrk) therefore separates identity from
equality and keeps the previous copy after its visibility expires.
The K game lends live, staged and retired arenas to one operation.
A refusal before commit leaves visible cells, changes, breaks and the
latest deadline alone. Dropping a copy advances the release cursor
before an interruption. Reentering drains that queue first.

[The Rust fixture](oracle/copies.rs) uses the source test's Member,
TrackedScene, Control, Fragile and fragile_scene with the stock Sim.
It observes three entities per frame. The first 18 sequences cover
countdowns 0 through 4 and matching or missing drop identities.
The remaining 32 vary the base and interruption position with a fixed
seed. A change of instance key produces six edits across three owners.
The [174 observations](oracle/copies.txt) also include each immediately
visible previous value and copy number. The deadline sentinel is
encoded as byte 255 only after checking the generated range.

The production core join exports every public function on wasm32.
It refused a public function taking an arena at that host boundary.
The private game instead imports its operations and types directly
and exports scalar tests. Both the Rust-free build and full check
compile and verify the imported graph separately on both targets.
The corpus leaves other games, dependency snapshots, seeded internal
faults and staged allocation measurements outside this projection.

## Staged cleanup in present.rs

The linked adapter now takes the next action and row from
[gc_frames_cleanup](cleanup.lsrk). A destructor can unwind between
requests. The active scope stays available until K requests completion.
The adapter performs the typed operation on the designated slot.
It still holds the erased buffers and performs their actual disposal.
The closed game above instead implements disposal directly in K.

The scratch harvester runs the original cleanup loop against logging
buffers. Its 256 traces cover every flag combination at lengths 0
through 3. Additional tests reach the final u64 cursor and malformed
completions. All 18 binding bypasses failed, and the linked preparation
and machine test filter passed 47 cases, including nested modules.

## Present machine replay

[The machine game](machine.lsrk) uses named comparison operations for
Compared and Allocated. The four call routes select an entity, entity
instance or global instance. Each test changes its inputs on every
attempt. A caught comparison leaves the track, compared value, sibling
and break batch unpublished. The proof path uses a separate copy of
the picture. The private seed clears the interruption on just the
incremental side. Timing is integer ticks, with the original constant
track receiving no variable floating input.

The [fixture](oracle/machine.rs) links stock Sim with the test game's
original declarations. It captures 32 comparison frames plus the 36
allocation observations for N=2 and 16 with and without a second
interruption and with sleeping or changed scopes. K owns the holder
counts, separate staged and published slots, the destructor trace,
the retry stack and the replacement allocation. It consumes requests
from the same cleanup scheduler as the linked game. The two private
seeds lose the stack or requeue a consumed slot. Both violate the
original observations. The headless replay also appends a duplicate
per tick for the 8 and 64 tick private controls. The separate nested
retirement source is outside the Frames assignment.

The first sample exposed an unchecked route boundary and an
unobservable equality result. The revised game refuses route 4,
exposes the comparison result directly and lets the caller inspect
the actual staged candidate on both successful and interrupted release.

## Resource users and high scopes

[The sorted reader arena](readers.lsrk) pairs a resource slot with
each reader. Registration preserves strict key and scope order.
Lookup descends to the first possible reader, then appends just that
resource's interval. Exhaustion reports the appended prefix.

The [fixture](oracle/readers.rs) calls both original development
checks on 1,000 and 64,000 entities and includes their seeded dense
storage and linear scan. The vectors compare the checks' Boolean
outcomes and verify the reason each seed failed. The K side counts
actual probes and materializes the dense seed. It compares with the
Rust bounds, without asserting equal tree layouts or identical probe
counts. Store's positioned mark cursor and a persistent all-dependency
index are still missing.

Calling a sibling once per inserted row made Pilot slow enough to stop
the initial run. The replay now builds its sorted input in one local
loop and passes the arena to the sibling for registration and search.
The 64,000-row loan grew Wasm memory and invalidated the host's data
view. The harness reacquires that view after calling K.

## Instance edits

The [Instances game](instances.lsrk) fixes the instance key to piece,
so the entity and the Changed or Kept discriminator determine a row.
The game stores those typed rows and a spare owner index in K arenas.
It resolves arrivals by scanning the occupied portion of the first
256-owner band, then appends the new batch and replays its index.
The re-search seed performs an independent binary search for each key.
The retained path validates each owner's slot, moves the previous
value on change and leaves equal rows unwritten. The game also runs
the mirrored index, repeated judgment and forced rewrite seeds.

The original private tests print counts for retained judgments, index
replays, lookups and writes. The [vectors](oracle/instances.txt) keep
these counts. For arrivals the Rust assertion compares steps against
a bound, and the K index has a different layout. The vectors retain
the bound and which side each run reached. For ordering and mirrored
insertion the source checks emit no counts. The harvester requires
both named Rust tests to pass, and the replay compares the same
nonzero and excess-work predicates. Allocation failure discards the
candidate arenas, so this specialization assumes fresh staging banks.
It does not replace the live game's heterogeneous PreparedMap.

## Declaration index and Update 6 measurement

The [scope index](declarations.lsrk) keeps typed u32 keys and payloads
in the first declaration order. It scans backward below 84 live rows.
At that threshold it builds a linear probing index with one-based row
offsets. Probe wrap and allocation refusal have separate tests.
The stock harvester takes the declare method from present/scopes.rs
and the five round sizes from the private scope_turns test. It uses
the actual OrderedMap with the one-key specialization. The test crosses
83 and 84 in both directions and checks every output pair, including
the private seed that keeps the first value. The larger cases check
the probe bound on 1,000 and 8,000 declarations. Mixed Look identity,
checkpoint storage and allocation accounting still require the typed
game. The scratch provider bounds index size by twice the input count
and rejects lengths over 2,147,483,647 before doubling.

The [first eight ordering pairs](bench-update6-before-merge.csv) on Update 6 gave median times of
135.37 ms in Rust and 57.34 ms in K per 2,000 overlapping orders.
The combined child peaked at 20,736 KiB. These measurements cover the
ordering kernel only and include contention from the shared host.

## Mutation evidence on 335a4d45

Each [Update 6 sample](oracle/mutations/update6/) uses the compiler
in its pin file. To regenerate a sample from the Frames directory,
set TMPDIR to a scratch directory and run this loop.

```sh
for subject in copies cleanup machine readers instances declarations; do
    kmutate "$subject.lsrk" --root . --run "./check.sh $subject" \
        --seed 13 --out "$TMPDIR/$subject.tsv"
done
```

The check returns nonzero on survivors. The sample preserves the first
six columns from the sweep of the current production source. New tests
addressed the behavioral survivors. The full command runs these edits
again, requiring a named failing K test. Each remaining survivor has
an argument in [mutation-survivors.tsv](mutation-survivors.tsv).
The receipt counts individual sampled positions. An equality change
in instances occurs twice on one line and shares one explanation.

| Source | Sampled | Initially refused | Refused by added cases | Equivalent |
| --- | ---: | ---: | ---: | ---: |
| copies | 40 | 39 | 1 | 0 |
| cleanup | 40 | 39 | 0 | 1 |
| machine | 40 | 38 | 0 | 2 |
| readers | 40 | 37 | 3 | 0 |
| instances | 40 | 29 | 8 | 3 |
| declarations | 40 | 36 | 0 | 4 |
| Total | 240 | 218 | 12 | 10 |

The earlier machine revision left six changes alive. The revised
interface exposes the staged state. A first declaration sweep left
seven changes alive, including the doubling guard. Testing a separate
size function at 2,147,483,647 and its successors now covers that
guard without a multi-gigabyte allocation. The four remaining edits
affect full-table handling. A table with twice as many slots as
input rows always has a vacant slot for the wrapping search.

The older suites retain their saved samples. The main and additional
tests now also link cleanup, and a pending-break seed adds one test
to the additional suite. The original implementation files are
unchanged. The full check still runs their live fault witnesses.
No variable floating-point inputs enter the new games. Timed uses
the original fixed positive-zero Track and integer deadlines.

## Integration refresh

The first clean archive at 0f8fe6e000 passed the Core, Drift and
release runs. Receipt generation then failed with FileNotFoundError
for instances.txt. Its private input harvester had already compared
the fresh vectors in memory. It now returns those same 26 rows so
the main program can save them with the other scratch observations.

The merge at d620eb944c brought a wider Reads slot type and the
lead's fix for the GcStatus import probe. The public record probe
now accepts 37 of 49 layouts. The Frames library uses the core join
for its sum-bearing dependencies. The private games import each new
record directly from the module that defines it. The merged Frames
build approved 485 sites with 375 residual checks on each target.
The six separate programs have independent counts in evidence.json.
The full core join now has 209 sources and verification approved
6,895 of 12,535 sites on each target.

The new [benchmark](bench.csv) gave medians of 120.29 ms Rust and
53.91 ms K for 2,000 overlapping orders across eight rounds. The
combined child peaked at 24,472 KiB. As before, these figures describe
the small ordering routine on the shared machine.

## Clean archive result on Update 6

Archive 6545f1f606 ran from a fresh Cargo and Laser cache with
CARGO_PROFILE_DEV_DEBUG=0 on Linux x86-64. The 78 main, 51 additional,
10 warm, 13 storage and 124 new game tests passed on all four paths.
The receipt counts 886 vector records and 91 live refusals. Each
key entry also matched one million generated inputs. All 18 linked
bindings returned during tests and all 18 bypasses were detected.
Core passed 887 cases with 19 ignored. Drift passed 16. The assigned
files passed 98 cases by default and three measurements in release.

The archived group files matched their initial hashes after the run.
The receipt records both tool digests. In scratch, changing either
tool hash, the compiler pin or one source or replay in each of the
six graphs made the input check fail. Restoring those files made
the check pass. The original Core test directories and Drift sources
matched the overlay byte for byte. The macOS linker branch remains
untested here. These are local results without a new independent
audit.

## Shared Look operations

The eight rows named by the lead now use the shared
[buffer](../shared/look_buffer.lsrk), [comparison](../shared/equality.lsrk),
[lifetime](../shared/boxes.lsrk) and [declaration](../shared/declaration.lsrk)
operations where applicable. These are imports in closed game graphs.
The check resolves sibling imports in scratch and compares each source
byte for byte with the provider. It includes their bytes in the game
digests. The join keeps the public session ABI. No host address or
arena escapes a game invocation.

* In preparation the Fragile control owns one countdown for the batch.
  The low word determines equality. The box serial identifies a copy.
  Brittle fails during cloning and leaves an empty destination.
* The ordered arrival path fills the original box and clones into a
  spare. Retained stages reuse the physical hint only at the saved
  owner, Look and birth. The first 45 Field records cover five sizes
  and nine presentations with changing and sleeping values. Twelve
  owner competition records come from the debug present_fixes game.
  A stale birth costs the rejected read plus the fallback scan.
* Publication keeps a pending count and a release cursor. A last clone
  failure cancels all reservations, including the incomplete candidate.
  A comparison failure keeps the old visible values. A destructor can
  fail after taking its value. Resuming the drain sees that empty box.
  Fifteen stock records exercise the batch. The separate full loan
  publishes through Looks and releases retired tokens from the same
  pool that supplied the hints. The forced short edit loan checks
  rollback before the successful presentation.
* Scope turns reuse the five harvested rounds of lengths 3, 83, 84,
  83 and 3. Within-run repeats coalesce before reservation. A second
  scope gets status 3 while the first holds the row.
* The four machine routes call Compared. Allocated compares equal
  even on rerun with a fresh allocation. Its drop serials and claim
  counts are read after each interrupted and resumed cleanup.
* The instance game has one piece per entity. Reverse visitation keeps
  births stable. The Look judgments are counted separately from the
  source's ordering judgments. The one matching probe per declaration
  is charged from the shared lookup.

### Field measurements

The [Field entry](oracle/field.lsrk) spawns zeroes in a Value arena.
Each tick increments every Value. [Presentation](field.lsrk) appends
the sorted arrivals once and then stages Seen through the retained
declaration bank. It checks added plus changed on every presentation,
the previous and current payloads and one judgment per retained key.
The timed call excludes ticking. It includes the value checks.

The [stock log reader](oracle/field.py) takes the original debug tests'
observations in single-threaded order. The [vectors](oracle/field.txt)
hold size, seed, changed count and refusal. The search-only test prints
only a bound and probe count, so its changed column gives the Field
invariant. The fault checks use the source predicates. Index shapes and
growth policy differ, so the exact seeded probe and allocation totals
can differ. Seed 1 performs a second lookup, seed 2 materializes a fresh
declaration vector and seed 3 discards the hint and searches by owner.
The search charges each inspected slot and the subsequent physical probe.

An unmodified release archive, a build with forced checks under ASan
and UBSan, a separately observed native executable and the release Wasm
module must return identical reports. The [native observer](oracle/field.c)
wraps the generated presentation symbol and counts malloc and realloc
in the generated translation units. It forwards calls unchanged.
Wasm reports the populated fresh vector and probes. Allocation numbers
and elapsed time come only from the native observer. The 120-step case
retains 100 durations after discarding the first 20. Pilot exercises
small controls, including malformed tick data. The large workloads use
the compiled targets.

| Rows | Changed on step 9 | Normal reads | Normal allocations | SecondLookup reads | FreshRun allocations | SearchRetainedSlot reads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1,000 | 1,000 | 1,000 | 0 | 9,987 | 5 | 9,987 |
| 64,000 | 64,000 | 64,000 | 0 | 1,022,481 | 11 | 1,022,481 |

### Mutation checks with shared imports

The [new samples](oracle/mutations/seams/) record seed 13 and the
compiler pin. Run from Frames with TMPDIR outside the checkout.
The mutation copy needs the path to the same core providers.

```sh
export FRAMES_CORE="$(cd .. && pwd -P)"
for subject in copies staging batch machine instances field; do
    kmutate "$subject.lsrk" --root . --run "./check.sh $subject" \
        --seed 13 --out "$TMPDIR/$subject.tsv"
done
```

| Implementation | Sampled | Initially refused | Refused by added cases | Equivalent |
| --- | ---: | ---: | ---: | ---: |
| copies | 40 | 36 | 2 | 2 |
| staging | 40 | 36 | 3 | 1 |
| batch | 40 | 38 | 1 | 1 |
| machine | 40 | 33 | 3 | 4 |
| instances | 40 | 34 | 0 | 6 |
| field | 40 | 35 | 2 | 3 |
| Total | 240 | 212 | 11 | 17 |

The six sweeps returned nonzero with the listed survivors. None timed
out. See [the equivalence arguments](mutation-survivors.tsv). The two
positions for the same instance equality edit share one explanation.
The unchanged implementations keep their earlier samples. The full
check also skips gc_buffer_stage and separately substitutes the previous
token. The first change fails test_gc_frames_staging_0 and the second
fails test_gc_frames_stage_limits. The unused import is removed for
those two changes so a compiler diagnostic cannot satisfy the check.

### Update 7 measurements

The clean run used compiler 3214567e49a7c269f30b969994aa3e2fde1541a2.
At 64,000 rows the median Field presentation over the last 100 steps
was 51,042,389 ns. The range was 16,383,803 to 87,922,713 ns. The
first 20 steps are excluded, as in the Rust test.

The [eight ordering pairs](bench-update7.csv) measure 2,000 overlapping
orders per round. Median times were 321.44 ms for Rust and 164.15 ms
for K. The paired process peaked at 24,880 KiB. Shared host
contention varied across runs. Keep each Rust and K comparison within
the same run.

Lean approved 487 of 860 library sites on each target, two more
than on Update 6. The release entries have these counts in both
the Rust-free build and the fresh archive build. Each row describes
the entry reported by verify. The imported modules have their own
sites.

| Entry | Approved | Residual |
| --- | ---: | ---: |
| field | 8 | 2 |
| batch | 12 | 26 |
| staging | 24 | 35 |
| copies | 90 | 40 |
| cleanup | 11 | 10 |
| machine | 43 | 34 |
| readers | 12 | 8 |
| instances | 48 | 15 |
| declarations | 18 | 18 |

### Archive verification

The clean archive at dbdf3c8f03 passed with fresh build and compiler
caches on Linux x86-64. The run left every file under Frames unchanged.
The receipt records 311 K tests across optimized native, forced ASan and
UBSan, Pilot and wasm32. It also records 966 stock observations and
102 live refusals with named failing tests. Three key operations each
matched Rust over a million inputs, including 486,715 invalid UTF-8
channels. The linked overlay passed 887 Core tests with 19 ignored
and 16 Drift tests. The assigned files account for 98 default passes
and three ignored measurements run successfully in release. All 18
runtime bindings ran and each bypass was refused.

The nine standalone programs account for 360 sampled positions across
the recorded pins. Of those, 324 were initially refused and 14 more
failed on the added tests. The remaining 22 equivalent positions are
explained in the ledger. Separate scratch runs also refused seven
earlier arrival faults and three preparation faults after migration.

The stale input check rejected ten changes in game modules, tests or
the observer, four changes to shared providers and three changes to
the recorded compiler, checker or pin. Restoring the inputs passed.
The compiler and Lean checker were unchanged during the run. The macOS
linker branch was untested. The observer ran on Linux only.

## Scoped instance keys and Field callbacks

The shared provider revision at 03cc742837 supplies presentation,
typed reads and scoped instance keys. The two requested rows still
have open work. See the [provider requests](NOTES.md#for-the-lead).

### From a writer to a published declaration

The two components in Conflicting run in different groups. Both write
the string "same" for the same entity. The original owner reports scope
(0, 0) and eight bytes, starting with the little-endian length four.
The [new harvest](oracle/fixes.rs) reads that scope and key through
the stock instance iterator. The replay interns the bytes separately
for each declaration. The token of the interned claim becomes the
owner in GcDeclaration. The live row, its proposed update and the
competing candidate hold three claims until the conflict is resolved.
On refusal both incoming claims are cancelled. The old token and
payload must still be readable with one claim. With the duplicate
seed the winning declaration publishes before the displaced claim
is dropped. A different Look type at the same instance still conflicts.

A second test uses equal bytes under different owner scopes, including
a changed namespace and index. It checks refusal at full capacity,
retention by an existing key and reuse of physical storage after
cancellation. On commit the displaced key is released and the new
key is resolved again before inspecting the bytes. No address into
the compacting pool is saved. The Outside route that toggles membership
uses the shared declaration store. Removal clears the row's birth.
Reinsertion at the same physical index has a new birth.

The [linked comparison](pair.lsrk) receives the full scope and byte
slices for two adjacent instance declarations in the publication
conflict check. K interns and orders the claims and releases both.
The pool is local to the comparison. A zero result means a failed
reservation or invalid claim and cannot mean equality. This introduces
temporary storage on that path. The linked Looks ABI still requires
Rc-backed keys, so a long-lived key pool currently spans turns only in
the closed K graphs. The shared byte pool has a u32 total length.
No claim is made for combined keys larger than that address space.

### Typed comparisons and dense membership

The [word judge](staging.lsrk) downcasts the old box to the candidate
type. A type miss returns different without consuming the Touchy latch.
A committed invalid box is refused. Replacing the type creates a
declaration for the concrete candidate. The tests substitute the wrong
box at downcast, skip the presentation call, substitute zero for the
owner token and reverse a comparison's arguments. Each must produce a
named failing test. The linked binding additionally has the standard
early-return probe and an observed successful return in the original
present_fixes suite.

The setup and tick calls share one Field root and one argument with
the fixed-size presentation path. The dense trace checks all 45
previous Field observations alongside the declaration store. One
additional trace starts at zero and checks that a change exposes the
previous zero. The first arrival and an unchanged presentation have
no visible previous value. The callback has no support for changing
membership or invoking arbitrary supplied closures.

The native observer measures the fixed callback directly around
gc_calls_present, excluding tick and the caller's row checks. The
declaration-backed measurement retains its internal validation.
These intervals cover different work. Both run 120 frames at 64,000
entities and discard 20. Both also run the ninth presentation after
eight warm ticks at 1,000 and 64,000. Three separately compiled Wasm
control entry points force the second lookup, fresh declaration bank
and search for a retained slot. Each must agree with the corresponding
ordinary build with that fault selected.

### Additional differential checks

The [seeded generator](oracle/owners.rs) covers scoped owner order
on canonical names and ordinals, arbitrary bytes, embedded zeroes,
empty keys, prefixes, all first-byte values, invalid UTF-8 and indices
at the u32 limit. Rust Owner::cmp supplies the order. The shared pool
must admit the exact number of distinct bytes, including sharing
identical keys. One byte less must fail for every nonempty pair.
Each generated left operand also exercises the closed store's key
transaction. The first mismatch prints the iteration and inputs.

The focused mutation commands from Frames use the same provider path
as the rest of the closed games.

```sh
export FRAMES_CORE="$(cd .. && pwd -P)"
for subject in staging pair; do
    kmutate "$subject.lsrk" --root . --run "./check.sh $subject" \
        --seed 13 --out "$TMPDIR/$subject.tsv"
done
```

| Implementation | Sampled | Initially refused | Refused by added cases | Equivalent |
| --- | ---: | ---: | ---: | ---: |
| staging | 40 | 36 | 2 | 2 |
| pair | 23 | 19 | 0 | 4 |

An earlier pair sweep left seven changes alive. Exposing the byte
budget to the entry let tests refuse exhaustion on either input and
accept an exact-fit duplicate. The final sweep covers all 23 candidate
positions. Four edits to unreachable error paths survived. The staging
cases added a busy row and an exact-capacity call. Two checks remain
equivalent under the Word comparison contract. See the
[explanations](mutation-survivors.tsv). Unchanged implementations keep
their previous samples.

### Measurements on the clean archive

On Linux native64, the ninth presentation after eight warm ticks
changed all 1,000 or 64,000 rows. Both paths recorded zero allocations
and one retained read per entity. In the declaration path the second
lookup and the retained slot search each raised the count to 9,987
or 1,022,481. A fresh run made 5 or 11 allocation calls. The Wasm
results and forced ASan and UBSan run matched the plain native reports.
Each independent Wasm control matched the corresponding injected fault.

The clean run used de54aa1687 and compiler 3214567e. The 64,000-row
observations below exclude the first 20 of 120 frames. The middle
entry is the 51st sorted sample. Both arrays in the last field_runs
record of evidence.json are in collection order.

| Native interval | Samples | Minimum ns | Middle ns | Maximum ns |
| --- | ---: | ---: | ---: | ---: |
| Fixed Field callback | 100 | 465,880 | 519,640 | 12,549,197 |
| Declarations including validation | 100 | 18,821,762 | 67,480,400 | 118,273,734 |

These were separate intervals under shared machine load. The first
omits the caller's row checks. The second includes its own checks and
the transaction. The spread also includes time spent off CPU.

The seeded owner comparison matched all 1,000,000 pairs, including
250,490 equal owners. All 945,929 nonempty inputs failed with the
one-byte-short budget. Zero-byte pairs have no shorter budget.

### Linked wrong-answer check

The ordinary linked Core suite passed the 16 default present_fixes
cases and left one measurement ignored. In a separate scratch copy
of the generated observed.rs I changed only gc_frames_pair's final
Ok(out_ret) to Ok(1), retaining the actual K call. The binding probe
saw 1 where it expected 2. With FRAME_ABI pointing to that copy, the
original test an_instance_key_has_one_scope_even_with_different_look_types
failed at present_fixes.rs line 496. The presentation returned normally
when the game expected the duplicate instance to be refused. This check
uses the Rust suite's own assertion in addition to the routine early
returns and the K operand reversal.

### Detecting an answer discarded after the call

The new [control](oracle/adapter/answers.py) uses the runtime entry
list from the linked games. It builds each binding separately with
two independent switches after the successful native call. One zeroes
the decision under test. The other supplies the Rust result for the
specific arguments in probes.rs. Both ordinary runs must pass. Only
the binding forwarding the actual decision may expose the zero to
the probe. A substitute that conceals the change fails the check.
For records the probe observes the requested field. The controls
cover this ABI boundary and these inputs. They do not prove the
behavior of arbitrary game closures.

All 19 linked bindings exposed the zero. All 19 substituted versions
concealed it and were rejected. A separate scratch edit that always
called K and then returned Rust tuple comparison for gc_frames_pair
failed the same check. The original clean archive ran through the
supplementary tests. The new final step ran on that build's untouched
observed bindings and static library. No K, game, overlay, or probe
source changed between the two runs. The receipt also records a hash
of the adapter files, checked by the Rust-free inputs command.

## Shared store, deadlines and proof

At integration revision aa4e82d684 the provider check accepted the
Store imports. [NOTES.md](NOTES.md#for-the-lead) lists the separate
Game Data differences and the remaining interfaces by row. All ten
requested rows have partial runtime or replay evidence at rung 2.

### Publication and failure

In the [Fragile game](copies.lsrk) the inactive map is reserved and
prepared first. The same candidate serial goes through box staging
and gc_look_until. A countdown reaching zero returns the callback
failure. The decremented counter survives while the published
deadline, serial, directory and pending breaks stay unchanged.
A retained equal value keeps its existing deadline. An empty box
leaves the latch armed. A present deadline at tick zero is distinct
from absence. Interruption during disposal after publication leaves
the new map committed. The release cursor can resume on the next call.

The [tests](oracle/copies.lsrk) keep the canonical writer slice and
one cloned owner claim live through directory settlement. Another
case fails on the previous claim of slot two, after slot one already
retained both values. The proof must release all three holds. Retry
uses the original Looks clone functions for the rows, free list,
permutation and log. It copies pending breaks and four-word reads
before changing either input. Settings code 32 represents absence.
A previous value invisible at the new serial remains pinned until
gc_proof_retire. The K check also skips capture and retirement in
separate builds. Both must fail the snapshot test.

In [declarations](declarations.lsrk) the staging array remains in
encounter order. A prepared directory relates each key to that array
and the current epoch. The five original expansion and contraction
turns cover rebinding to a different position. Tests check a wrong
epoch, repeated begin, short reservation, a short edit arena and
an invalid held count. At 1,000 and 8,000 declarations every slot
is checked again after settlement. The original declaration lookup
bound applies to the coalescing step. It does not measure sorted
bank insertion or settlement. The closed replacement removes all
old keys before re-inserting the live keys. Moving sorted suffixes
can cost quadratic work. A production reader directory needs delta
edits, positioned ranges and the corresponding comparison counts.

### Read boundaries and charges

The [reader](readers.lsrk) receives a stable column version and
observer terms. A missing first row yields an empty read. An internal
gap refuses the span. Crossing a 64-bit mask boundary in the 512-row
case also covers a stale version, a disallowed writer and a collection
that fails after one successful row. The original output prefix and
stack depth survive. The successful retry sees the new version.

The program merges primary and fallback stamps with independently
supplied presence. A removed row can remain changed while absent.
An unchanged fallback can still make it present. The tests include
duplicate members and the largest u32 index. The two sides charge
their actual stamp probes. Work for page selection in a live World
still requires the directory and its positioning costs.

The stock Disjoint game changes ten of 500 members alongside every
unrelated mover. The [vectors](oracle/readers.txt) contain both
gathered rows and acceptance of the original 2,560 work and 4,064
allocation bounds. K starts the sparse pass at the member page.
Its 64-row output scratch is fixed. The all-mark control walks from
page zero. The unrelated control admits even nonmember rows.

| Unrelated movers | Ordinary | All marks | Include unrelated |
| ---: | --- | --- | --- |
| 8,000 | 10 within bound | 10 over bound | 8,010 over bound |
| 64,000 | 10 within bound | 10 over bound | 64,010 over bound |

Outside discovery returns one hit and probes one stamp. At 1,000
and 8,000 the page counts are 2 and 16. The excess scan doubles both.
The Shrinking tests run directly in the stock library. At 8,192
and 65,536, the meter counts 1,024 and 8,192 full slots after reset.
The retained-storage control preserves an excessive reverse peak
while still visiting just the live pages. These cases check page
counts, live members and the peak bound. They cannot establish
the reserved byte capacity of each nested Rust allocation.

The linked adapter converts the Rust Cell to fifteen words for
gc_frames_report, then reconstructs PresentWork from the K answer.
The reset and disabled modes return zeroes. This diagnostic bridge
allocates a temporary meter when counted. It leaves live increments
in the Rust backing. The linked scope credit now uses the existing
saturating K addition except on the stock checked-counter fault.

### Updated sweeps

The implementation samples use the existing seed and provider path.
Each command starts with an unchanged run. Only these three K
implementations changed.

```sh
export FRAMES_CORE="$(cd .. && pwd -P)"
for subject in copies declarations readers; do
    kmutate "$subject.lsrk" --root . --run "./check.sh $subject" \
        --max 40 --jobs 1 --seed 13 --out "$TMPDIR/$subject.tsv"
done
```

| Implementation | Seeded | Initially refused | New tests | Equivalent |
| --- | ---: | ---: | ---: | ---: |
| copies | 40 | 38 | 0 | 2 |
| declarations | 40 | 36 | 3 | 1 |
| readers | 40 | 39 | 0 | 1 |

All three commands returned 1 for survivors and had no timeouts.
[The ledger](mutation-survivors.tsv) explains each remaining edit.
The four cover an unused latch, cleanup of an empty or already
consumed claim, an unreachable full table and the reset of a valid
local meter. Samples of unchanged implementations keep their old
pins. The live refusals in the receipt include the added tests.

The [second reader sample](oracle/mutations/seams/readers-before-pressure.tsv)
reproduced 38 refusals. The first run's refusal at line 61 could
not be relied upon. Returning success from a failed gs_meter_add
passed all 23 ordinary reader tests. The
[short reservation check](oracle/mutations/seams/pressure.py) changes
only the scratch caller's limit from 54 cells to 53. This causes
the unmodified provider to deny the bank. The report must refuse
without overwriting the caller's first word. The unchanged branch
passed native, ASan/UBSan, Pilot and Wasm. Substituting success
failed test_gc_frames_short_meter on Wasm. This check is separate
from the counts in evidence.json.

The [final samples](oracle/mutations/seams/confirmed/) refused
38 copies, 39 declarations and 39 readers, with no timeouts.
The remaining four changes agree with the ledger. The input check
compares the positions, changes and outcomes, checks the compiler
pin and recomputes [digests](oracle/mutations/seams/store.json)
over the implementations, providers, generated test bodies,
vectors, scripts and mutation logs. After reviewing a new sample
and its controls, use `python3 -B oracle/mutations/seams/verify.py --record`
to record the digests. The ordinary check never refreshes them.

### Store measurements

The [eight ordering pairs](bench-update9.csv) use the optimized
`order bench` executable from the clean run. Each round handles 2,000
overlapping target orders. Rust took a median 235.25 ms and K took
76.13 ms. Linux wait4 reported a 12,288 KiB peak for the paired
process. These figures describe just the ordering workload.

For 64,000 live rows, the Field game discards 20 presentations and
records the next 100. Sorted sample 51 took 490,617 ns with the
fixed callback and 56,144,185 ns with the regular callback. The
regular run ranged from 17,934,593 to 96,324,145 ns. The allocation
counter reported zero for both. The machine was shared.

Lean approved 487 of 860 library sites on native64 and wasm32.
The updated entries on both targets had the following local counts.
The receipt lists the ten separate programs.

| Entry | Approved | Residual |
| --- | ---: | ---: |
| copies | 130 | 63 |
| declarations | 21 | 21 |
| readers | 74 | 41 |

### Verification boundaries

A first full run stopped while linking a sanitizer binary during
the Field line 66 mutation. The linker could not write the output.
The direct retry reported five test failures. The full command then
passed from a clean archive of 678944a2f5 on fresh scratch storage.
The input archive hashes matched before and after the run. The
additional short reservation check and sweep verifier were tested
separately on the same K code. They run automatically in subsequent
full checks. All 44 deliberately stale inputs were detected.

The [receipt](evidence.json) covers 419 K tests, 1,047 records and
132 live mutation refusals. The linked run passed 887 Core tests
and 16 Drift tests. Of 19 ignored Core cases the three assigned
to Frames also passed separately in release mode. Every one of
the 20 observed bindings rejected an early return and a substituted
answer. The 103 private and external Core test files and nine Drift
fixture sources in the overlay matched the originals byte for byte.
These results are for Linux x86-64. macOS remains untested.

The Rust-free Frames build passed for both targets. The enclosing
Core provider check stopped at the Game Data differences listed
in [NOTES.md](NOTES.md#joined-provider-check). Running Core's
build script independently as a diagnostic joined 274 sources on
both targets. Lean approved 8,799 of 16,008 sites, with 7,209 left
over. Wasm exported all 898 public functions. That diagnostic
leaves the provider check unresolved.

## Frame recorder and projection

The [six follow-ups](NOTES.md#frame-recorder-and-publication) cover
the published Reads, pending break, projection and Held interfaces.
Each row remains partial. The [coverage ledger](coverage.csv) lists
which K paths run for each Rust file.

### Recorder and counts

A frame starts with one Reads recorder. The active scope can change
without replacing the outside bank. The step cursor advances after
acceptance. The four-step subtree test lends room for zero, one,
two, three and four triples in turn. At each refusal the completed
count equals the occupied prefix. Repeating the current step reaches
the same final list of three column reads and one Lives observation.

An unwind passes through gc_read_leave even when the game catches
the panic. A stopped scope walks its inline and spilled owner bits
before the other dependencies. The four-word records carry the
scope key and the observer triple. A short frame is discarded. The
read_scene replay models an outside panic and a duplicate judgment
as callback results. It checks the pending prefix, a short break
transfer and the retry. Only a successful live pass consumes breaks.
For the seven Outside routes, 28 recorded frames check the outside
change decision. A missed read drops the dependency through Reads'
fault mask. Route six observes the resource inside the active scope.

The linked scope method lends one flattened slice of column triples.
The shared recorder cursor expands the own mask. K updates the first
counter for each of those columns, the two explicit column counters,
nine dependency kinds and the resource suffix. The Rust conversion
of an explicit dependency passes its tag and its slot if present.
The third kind covers both Look and Resource. Only Resource changes
the resource suffix. Before and Tick share the seventh kind. K also
selects the post-callback action and takes each epoch reading from
the loan. Typed callback execution, capture and sparse range lookup
still belong to the Rust host.

### Breaks, directories and publication

The [persistent owner](pending_owner.lsrk) uses the complete break
provider and its original slot check. It retains the page tables,
paired leaf slots and rows. A successful update returns one plus the
ordinal to change in the World mirror. The owner sees a drain or
rollback at the next push when the mirror is empty. World still owns
the vector consumed by existing Looks. A separate K frame exercises
the proof and consuming transfers through gc_breaks_copy. The
notification replay compares 344 updates and eight pairs of preview
and post-turn observations with the crate's PendingBreaks.

The [directory replay](publication.lsrk) compares each completed Style
directory with a pinned prior root. The first root is the sorted bake.
The eight loans compare live and prior sizes, change counts and an
ordered hash of every changed pair. Additional cases check the
old and new typed values through the two loans. These comparisons
do not establish a codec for another registered shape.

The nine projection turns use the lead's original Rust Rows and
Projection fixture. A detached candidate begins at the new serial,
records edits in order and reserves the publication prefix. Only
sets request committed slots. Withdrawals keep the old name through
removal. All 264 output words are compared, including name positions,
births and the surviving log. A bad second slot can leave the private
candidate partially advanced. The next attempt recopies the old
root. Refusal before commit cannot expose the partial log.

Both provider generators export GcEntity. Directly importing the two
failed at the duplicate declaration. The session runner checks that
the definitions agree and puts the original slot helper and recorder
in one provider. It changes only the import path of the scratch
breaks source. The root join uses the lead's own module order.
The native owner uses the lead's internal projection of breaks.lsrk.
The [fixture runner](oracle/session/stock.py) recompiles four stock
Rust programs using the pinned offline Cargo artifacts and compares
both their inputs and outputs byte for byte with the lead's vectors.

### Session sweeps

From Frames, use a temporary directory outside the checkout. The
unchanged run must pass. The program returns 1 for survivors.

```sh
export FRAMES_CORE="$(cd .. && pwd -P)"
for file in attempt publication pending_owner; do
    kmutate "$file.lsrk" --root . --run "python3 -B oracle/session/run.py $file" \
        --max 40 --jobs 1 --seed 13 --out "$TMPDIR/$file.tsv"
done
```

| File | Sample | Initial refusals | Final refusals | Equivalent |
| --- | ---: | ---: | ---: | ---: |
| attempt | 40 | 32 | 38 | 2 |
| publication | 40 | 36 | 39 | 1 |
| pending_owner | 30 | 24 | 28 | 2 |

The changed tests cover an undersized dependency bank, partial
column triples, absent counters, high resource indices and stale
projection cursors. Secondary builds exercise rejected projection
copies and refused row writes by injecting failure in scratch after
the unchanged provider has passed. A private probe checks the
initial and retained table and page counts. There were no timeouts.
The [five surviving changes](mutation-survivors.tsv) affect unreachable
returns or guards repeated by the next checked operation.

The [sweep verifier](oracle/session/check.py) hashes each generated
graph, script, provider, test body, vector and sample with the
compiler pin. It checks the same ordered fault positions in the
initial and final samples. The previous Store samples retain their
original results. Before refreshing their manifest I verified the
prior hashes against the integration archive and compared the
unchanged mutation path, vectors and helpers. The wrapper now runs
the session tests separately. The native checker requires the
complete version 2 report and successful test statuses.

### Session measurements

The [eight paired rounds](bench-session.csv) ran the archive's
optimized ordering binary with 2,000 overlapping orders per round.
Median times were 117.83 ms Rust and 51.81 ms K. Linux wait4 gave
12,288 KiB for the paired process. After 20 warmups the 51st sorted
sample of 100 at 64,000 rows was 480,020 ns for the fixed callback
and 18,091,325 ns for the regular callback. The regular samples ran
from 13,501,866 to 79,496,793 ns. Both cases counted zero allocations
in the presentation step. This was a shared host.

### Clean run

The Linux x86-64 archive at 1d2be2e499 passed all 435 K cases and
refused 137 live faults. The 16 new cases include two capacity
failures. The Rust fixture inputs and answers matched byte for byte.
Both library targets discharged 487 of 860 checks with Lean. The
remaining 373 checks are still required at runtime on each target.

The linked Core tests passed 887 cases with 19 ignored. The assigned
files contributed 98 passes and three ignored cases. Those three
passed separately in release. Drift passed all 16 cases. The overlay
preserved all 103 Core test files and nine Drift Rust files byte for
byte. All 23 function entries were observed, and skipping each call
or replacing each result failed a test. All three native owner
operations were observed. Omitting any of them or substituting a
different ordinal also failed.

The enclosing Core build stopped on the shared lerp provider.
Running its build script independently with the compiler pin stopped
on the resourcewire sweep for shared/data_codec.lsrk. The provider
requests are in [NOTES.md](NOTES.md). As a separate diagnostic the
310 joined sources built on both targets with 9,500 of 17,199 checks
discharged and 7,699 residual checks per target. The Wasm module
exported all 933 public functions. Both Core gates remain open.
The timings and results above cover Linux only.

## Frames with the published presentation types

### What crossed the native boundary

I worked through the nine requested files in descending newline
count. The [ledger](coverage.csv) keeps them at rung 2. These
operations now run in the unmodified tests through the adapter.

* Each Run owns a [K directory](live_run.lsrk). A declaration returns
  the physical slot, new prefix, equality bit, prior birth validity,
  searches, builds and initialized links. K drops its temporary
  owner claim after gc_run_declare acquires the retained claim. The
  adapter places an erased value at the chosen slot. It clears the
  resolved hint on a new key. A proof copy rebuilds its private
  directory from the retained rows on first use.
* On a changed publication, the comparison can be against an older
  list than the previous attempt. The fallback uses gc_frames_pair
  for contiguous instance keys. Competing writers lend pages of up
  to 4096 bytes to [gc_frames_piece](run_loans.lsrk) with the full
  scope and both lengths. The helper uses gc_pieces_compare and
  returns a u64 position when the prefixes are equal. The host keeps
  both byte owners pinned. A single Run still interns into a u32 pool.
* Each group owns a [sparse page directory](live_pages.lsrk). Active
  page order, slot placement, removal reservation and compaction come
  from gc_scope operations. Stable boxes hold the typed Rust payload.
  The private memory test passes its own layout size. K deducts the
  own mask storage already charged by the host. This measures the
  logical Rust layout. Physical arena slack is still unknown.
* The [reader owner](live_users.lsrk) loads four words per key from
  the committed map on change. It keeps both a prepared bank and a
  Wake index. All eleven tags retain their original ordering, with
  the scope last. Exact ranges charge no terminating mismatch.
  Before charges one final out-of-range entry. The live Outside path
  uses its folded minimum. A proof gets an independent reader owner.
  Both target paths call gc_read_contains. The driver also projects
  observed and staged epochs through the same K operation.

The first linked Look-row fault run gave 38 passes and one failure.
At look_rows.rs line 132 the assertion that the seeded law must
panic failed. The scan had charged each visited row but missed the
extra cost of appending the matches. GcFrameUsers now charges both
for the injected walk. The normal lower bound already charges matches.
A [direct check](oracle/banks/live_users.lsrk) fixes the expected
work, and the original linked assertion now rejects the injected walk.

### What the separate provider tests establish

[stock.py](oracle/banks/stock.py) reharvests nine independent Rust
fixtures from the pin. The check compares both streams byte for byte.
The tests compare every output word, including failed operations.

| Provider | Output words | Additional Frames observation |
| --- | ---: | --- |
| pieces | 288 | Whole key order and the resume position of a partial comparison |
| runindex | 54 | All nine declaration turns through the same persistent owner used by Rust |
| wake | 121 | Outside minimum and group selection at tick boundaries |
| summary | 90 | Shared sum over the actual Source inputs and a charged column hit |
| markcache | 42 | Two stamp windows, presence, removal and positioned member counts |
| scopetable | 549 | Slot reuse, active order, reservation and typed layout bytes |
| depusers | 264 | Missing keys, all tags and the final Before probe |
| scopeloans | 312 | Group turns and a resource search on each retained proof page |
| roots | 88 | Shorter sequence after opening a checkpoint and a lost-stale control |

The first standalone pieces graph dropped the lead's private tests,
which left unused imports and failed with LSR0202. The harness keeps
the tests and adds the word comparison. A second fixed array for
4,486 Run input words made the development wasm32 stack frame
72,816 bytes against a 65,536 byte limit. The [Run replay](oracle/banks/live_run.lsrk)
reads the original little-endian bytes as needed. It checks all six
observations per turn, including slot and birth order, and consumes
the entire input without changing the stack limit.

These fixtures do not supply a live World mark epoch, an arbitrary
fold closure, a shared typed proof root, or Sim::restore. The History
case opens a child. The proof test searches each page separately.
The concrete folds run only the registered bodies. The adapter still
enumerates the changed reverse map and the Rust publisher still owns
the value operation. See [the requests by file](NOTES.md#published-frame-operations-at-2eb275736a).

### Sweeps for the five changed implementations

Use a fresh scratch directory for TMPDIR. Set FRAMES_CORE before
kmutate copies Frames. A return code of 1 reports surviving faults.

```sh
export FRAMES_CORE="$(cd .. && pwd -P)"
for file in live_run run_loans live_pages live_users; do
    kmutate "$file.lsrk" --root . --run "python3 -B oracle/banks/run.py $file" \
        --max 40 --jobs 1 --seed 13 --out "$TMPDIR/$file.tsv"
done
kmutate readers.lsrk --root . --run './check.sh readers' \
    --max 40 --jobs 1 --seed 13 --out "$TMPDIR/readers.tsv"
```

| File | Seeded | Initially refused | Finally refused | Equivalent |
| --- | ---: | ---: | ---: | ---: |
| live_run | 40 | 30 | 33 | 7 |
| run_loans | 40 | 30 | 35 | 5 |
| live_pages | 40 | 38 | 40 | 0 |
| live_users | 40 | 37 | 40 | 0 |
| readers | 40 | 37 | 39 | 1 |

All five confirmations used the same positions as their respective
initial samples. No timeout occurred. The scan cost correction
changed the set of possible faults in live_users, so both samples
for that file start from the corrected version. The other four
production sources were unchanged between samples. The reader
sample now includes meter pressure from its first run. The two
unmodified Store games retain their earlier samples. Their manifest
also hashes the common shell and receipt code, refreshed here.

The [bank manifest](oracle/banks/sweeps.json) binds the generated
graphs, vectors, compiler pin and both sets of results. Five extra
builds force refused operations in Run or give a single arena a
one-byte limit. Four new controls change a successful slot, resume
position, page count or work count and require a named Wasm test
failure. The [survivor ledger](mutation-survivors.tsv) explains
every unchanged behavior. Two distinct literals on the same line
have the same recorded replacement in run_loans. The shared reason
covers both the serial and the claims field.
