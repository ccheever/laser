# Paged resource experiment

Registration checks the whole list in declaration order. The Rust fixture
uses the original game and public Sim constructor. Its private skip hook
becomes a source mutation. The four results agree in Pilot, optimized native
and forced checks. Omitting validation fails all three invalid cases.
[Evidence](evidence.json) includes the base join in the Lean site counts.
Cargo reports the dependency paths in its JSON output. Guessing debug/deps
failed with E0463 on the split build directory.

## Directory

A root descriptor holds the serial, length and node number. Seventeen
levels of temporary child offsets suffice for the port. The free list
accepts page numbers only after the last incoming edge is consumed.
The bounds on a u32 word buffer keep internal edge counts below u32::MAX.
Typed Rust comparisons are external effects in the integration driver.
Numeric K comparisons use the same search machine. A first trace read
map replacements as index insertions and failed four cases at old slots
(566, 576, 565, 599). The harness now includes the unchanged private
index module for the index-only calls. Its six traces compare 672 edits,
counts and copy work, then scans of both live and pinned versions.

The first ascending 65,536-key run in [initial.csv](oracle/initial.csv) showed a
large loss for K including the per-call ABI. The first seven pair medians
were 11.0 ms Rust and 49.9 ms K. The peak reported by wait4 included
the Python launcher. Treat this as a process measurement. No inference
of parity. Rust remains the shipping engine.

## Row and stream trial

The numerical store in rows.lsrk uses 32-row leaves on the same K free
list as directory nodes. This local game/store specialization is needed
because the store group has no joined typed row implementation here.
Its physical page size differs from the stock store. The first version
compared every key for unequal row roots. Integration uses the actual store
dependency for the generic rows including 512-row work laws. Do not
generalize the local costs to that store.

The 70-row round trip first returned a storage refusal on simultaneous
map, snapshot and decoded map in a 32-page loan. The replay now supplies
more space and separately checks rollback in a small loan. The 20-row
guard mutation initially survived. Removing key seven moved the last
key to its slot. That edit invalidated the hint intended to exercise
the second guarded write. At 70 rows the two consecutive hints remain
valid. The negative control uses that input.

The first integration run had one failure outside paged tests.
`every_test_file_is_registered` reported “Bun 1.3.14 is older than
the pinned Bun 1.4.5”. The adapter selects the version
named in the reference package.json if installed. That Linux host had
it and the rerun passed the full suite.

## Differential and integration boundaries

[Inputs](oracle/inputs.txt) pins the ten Rust test sources and retained
save. The harness builds the public test modules directly and compares
their names with the original Cargo suite. Scalar traces include prior
slots, visit effects, order, copy counts, canonical bytes, hashes and
changes. Full seeded histories, the million-edit churn and the 262,144
key cases run in the native test suite. Pilot runs bounded traces.
The [Wasm replay](oracle/wasm.mjs) checks each directory edit, count,
depth and final page balance. It does not execute the full game.

The vector-prefix and value-text tests in paged.rs and paged_difference.rs
include cases that never touch a map. [store.lsrk](oracle/store.lsrk)
projects these inputs locally, comparing canonical four-byte scalars
and rendering the fixture's exactly representable small fractions.
It refuses larger formatting domains. It does not replace the store
crate or its general Debug formatter. The first integration used the
original PagedVec and PagedDifference throughout. The typed adapter
section below describes the subsequent store overlay.

K uses 17 frames of offsets. An explicit comparison continuation costs
a call per comparison for the generic adapter. Key payloads are lent by
typed number, with a Rust side buffer for borrowed references. The
first structural change to a fork can copy this buffer. The operation
trace measures K directory pages, excluding this copy. The native
import change on dc92ac9b cannot eliminate the ordered join for the
private state, record calls or explicit Wasm build. The directory
and layout graph examples informed reservation and release. Neither
example's native arena is used in the portable pool.

## Where the original tests missed a mismatch

The unwind sweep measures how many calls its current comparator sees
and injects panic at each position. Two implementations can pass with
different call sequences. A new [Rust trace](oracle/order.rs) recorded
both operands across 66 insertions and 35 removals on snapshots,
including the lookup to move the tail. The first K replay failed with
`FAIL test_gc_pages_order` and returned 31. Rust compares the query
to the last separator in the tail shortcut. During binary search it
compares stored keys to the query and continues through a fixed set
of probes even after a midpoint match. K now selects the direction and
every probe. The driver supplies the ordering for the requested
operands. All 685 pairs matched and separate mutations to direction
and search order failed the replay.

The [native numeric check](oracle/numeric.rs) compares stock Rust
with K's own row store over 34,815 insertions and removals. It checks
retained roots, cached and fresh hashes, canonical bytes, changed keys,
sorted probes, deletion through empty, release balance and signed
boundary keys. This extends the shorter three-arm traces. Only the
native executable ran this larger sequence.

The callback, generic record and unwind probes in the lane blocker
log rule out a direct translation of open Rust methods with this pin.
The comparison continuation handles keys lent by the driver. Arbitrary
game Data and mutation closures still need specialized implementations
and a typed store. The local four-byte formatter and ordering logic
are specific to this experiment. Shared hashing and text support come
from the core prelude's unchanged game/data files.

## Paired cost

[Linux samples](oracle/linux.csv) include two consecutive runs per arm for
each of seven alternating pairs on this shared Linux host. Each run
constructs an index of 65,536 ascending keys, looks each up, checks
the sum and drops the root. Both builds are optimized. Rust includes
the pinned index module directly. K uses the native generated ABI,
including a call per edit and lookup. K preallocates its zeroed pool
and verifies release balance. Timing covers that work. The initial
samples are preserved in [initial.csv](oracle/initial.csv).

