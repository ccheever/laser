# Placement port study

The section baseline is absolute grid edge resolution over a deterministic
mixture of spans, negative, equal, reversed and out-of-range lines. Alternate
optimized Rust and K, check both edge values, retain all paired wall-clock
samples and record peak process RSS. This includes the K call boundary.
No result here establishes parity for a complete solver.

## Edge slice

156 Rust cases include the three grid_solver absolute placements, the
cross-product of extreme and ordinary lines and 32 seeded implicit cases.
They compare the presence and value of both edges and in-flow start and
span. Both equality mutations failed. The first paired run took about
10 ms in Rust and 24 ms via K per 992,000 calls. The mixed process peaked
at 2,240 KiB. No per-call allocation is needed in either arm. See
[raw pairs](../oracle/baselines/before-record-calls/place/oracle/bench.csv). The adapter and compiler costs are combined.

## Repeat

The 54 records use the public Rust count and an independent instantiation
of the original private repeat module. The recorded states include partially
accumulated sizes, gap and breadth failures, min-only and max-only offers,
exact track limit, no offer and malformed groups. Each record also tests
nine index lookups against the identity of the selected Rust track.
The standalone Rust adapter supplies the existing BoxGeometry, resolve_length
and counting_breadth calls as external producer operations. K chooses the
basis, indices, operation order, transitions and decisions. No gap or track
resolver has been credited to this group. A suspended plan borrows no host
pointer. We use the shared grid declarations in one join because functions
take and return records and the editable plan crosses helper calls.

With repeat.rs replaced, all 65 grid tests and 192 dependent block tests
passed. Twenty-one dependent tests were ignored by their own suite. The initial
combined replay killed 13 mutations. The host still provides placement
apart from the edge slice at this checkpoint.

## Integrated extents and line placement

The joined and standalone overlays use the same in-flow, absolute and
extent routines. The 17 additional pinned Rust calls cover active limit
overrides, negative first lines, equal bounds, and signed addition and
subtraction overflow. The reply carries the active maximum on refusal.
The Rust machine still owns the order queues, child cursor, occupancy
and bounds. A K binding named fail produced `LSR0002 expected binding
name`. The name is now refusal. Across 227 cases the check caught 19
seeded mutations. The private Rust probe test remains in the test module.

## Occupancy and bounded scans

The 174 new vectors use the original private probe, advance, set and
clear_step. They vary both flow directions, negative origins, group and
locked status, spans, sparse keys, limits and resume points. The three
native arms agreed on all 401 vectors and rejected 25 seeded changes.
The freestanding replay covers the 227 line, extent and repeat cases.
The arena-backed owner still needs a Wasm arena implementation.

K uses one table of occupied 64-bit words. The column group and row
are relative to the gathered origin. A repeated bit or a second bit in
the same word does not create another cleanup obligation. Clear revokes
access, then drains a counter of wide words. The session drops both
arenas on retirement. The original Rust narrow-vector and ordered-map
representations are absent in the adapter. The enclosing phase machine
and budget remain Rust. Frame allocation failure cannot yet be propagated
through every private Rust signature, so the experimental adapter aborts
the unpublished call on that failure.

## Complete placement session

At c8feb31a0 the adapter replaces the whole production body and
preserves the original private test module. Two walks over the same API
tree supply the Rust reference and record the replies consumed by K.
The 69 traces cover 5,492 step calls. Each step compares the next phase,
first and end of each axis, counts and refusal. Completion also compares
node generations, ranges, order, coverage and positioned keys. The
native ABI test cancels and destroys each valid session halfway through
a trace, then recreates the owner and replays to completion. It also
checks refusal of premature reads, short outputs and stale handles.

The first mutation pass accepted changes at the exact track limit, at
the dense cursor increment and at the end of a clear charge. Added
scenarios with exactly seven tracks, three dense 64-cell spans and 64
distinct sparse locks. A short hash-slot budget and a one-byte record
budget now exercise the first failed coverage insertion. These tests
use the same K implementations as the joined owner. The Lean checker
rejected a heap loop using heap.len/2 directly. Binding the end and
child indices before the read resolved the cutpoint diagnostic.

The [paired placement run](../oracle/baselines/before-record-calls/place/oracle/placement.csv) alternates the same
48-child tree with row and column flow, dense and sparse packing,
mixed order, positioned children and coverage on both axes. Each arm
includes the child walk, step loop, range and coverage reads and retirement.
The checksum combines work counts and every result. Across 15 pairs
of 512 placements the median K change was +71.08%, with ranks 4 and 12
at +7.06% and +84.55%. The Rust repeat control changed by -0.78% at the
median. Median process peak RSS over three launches per arm was 3,096,576
bytes for Rust and 3,031,040 for K. The line-only microbenchmark changed
by +142.25% over ten pairs. The shared machine and the cost of crossing
the adapter at every step limit the interpretation. See the [raw memory
measurements](../oracle/baselines/before-record-calls/place/oracle/placement.json). Keep the shipping Rust solver.

