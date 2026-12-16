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

## Third audit

### A-1. Missing Wasm linker

The driver builds the final Wasm suite after generation, integration
and mutation verification. The final link remains mandatory. The
evidence writer runs on failure too. A deliberately failed link in the
Slice driver exited 1 with 1,000,013 comparisons, four stock bypass
refusals and all 42 named fault witnesses still in the report. All
three ordinary checks completed the link and executed every Wasm case.

### A-2. Equivalent right-edge swap

Both versions passed the same 201 cases on replay. Swapping the operands
can change the sign of a tied zero in unordered mode. When x is either
zero the final max takes its second operand x. For positive x it also
takes x. For negative x either zero gives the same width after subtraction.
NaNs compare by class. This is PA4 in mutation-survivors.tsv, separate
from the sampled faults. The non-equivalent final clamp swap still fails
test_painted_bottom_tie.

### Allocation failure

Commit c827e81f4b exposed the old empty error on all three arms. A
three-byte order arena cannot hold even a root head. Four bytes succeed.
Commit 2c18af2f86 assigns exhaustion -4294967298, below every possible
-2 minus u32 error length. The Rust adapter invokes handle_alloc_error.
test_painted_order_allocation rejects the old value. This tests the
arena boundary without exhausting system memory.

### A-3. Differential and integration evidence

The macOS arm64 check and the Linux x86-64 target check each passed
five million comparisons, including generated case 479, and all eight
target-specific signed-zero words. The same named 49 mutations were
verified by hash on the second run. Both targets reported 53 passes,
one ignored test and the same display_lists_draw_exact2s_pixels failure
in stock and overlay. The hidden fixtures match despite their AWAITED
entries. The normal command returns success for that exact agreement.
No dependent exists at this pin.

oracle/linux-x86_64.json records the full cross run. The x86-64 programs
ran through Rosetta in a Linux 6.8 arm64 guest. The Mac ran the compiler,
Cargo, Lean, the three arms, mutation verification and Node. The guest
ran all K cases again, the stock harvest, generators, integration and
controls. Static linking used Zig musl and unwind, GNU Rust std and
64-bit libc aliases. This leaves native x86 hardware and a Linux build
host unverified.

The additional hourly browser test passed in both builds. A separate
caller projected its only fixture with stock and K. All 1,884 bytes
of the two views and Read agreed. See oracle/browser.json.

### Large fields

The overlay packs handles in place of nonempty labels, names and text.
K selects fields, inserts separators and emits the structure. The
adapter expands each chosen handle using painted_part in raw or Debug
mode. None and Some("") remain distinct. Snapshot rows, the number of
fields, the order arena and the compact structural result still have
u32 limits. The stock oracle uses the original direct encoding for its
small fixtures so their expected bytes stay independent of handles.

oracle/loans.rs checks split scalars, escapes and literal handle-shaped
data. oracle/large.rs exercised 4,294,967,309 input bytes. The complete
payload matched, with the output size and peak RSS in oracle/large.json.
A whole structural frame still has to fit the K ABI.

### Replay and mutation evidence

The full check passed 176 Rust vectors and 25 additional cases on
each of the three arms and all 201 in Wasm. The runtime probe entered
all 42 local implementation functions. The named list refused
49 changes at the current pin. The compiler, joined suite, tests,
scripts and individual refusal witnesses are in oracle/faults.json.
The separate sampled runs retain their original pins and hashes in
oracle/sweep-inputs.json. Only the edited implementations were sampled
again, with a fixed-vector fast stage, two jobs and at most 40 faults.
oracle/rechecks.tsv lists follow-up tests and equivalent changes.
