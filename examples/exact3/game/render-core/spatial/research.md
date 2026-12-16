# Spatial ownership and performance

Draft group study for [LLP 0042](../../../../../llp/0042-parallel-exact3-port.research.md).
Author assessment only. Keep shipping Rust.

The original box sweep evaluates both rotations around the scaled
midpoint. Replacing that sweep by the union of two endpoint boxes loses
the intermediate corners. The K fit also preserves the disagreement
between a reflected sweep, which has no valid fit, and a non-spill cell
whose radius can cover a scale change. A plane with a flushable term
cannot reject an object. A different plane still can.

The differential measures every stored plane word, including both
operands before cancellation, and compares valid fitted coordinates by
bits. Seed 78125 adds 64 poses to the axis, spill, reflection, invalid
pose and clip-boundary cases. The first mutation run missed degenerate
boxes, zero scales and subnormal rejection. The initial sort mask edit
also survived when the replacement already set bit 31. The added
cross-product includes codes that clear it.

## Cost at compiler 2f0700f0

The earlier paired.csv at commit 31a620780c contains 21 rotating triples after three warmups. One sample
places 32,768 draws with a 256-row working set, including spill and
settle. The baseline is the original release Grid::place. A second
Rust arm uses the same 20-word input, 21-word result and a non-inlined
checked call. The flat Rust arm omits the debug radius count, which K
always returns. All three digests agree. The median K time increased
122.1% against original Rust (bootstrap 95% interval 120.1% to 160.5%)
and 96.5% against flat Rust (95.1% to 105.8%). These are isolated costs
on a shared machine. Retain Rust and measure the integrated path later.

Placement borrows 80 bytes of pose and writes 84 bytes with no heap
allocation. A retained cell is 44 bytes. Six plane rows take 432 bytes,
with 192 extra bytes only in debug unit tests to expose the original
private coefficients. The test compares every component independently
of the benchmark checksum. Measure batching and the cost of moving
records before changing the sweep. The role of the language here is
checked borrowing of fixed, disjoint row slices.

## RFC candidate for fixed extent loans

See [the fixed extent experiment](fixed-extent.rfc.md).
The adapter has to unpack the cell and fitted bounds by offsets. A
borrow of a statically sized subarray could express this layout without
the repeated subrange checks. Exercise it first with a 21-word result
and a six-word borrow at 15. Require the same rejection at length 20,
then compare emitted bounds checks, stack space and integrated frame
time. No compiler change in this lane. The brief precludes reviewers,
so Astra 6.3, Fable and Neon remain open.

## Pending lists

[observed] The queue oracle extracts queue, dequeue and settled from
the pin. Across both pose generations the 512 cases cross every
four-row subset of previously queued and due rows. Existing rows are
in ascending order and due rows in reverse order. Comparing pending
bits as well as the queue detects accidentally clearing the other
generation. Invalid loans must leave the prefix and bits untouched.
The caller reserves at most four bytes per due row for a drain and
lends the one-word pending state per row. A duplicate can succeed
at full capacity. A new append requires one spare word.

[inferred] Benchmark the original Grid::place and its packed Rust
equivalent against K over the same 32,768 placements. Use paired
median changes and bootstrap 95% intervals. A zero-crossing interval
does not qualify. This workload does not measure queue costs. Retain
the existing fixed-width ABI and test these separately in the frame.

## Band observer

[observed] The 488 additional vectors run the original private Boxes
code on mixed, single and missing-bound bands. They compare forward
spans and the exact number of band visits, including binary probes.
The cursor keeps seven words on the stack. A search never borrows
a band across a call that can mutate its vector. These are borrowed
calls with no additional allocation in the search. The original test
faults still substitute prefix and last-band offsets. The section
benchmark remains placement only until the integrated comparison.