## Independent placement stress run

`./place/check.sh stress` drives the original Rust placement and the same
native adapter used by the joined tests side by side, without decoding a
precomputed phase list. Seed 0xa13847b9 generates 4,096 trees. The driver
alternates raw and measured walks, both axes and both packing modes,
including hidden, display-contents and positioned children. It compares
the return value, refusal and both axis bounds at every call and checks
the final key order, ranges and coverage before retirement.

The [run](oracle/stress.json) matched through 478,914 charged steps with
3,637 completed placements and 459 matching refusals. Constructor
refusals contribute no steps. Every successfully constructed placement
is retired on both paths.

### Record-call compiler rerun

On 2f0700f0 [the full phase](oracle/placement.csv) took 71.75% longer
at the median of 15 pairs. Ranks 4 and 12 were +63.13% and +91.03%.
Median peak RSS was 3,063,808 bytes for Rust and 3,031,040 for K.
[Line placement](oracle/bench.csv) took 144.06% longer over ten pairs.
The [stress run](oracle/stress.json) matched all 478,914 calls.

## Placement coverage through sizing

The Linux rerun uses K 3214567e and Exact3 fa6a2bcc. The standalone
adapter used to enumerate the cursor table, rebuilding two ordered maps
at publication. It now takes the repeat flags and lends the placement
session to sizing. The owner calls gd_coverage_mask, writes endpoints
with gd_place_cover and calls gd_coverage_find for a signed line.
The [published functions](../shared/coverage.lsrk) distinguish a miss
from a stored zero. Only a completed placement accepts a lookup.
Retirement closes the loan, keeps both counts and lets the frame drain
groups 3 and 4. The carrier still projects ordered items and positioned
keys into the host collections.

The first build with a direct import reported
`owner dependencies must contain only public records and imports`.
The [owner build](oracle/check.py) checks the imported names and resolves
that line by joining the defining file and the private lookup in scratch.
The source contains no second declaration. The group tests exercise
invalid axes, a short loan, signed extrema, unpublished and retired
lookups, cancelling endpoints and exhaustion of both key lists.

The first sample let two of 40 owner edits through. A release for an
unknown group could take a live block key without the test noticing.
The new guard test tries group 5 before draining group 4. A repeat
of that specific fault failed at the group 5 assertion. A changed
connective in the lookup guard also survived. The owner now derives
readiness directly from completion and clears it on retirement.
This gives one lifetime condition for the read. The vector test also
checks both release counts against every completed trace. The final
owner sample rejected 40 of 40 edits. The six other K files retain
their earlier sample, with the original compiler pin recorded in
[the Linux study](oracle/stock/research.md).

The [Linux measurements](oracle/stock/research.md) include all line
queries from the first line through the end boundary, including missing
keys. Both implementations receive the same requests. This change to
the benchmark prevents a direct speedup claim against the old traversal.
The pre-audit 15 pairs took 91.71% longer at the median, with sorted ranks
4 and 12 at +69.33% and +117.05%. Median peak RSS across three launches
per arm was 1,572,864 bytes for both. The first run before simplifying
the guard measured +89.00%. Shared-host noise and changed requests
limit comparisons. The shipping solver remains Rust.

## Second independent review at 03cc742837

The [audit response](AUDIT-RESPONSE.md) records the cleanup and
automatic-span inputs. Rust checks occupancy once more after removing
the last entry. For 63 locked rows that makes 64 visits, so reducing
the per-charge budget by one delays publication by one step. The
existing 64-row vector took two charges with either budget. A raw walk
is important for reproducing the exact counts. The measured walk in
the first draft completed gather one step sooner. Extracting the trace
recorder also exposed a reference to the generator's loop variable
(`error[E0425]: cannot find value id in this scope`). The recorder now
reads the axis and packing directly from the flow it feeds to Rust.

The clean replay now checks 84 phase sequences with 9,798 steps, up
from 69 with 5,492. The additional private test injects an invalid
automatic span directly at group 2. The check rejects mutations on
both sides of the clear-loop bound, a disabled group refusal and an
axis swap. The compiler's version 2 report must identify each requested
entry and every test must finish. The placement and repeat libraries
have the same hashes and Lean counts as before.

The [Linux comparison](oracle/stock/linux/placement.json) used 15 pairs
of 512 placements. K took 95.68% longer at the median. Sorted ranks
4 and 12 were +78.70% and +101.77%, and the Rust control median
was +0.75%. Median process peak RSS over three launches was 2,359,296
bytes for Rust and 1,572,864 for K. These shared-host measurements
include child traversal, adapter transfers and cleanup. The timer
cannot isolate compiler effects and RSS cannot isolate arena capacity.
Keep shipping Rust.
