# Spatial ownership and performance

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

paired.csv contains 21 rotating triples after three warmups. One sample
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