[inferred] A request for an end, followed by an answer, costs two
boundary crossings on the hot path. Compare the unchanged Rust caller
and the adapter with one wide span and repeated narrow spans before
proposing any primitive. A compact contiguous slice of band ends could
make the entire search local. Maintaining that slice would add a second
write on refit. The test fixture also constructs band rows directly.

## Integrated timing rule

Measure the original private Boxes::filter and the corresponding
adapter on identical bands, pose-independent planes and span inputs.
Use 2,048 narrow requests across a 512-band chunk and 64 wide
requests with a fresh 512-entry refit each. Time the original
implementation twice as an A/A noise control. Use the same allocation
policy for retained rows, reserve by warming up each path and digest
every emitted span. Rotate the three arms, discard three warmups and
keep 21 samples per workload. Require a paired median improvement
whose 95% bootstrap interval stays below zero, with matching digests
and comparable retained storage. The adapter includes request
marshalling and the K plane calls. These isolate the spatial path
within the frame, excluding scheduling, device work and the GPU.

## Store requests

[observed] The 192 sync traces execute the original store loop with
controlled dependency replies. They vary live membership and rekey
selection across empty, single-row and four-row prefixes, starting
at maximum revision. A retired chunk precedes the live chunks.
The comparison includes every dequeue, rekey, touch, clean and refit,
the new sort, written bytes, write count and final revision. Each
sync uses a 56-byte cursor. The list and row references stay outside
K. The native integration supplies the real storage and pose providers.
There is no copied Exact3 dependency in spatial. The lead join already
contains the needed pose math, admission, list and mirror operations.

[observed] On this arm64 host the Rust min and max zero-tie probe
returned negative and positive zero respectively. The new box union
uses a target flag and tests both rules. The inner grid union always
pads by a nonzero amount before exposing its box.

[inferred] The request cursor avoids retaining a slice across rekey,
but the Rust adapter still owns registration hooks, subscription
objects, allocation and destruction of the retained vectors. Unmodified
tests also build or edit these fields. Both observer files stay partial.
Keep the shipping code until a shared owner can be tested. No panel
or remote review ran under the lane fence.

## Separate optimization trial

[observed] In the 512-band fixture, at offset zero the adapter calls
rc_spatial_plan three times for a single visible or invisible band.
For each nonzero offset it also asks for the first end, nine binary
probes and a final partition comparison. A refit crosses the ABI
twice per input to obtain its key and its action. This count describes the requests in the code.
Exclusive CPU time remains unmeasured.

[inferred] Repeat the above comparisons with a benchmark-only K
wrapper that consumes the binary probes locally. Maintain a duplicate
vector of ends during refit and charge both capacity and refresh time.
Keep the normal cursor for visibility and use the same end checks.
This separates boundary traffic from search semantics. Rerun the
original arms, keep all 21 pairs for both paths, and use the same
acceptance rule. A loss on either path or extra unaccounted storage
rules out adoption. Do not add a cache to the shared store for a
single-workload improvement.

## Results on 3214567e, arm64

[observed] Each entry gives the median paired elapsed-time change in
percent, then a 95% interval from 10,000 resamples of the pairs, seed
387. Positive values mean slower than the reference. All checksums
agreed. The repeat and the trial also checked all 512 narrow outputs
and the complete alternating wide output before timing. Sample order
rotates. The original path runs twice as a control. Keep the controls
because the shared host occasionally descheduled an arm for many
times the duration of a normal sample.

| Placement sample | K vs shipping Rust | K vs checked flat Rust |
|---|---|---|
| [Before](paired-before.csv) | +123.7 [123.2, 123.9] | +96.6 [94.3, 97.5] |
| [After](paired.csv) | +115.2 [0.5, 116.2] | +83.8 [82.0, 90.3] |
| [Repeat](paired-repeat.csv) | +116.1 [115.1, 119.1] | +92.2 [91.2, 93.8] |
| [Trial executable](paired-trial.csv) | +112.6 [110.3, 116.1] | +91.4 [27.7, 93.5] |

