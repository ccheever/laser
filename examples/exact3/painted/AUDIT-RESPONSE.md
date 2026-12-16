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
including the minimum and final clamp. The previous x86 assumption was wrong. See P-4.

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

## P-4. Linux signed zero

I inferred the x86-64 rule from lowering and failed to check it against
Rust on that target. Commit e04beb3e5d preserved the seven-node scene
and pool from generated case 479 before the repair. With the target
flag clear, test_painted_479 and test_painted_bottom_tie both failed on
all three arms (193 of 195 passed). Byte 594 was 128 in K and zero in
Rust. The test now checks the length and all four words of node 3's
clip, including positive zero at offset 591.

K now takes the second operand on an x86-64 tie. On arm64 it takes
the bitwise AND for max and OR for min. The adapter sends one target
bit. The full check compiles oracle/zeros.rs with rustc -O locally,
then compares K with all eight observed words from both operations
and all four input pairs. The Producer generator also compares signed
zero bit for bit throughout the projected results.

## P-5. Final clamp

test_painted_bottom_tie sets top to +0 and bottom to -0. Reversing the
last max arguments makes the height negative zero. The PM4 substitution
is in oracle/mutations.tsv. The fresh sweep exposed three other gaps.
test_painted_parent_precedes_rank makes parent order conflict with rank.
test_painted_ordered_zero_both_ways checks min and max with the opposite
orders of zero, detecting both early equality changes.

## E-1. Integration

The check runs integration before the mutation phase. Stock and overlay
run the unchanged tests separately with one thread. The gate compares
test failure names, totals and the hidden assertion, and fails on build
errors. Evidence retains the assertion output. A second test-only build
perturbs the K result for each of five entries independently. The caller
must notice each perturbation. Switching the selected entry to its stock
body must then defeat this sensitivity check. Independent skip probes
also remain. There is no dependent at the pin and the browser comparison
is ignored by the stock suite.

## Replaying the evidence

The full command checks the compiler identity and the path, completion
status, test names and counts in the version 2 report. A timeout or
entry error cannot count as a rejected mutant. Each adapter caps
estimates and geometric growth at u32::MAX before borrowing storage.
The public bridge still needs each packed loan to fit a u32 length.

oracle/sweep-inputs.json records two historical inputs. Each key is the
compiler revision. The replay digest is SHA-256 over the compact JSON
array of the revision and the path-to-SHA-256 map, with sorted keys.
The map covers the implementations, vendors, vectors, tests and replay
code. The other map gives the SHA-256 of each raw sample. The earlier
inputs are in commit cdea6a9d7c. The new samples used the K and replay
inputs in 22c45d9e45. Later tests of remaining changes are identified
in oracle/rechecks.tsv. The check never uses cached samples to skip
its own mutation list.

## Results

The full macOS check passed 176 Rust vectors and 21 private cases on
each arm and Wasm. All 48 listed mutations were refused, including PM4.
Each of the five generators made 1,000,000 comparisons on macOS arm64
and again in translated x86-64 Linux user space. The Linux probe also
checked all eight tie words against the generated K C. Its raw output,
build details and hashes are in oracle/linux-x86_64.json. The Linux
check used the stock workspace with the generator as an additional
binary and the same K release C as the macOS check.

Both unmodified test runs had 53 passes, one ignored browser test and
one failure in display_lists_draw_exact2s_pixels. Both the 1x and 2x
hidden fixtures matched unexpectedly. The full command exits zero
on this agreement. No dependent exists for rung 3.
