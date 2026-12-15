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

## Current results

With 2f0700f0 the release library on both targets had 427 approved
sites and 335 residual sites. The combined core build with these
sources had 5,038 approved and 4,215 residual per target. The two
replay programs passed 56 and 21 checks on the optimized native,
forced sanitizer and Pilot arms and under Node on wasm32. The 297
vector records cover 30 orders, seven shared-location frames, eight
folds, 28 outside-read frames, twelve canonical keys, twelve break
snapshots and 200 repeated-turn frames. See [evidence.json](evidence.json)
for both source hashes and individual mutation witnesses.

The rerun of [the timing workload](bench.csv) on the current pin
had medians of 470.09 ms for Rust and 214.33 ms for K per 2,000
iterations. Maximum RSS of the paired process was 2,304 KiB again.
The workloads share scratch where applicable. These are measurements
of target ordering on a loaded host, with no simulation or sparse
mark gathering in the timing loop.
