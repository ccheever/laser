# Painted audit response

## P-1. NaN clip arithmetic

Commit 7f4fb4e34a adds the three-node stock scene and the finite control.
Before the fix test_painted_nan_clip failed in all three K arms (186 of
187 passed). The root clip must reduce the inner NaN to a finite left edge.
The expected rectangle on node 3 is (0, 0, 20, 10). painted_intersect now
selects the other operand when the first is NaN for each max, min and
final clamp. The private checks exercise both orders, two invalid extents,
and the sign of zero.

An initial expanded release comparison found a signed-zero difference
at case 479. The inner y was negative zero and the outer y was positive
zero. The arm64 reference returned positive zero from max. The bridge
now supplies a target flag. K implements both signed-zero policies,
including the minimum and final clamp. The original first-operand test
is retained alongside test_painted_ordered_zero_clips. The x86-64 mode
follows the prior audit and LLVM lowering, with no local Linux run.

The generated check runs both projections on stock Producer snapshots.
It includes multi-level clips, control owners, covered entries, ties,
negative ranks, subnormals, infinities, NaNs, and the full range of
f32 bit patterns sampled deterministically. It normalizes NaNs at known
frame and clip coordinates. Other bytes, including error text, compare
exactly. The all-ones font payload is transported as a present quiet NaN
on both sides to distinguish it from the absence sentinel.

## P-2. Paint order

scene.lsrk now performs an iterative stable merge in K-owned storage,
then builds child and sibling links and walks each edge once. The three
passes share one preorder. Sorting takes O(n log n) time and 3n + 1
u32 slots, with no recursive calls. projection.lsrk checks contiguous
preorder before walking. The original malformed-preorder test caught
a draft that would have silently regrouped disconnected subtrees.
This bound covers ordering. Computing ancestor frames and text still
depends on tree shape.

oracle/generated.rs compares all output bytes for 1,000, 4,000 and
16,000 reverse-ranked children with ties. The wide table in evidence.json
records separate nanosecond samples for stock read and K painted_read.
The comparison excludes wire packing and Rust re-encoding.

## P-3. Untested branches

The stock case test_painted_font_heading places a size 14 Font and a
size 20 Heading together. test_painted_bad_pool_and_parent checks an
invalid lead byte, an incomplete UTF-8 sequence and a self-parenting root.
The mutation list includes the audit's P5, P8 and P12 changes. The old
sibling-scan mutations are replaced by faults in tie and root ordering.
The first P12 mutant walked a cycle and was stopped. The same malformed
root now also has an invalid kind. Dropping the parent guard reaches the
missing-kind diagnostic before following the cycle, which differs from
the required -2.

An earlier random sweep also accepted concatenating a child's label to
a parent's explicit label, and ignoring inherited authored inertness
during accessibility projection. The new tests check that the explicit
label stands alone and that both reachability and input eligibility are
cleared and restored. Both changes fail in the repeat sweep.

## Integration limits

The scope is the pinned desktop configuration. Rust lends scene facts
and reconstructs public types. No dependent exists at this pin. The stock
pixel assertion and ignored browser test are unchanged. The check must
continue to return a failure when the hidden pixel fixture unexpectedly
matches. See README.md for the u32 loan limit.

## Final result

The clean check matched 1,000,000 comparisons for each of the two
projections, both text views and require_clips. The widest stock scene
took 18,055,333 ns in Rust and 2,270,292 ns in K with prepacked input.
The 193 cases passed on all three arms and Wasm, and all 44 hand faults
were rejected. The separate sweep has five equivalent changes documented
in mutation-survivors.tsv.

The overlay result was 53 passed, one ignored and one failure. Both the
stock and overlay pixel tests report the same two unexpected matches.

    hidden@1x holds; remove its AWAITED entry
    hidden@2x holds; remove its AWAITED entry

The full command exits 1. The source claim ends at rung 2.