| Observer sample | K seek | Rust seek control | K refit and filter | Rust refit control |
|---|---|---|---|---|
| [After](paths.csv) | +337.4 [211.8, 2151.0] | +1.2 [−0.8, 5.1] | +63.1 [27.7, 70.8] | 0.0 [−27.6, 3.3] |
| [Repeat](paths-repeat.csv) | +180.1 [160.4, 363.1] | +0.8 [−5.5, 4.3] | +142.0 [63.2, 312.3] | −0.7 [−47.7, 58.5] |
| [End column trial](paths-trial.csv) | +226.8 [165.1, 470.5] | +0.3 [−9.7, 6.2] | +45.0 [−19.1, 85.5] | −20.2 [−79.4, 0.1] |

[observed] With the same retained layout, both implementations used
24,912 bytes of heap capacity for the chunk directory, bands, dirty
ids and input and output spans. This excludes allocator metadata, the
borrowed entry array and stack. The end column raised this to 27,056
bytes including four vector headers in reserved chunk slots. A pending
row takes four bytes versus three Rust flags. The adapter also reserves
one spare word on an append, or up to four bytes per due row on drain.
These are capacity costs. No whole-process peak measurement was made.

[inferred] The second column removed repeated boundary calls for
binary probes. It failed the seek criterion and the wide result was
inconclusive. Discard it for production. The runs were paired within
each executable. Differences across executables do not isolate a cache
effect. The observer comparison includes its caller and conversion
cost, with shipping Rust as the same-layout comparator. It excludes
the full renderer and separate costs for list and callback execution.
The checked placement arm still has less work for radius counters and
absent payloads. Do not attribute the entire gap to the compiler.
Consider one K-owned contiguous band array when the common store can
lend it. Remeasure full-frame impact before any adoption.

## Correctness and authoring

[observed] The final sample spans all eight production units.
The Rust replay caught 305 of 318 changes. Four small tests caught
six more, including an exact capacity error, a last-band probe, clipping,
termination, an empty list transition and the second wrapping counter.
Seven edits have [equivalence arguments](mutation-survivors.tsv).
Two parity operators share a source line. The initial sweep preserves
both in [the raw reports](oracle/sweeps/). The edge driver replays
every occurrence of ambiguous operators in the remaining lines.
The 38 directed faults are a separate set. This is sampled coverage.

[observed] A mutable slice followed by take produced an immutable
slice. A separate one-word array exercised the short write refusal.
The order of the labels in RcBoundId also matters. Match the schema
and retain the existing spellings. The store may retire a trailing
row while its observer still has capacity and an id for that slot.
A replacement must scan only the current row prefix. The public
producer test removes two tail rows, changes the live bound twice,
tries a foreign id both alone and in a batch, then retries.

[inferred] No compiler change is needed for the new operations.
The [fixed extent proposal](fixed-extent.rfc.md) remains a draft.
The lane disallows reviewers and remote commands. The three design
seats remain open. There is no independent confirmation or rung 4.

## Retained typed bands on Update 7

[observed] The pre-change rerun reproduced the evidence at 544993f72b
byte for byte. The pin remained 3214567e. The new K declarations are
RcSpatialHead and RcSpatialBand. The latter embeds the shared RcBox3.
A single exclusive loan compacts keyed samples into the front of the
input array. The retained prefix has no second copy of the ends. A
read-only loan handles all binary probes, clipping, visibility and
span coalescing for a span. The host supplies the live order entries
and fitted values and copies the returned prefix. Only two Rust
fixtures still construct Band and ChunkBox, behind the test cfg.

[observed] A 512-row local K array exceeds 4,096 bytes. The host lends
an initialized input array (20,480 bytes) and a separate 4,096-byte
output scratch area on the filter path. The native boundary tests use
512 and 513 rows. Small K arrays suffice to replay all 488 original
band vectors on three native arms and Wasm, including the exact
number of reads and copies. The added guards for full and short
outputs are checked with real ABI calls. The header stores the most
recent representative even for an already-dirty chunk.