[Before correcting comparison order](oracle/before_order.csv), the
first-run medians were 17.73 ms Rust and 79.78 ms K. Machine load
varied, so differences between batches cannot isolate a code change.

In this Linux batch first-run medians were 9.25 ms Rust and 41.47 ms K.
The paired K to Rust ratios ranged from 3.89 to 5.37 with median 4.49.
Second-run medians were 7.37 and 42.54 ms. Median process peak RSS
after both runs, from Linux VmHWM inside the executable, was 3,860 KiB
Rust and 4,732 KiB K. These include the runtime. Neither allocator-only
costs nor integrated frame timings were isolated. K lost in every pair.

## Comparing numeric maps after a row edit

The old numeric walk entered the entire directory when only the row
root changed. A 66-key probe in reverse storage order now inspects one
32-row leaf after a replacement. The paired traversal pads a shallower
tree with virtual first children. It collects both keys of each changed
slot, then looks them up in key order to suppress relocation and equal
write-backs. A 65th distinct candidate switches to the original merge
before writing any results. This bounds scratch at the cost of extra
work on dense changes. Visit counts cover the physical comparison and
fallback walk, excluding candidate lookups. They are separate from the
typed store counters. The shorter path makes no timing claim.

All three arms initially rejected test_gc_pages_cross_height. A 20-page
loan left seven pages for an eight-page reservation after detaching a
row path. The test had ignored the resulting refusal. It now checks the
remove status with a 24-page loan. The repeat passed 42 of 42 checks.
The short-loan checks remain separate.

## Typed edits and adapter

The scratch overlay replaces the entire Rust map, index and stream
modules. A typed edit starts at gc_pages_begin. Each request installs
K's poison bit before a callback. Only a successful reply can advance
the edit. A missed upsert clears poison for the initializer. A hinted
insert leaves it set for the enclosing batch. A removal that swaps a
tail requests redirection only after the typed store supplies the moved
key. The selection machine separates predicate calls from removals.
The wire machine checks ordering before requesting a value. K supplies
record field ids, tags and children. Rust binds those children to the
actual user types. Tests check the commands and refusals as well as the
public results. The driver still owns the concrete generic containers,
the user methods and their panic transport. This remains a partial map.

The two store-only projections now run inside the scratch integration
as well as in isolation. The disposable dependency calls K for row
comparison and selection of the first difference, absence and supported
fraction text. The dependency still visits the actual physical rows,
supplies canonical bytes and renders other shapes. The available store
directory and cursor helpers lack retained typed pages and this visit
operation. The local scalar specialization remains separate. There is
no change to the reference dependency.

## Rerun on macOS

The system Bash lacks mapfile. The scripts now collect manifest rows
with read. lld 21 could not parse the arm64e.x1 targets in the SDK 27
TAPI stubs. The check discovers an installed SDK 26 through pkgutil
when the host has no SDKROOT. The first offline build lacked naga
31.0.1. One locked Cargo fetch supplied the missing packages and the
rest of the runs used offline locked builds.

The earlier Linux samples are in [linux.csv](oracle/linux.csv). The
[Mac samples](bench.csv) use the same 65,536-key workload and report
peak resident bytes from the system time command converted to KiB.
First-run medians were 5.96 ms for Rust and 43.83 ms for K. The paired
ratios ranged from 0.71 to 14.13, with a median of 6.17. The second
runs had medians of 4.44 ms and 34.12 ms. Median peak process memory
was 3,888 KiB and 4,688 KiB. The shared machine gave particularly noisy
results. K lost six first runs. No comparison establishes parity.

The unmodified development suite failed its registration check because
Bun 1.4.2 is older than its minimum of 1.4.5. The unmodified release
suite failed the Hot column copy audit. Running the same unmodified
cow_paging_020.rs directly with the original optimized Rust library
reproduced the zero against sixteen assertion at line 101. Reproduce
with `bash oracle/reference.sh`. Keep both failures in the receipt.

## Mutation findings on the current pin

The separate native kmutate sweep sampled 534 mutations across all 14
files in the join. The initial reports labelled 494 refused and 40
survived. The native runner treats any nonzero exit as refusal. This
includes runtime traps and loops. Three cursor runs reached the inner
30-second timeout. After that run the harness also limited CPU in child
processes. These numbers cannot be read as assertion counts.

Replaying the 40 survivors after extending the private tests refused
26 more. The [remaining 14](mutation-survivors.tsv) involve unused
return values, unreachable cases, or equivalent state changes for the
callers in this join. Recheck those reasons if the calling conventions
change. The new observations include a stale child beyond the live
count, a key change at an unchanged value, candidate 65, a failed
draft reservation, detached paths, a set's initial ticket and the
terminal state after a rejected wire key. The focused height mutation
initially printed `1/1 passed` because another child supplied the same
keys. The test now checks the virtual child itself and the probe count.

The three-arm test suite grew from 43 to 46 in this run. Only its test
sources changed during the Cargo run. The final replay used the same
joined library and newly harvested vectors. Its hash and counts are in
the receipt. The focused mutation driver requires a named test failure
for each seed. These checks are separate from the sampled sweep.

A separate sample of 40 changes to oracle/store.lsrk left 13 survivors
with the nine Rust fixture vectors. The tenth test exercises both
accepted exponent limits, the minimum output loan, unsupported input,
failure after a partial write and two deliberately wrong renderings.
The expanded projection refused all 40 in a fresh sweep and passed all
ten tests on all three arms. The projection library itself is unchanged.