[observed] In the first [paired placement run](paired-table.csv)
K cost 115.8% more than shipping Rust [113.9, 138.6] and 83.4% more
than flat Rust [82.6, 89.2]. The [observer samples](paths-table.csv)
gave +587.3% [561.0, 748.3] for seek and +66.6% [58.1, 69.2] for
refit with filtering. The A/A changes were +1.9% [0.4, 6.3] and
+0.02% [−0.08, 0.10]. The old equality assertion on retained capacity
failed. The new layout saved 192 bytes in the four reserved directory
slots (24,720 versus 24,912 bytes overall). The benchmark checks the
measured difference against the actual directory capacities times
their element sizes. This is the dense 512-band fixture. A chunk with
one band now needs separate row storage. Stack and allocator costs
preclude inferring a general memory saving.

[observed] The generated comparison found a false keep at seed step
5,700. When the low coordinate was NaN and a finite high coordinate
was selected, the old magnitude comparison kept NaN. Rust max selects
the finite operand. The fix checks the first operand for NaN before
using the second. The clipped corner comparison remains >=, since
choosing the other endpoint of a zero coefficient can now multiply
NaN by zero. Two small regressions exercise both cases. Unions are
still sensitive to the target's zero tie rule. Raw stored values
are checked by bits, arithmetic NaNs by class.

[inferred] Fewer ABI calls did not make seeking competitive. The
fixed scratch initialization, disjoint row layout and request cursor
remain costs to profile separately. The end-column trial is archived
at 544993f72b. No new language change is justified. A checked
fixed-extent loan remains the existing proposal.

## Joined registration, plans and incoming bounds

[observed] The registration header published at integration 2eb275736a
is sufficient to issue BoundId during registration. A registrar borrows
that exact row. The later Records loan already supplies the two identity
words. The frame hands each producer's plan to K as a batch range. The
selection is independent of the triangle count, so using rc_plan_draws
as the filter predicate would lose calls. The original spatial code
runs even on a batch whose geometry cannot yet issue a triangle.
The new reassign operation edits the observer's id and returns the
required subscription edge under the same loan. A repeated assignment
can store the identical u32 without changing the returned action.

[observed] RcSpatialMesh holds a 24-byte box and a four-byte stamp.
A single replacement invalidates its old stamp. Batch arrivals issue
a new nonzero stamp and can continue it across 64-update loans.
Repeated handles keep the last box. Wrap clears all retained stamps
before reusing 1. The renderer validates the entire batch before the
first edit, including a foreign handle after a valid one. The native
boundary regression keeps the spare row untouched on wrap and checks
the additional slot used for a directory containing all 2^32 ids.
A debug-only projection exposes the exact K box to the unchanged unit
test that directly examines table.bounds. No production path reads it.

[observed] The [post-fix placement](paired-typed.csv) and
[observer](paths-typed.csv) repeats gave +114.3% [113.6, 115.3]
against the shipping placement and +83.6% [83.1, 85.0] against flat
Rust. Seek cost +454.0% [336.3, 555.4] and refit cost +59.3%
[35.5, 76.9]. After connecting registration, the corresponding
[placement](paired-seams.csv) and [observer](paths-seams.csv) results
were +115.1% [113.9, 116.2], +83.1% [81.6, 84.3], +552.0%
[408.5, 710.5] and +73.1% [42.8, 74.4]. The seek and refit A/A
medians were +0.13% and +0.06%.

[observed] The arrival experiment calls the original Store methods
against the same downstream event recorder as the adapted methods.
The original allocates 4,096 temporary Boolean flags each call.
The stamp table retains 114,688 bytes for 4,096 bounds versus 98,304
bytes originally, plus an epoch and 1,792 bytes of local update rows.
The equivalent Rust implementation uses the same stamped layout.
Common id and event vectors and allocator overhead are excluded.
The timed loop changes 1, 65 or 512 bounds among 4,096 slots with
one in eight retired, cycling 32 input lists over 256 updates. Arms
rotate after each sample. Three warmups precede 21 paired samples.
The intervals use 10,000 resamples of paired percentage differences.
The original code and the two adapters must agree on callbacks,
the rolling digest and the final box words.

| Updates | K vs original, % | K vs equivalent Rust, % | Original A/A, % |
|---|---:|---:|---:|
| 1 | −32.2 [−35.0, −16.1] | +0.5 [−10.2, +1.4] | −0.14 [−0.93, +0.18] |
| 65 | −13.0 [−14.4, −11.3] | −5.0 [−6.4, −1.8] | −0.14 [−0.32, +0.27] |
| 512 | +23.1 [+20.8, +24.3] | +34.9 [+33.5, +48.6] | −0.37 [−0.90, +0.26] |

[inferred] The [stamped samples](arrivals-seams.csv) vary materially
from the [first](arrivals.csv) and [second](arrivals-repeat.csv)
runs. In particular the one-update advantage disappears in one run.
None of these observations establishes adoption parity. The fixture
covers the store path through callback dispatch. It excludes the
live list implementations, the frame and GPU. A future profiling
pass should separate row conversion, lookup, copying, list callbacks
and native boundary cost before selecting a storage layout.

## Store subscriber selection

[observed] The Store adapter supplies the live prefix in pages of
64 presence bytes. The K operation writes matching offsets into
256 bytes of local output. Each match advances beyond its id, so
the total search is linear even though a page can have many matches.
A dead slot keeps its place without emitting invalidation or queue
work. A 129-slot test crosses both page boundaries and leaves one
additional id beyond the Store extent. Both the original and adapted
method bodies run against the same recorded live, dead and spare
positions. The public test also passes a duplicate as update 65.

[observed] An additional diagnostic compared the bits of all arithmetic
NaNs as well. At step 334, seed 1955227355, a matrix word of 0x7fc12345
produced a private inward coefficient of 0x7ff82468a0000000 in Rust
and 0x7ff8000000000000 in K. Both are NaN. This test of stronger
payload preservation failed. The regular comparison follows R4 and
checks arithmetic NaNs by class. The stored input rows are checked
by bits even for a NaN, and the culling decisions must agree exactly.

[observed] In the [final Store run](arrivals-store.csv), each local
page incurs one presence conversion and K call even if no subscriber
matches. All digest and stored-word comparisons passed. The trial
[before the full check](arrivals-store-trial.csv) also showed positive
median overheads against both Rust comparators for every size.

| Updates | K vs original, % | K vs equivalent Rust, % | Original A/A, % |
|---|---:|---:|---:|
| 1 | +7.8 [4.1, 13.7] | +2.9 [−15.5, 8.6] | +0.05 [−1.49, 4.78] |
| 65 | +15.2 [8.9, 29.9] | +5.1 [2.0, 35.0] | −0.98 [−12.26, 5.78] |
| 512 | +35.6 [32.2, 63.1] | +43.3 [32.8, 55.1] | −5.51 [−16.94, −0.57] |

[observed] The final [placement](paired-store.csv) medians were
+112.3% [109.8, 143.1] versus the original and +83.7% [81.1, 118.1]
versus flat Rust. The [observer](paths-store.csv) medians were +886.9%
[560.3, 1,234.4] for seek and +73.1% [31.9, 277.7] for refit. A/A
was +2.2% [−4.4, 61.4] and −1.2% [−18.6, 0.2] respectively.

[inferred] Load and the A/A shift preclude precise comparisons of the
two runs. The new selection is an ownership change. There is no basis
to adopt it for speed. Profile the live integrated store in isolation,
including cost of scanning a sparse subscription list, before changing
the page size or replacing stamps. A producer-owned live bitset would
remove the byte conversion. It needs updates on both removal and slot
reuse from records. A second cached copy in the adapter would introduce
another source of truth.
