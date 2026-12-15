# Tree observations

The first projection uses the 30-node Forest from tests/hier/main.rs, two
moves from breaks.rs and Roll from the list checks to mix directions.
The Rust program links the original crate. Each vector carries the input
ends, adjacent link, yielded handle and both remaining ends. All 261
agreed in the three arms. Reversing the exhausted test, keeping the
front and failing to reverse the returned pair were each detected.
The list test as a whole also observes despawns, history and refusal.
This projection alone does not cover those behaviors.

The ABI passes plain records back by value. Joined functions depend on
record calls and nested pose values, so imports at dc92ac9b do not
remove the join. No code was copied from Directory or LayoutGraph.
Their explicit no-link value and reserve-before-publication convention
also work with finite caller loans on Wasm.

## Saved relations

The harness imports the seven forged constructors from history.rs and
adds seven forests including the empty forest and an unlisted child.
All 14 loads agreed on rule, entity and dead handle in three arms.
A private probe checked run expansion and short capacity before writing.
Twelve edits across cursor and load checks were refused. The checks
compare the resolved links using sorted dense rows. Lookup takes at
most 32 binary decisions for a u32 index. The checked counter counts
logical row observations as in Rust, without counting binary decisions.
The adapter supplies store observations and Data decoding under the
save's wire schema. A failed load never publishes a world.

## Placement, root finding and pose values

The tree join uses game/data/index.lsrk unchanged for stable sort and the
sparse AVL ancestor memo. The vendored types snapshot includes GDSip,
already declared by the base join, so only its exact GDTree declaration
appears in index_types.lsrk. The base provides GD_NONE. Root search
returns a request for the next observed ancestor or a larger path loan
before charging that step. No logical root or borrow survives cancellation.
Memory grows with the ancestors visited. Tree's high-index fault charges
dense touches without actually retaining a dense array.

The World specialization uses the landed generation, break and Transform
operations. The pose join currently supplies quaternion and vector helpers
and root admission. affine.lsrk supplies the remaining value operations
locally pending the pose join. The adapter replaces Frame arithmetic too.
The full hierarchy filter passed 88 tests including five hourly cases
with those calls routed through K. Other groups still own store access,
query hazards, observation recording, poison handling and presentation.

The [raw samples](oracle/bench.csv) include a Rust ABI call per K cursor
operation and the real Rust Store on both arms. With optimized builds
and 200,000 mixed-direction cursors, the separate medians were 30.71 ms
for Rust and 46.72 ms for K. Each median process peak was 2,304 KiB.
The matching checksums cover iterator order. RSS includes the process
and the forest. The extra row read at cursor convergence, record conversion,
link and machine contention confound a comparison of the cursor alone.
No parity claim follows from seven pairs.

## Live float boundary

The first whole-core experiment with the frame replacement passed the
hierarchy filter but failed three cases in the full suite. Diagnostics
from the failing run follow.

```
error: Bun 1.3.14 is older than the pinned Bun 1.4.5
assertion `left == right` failed: infinity in t.x
  left: [2143289344, 2143289344, 2143289344, 1042844295, 1045605674, 1046526132, 1064336059, 1065353216, 1065353216, 1065353216]
 right: [4290772992, 4290772992, 4290772992, 1042844295, 1045605674, 1046526132, 1064336059, 1065353216, 1065353216, 1065353216]
pose_now differs: ["infinity in t.x", "infinity in t.y", "infinity in t.z"]
test result: FAILED. 556 passed; 3 failed; 17 ignored; 0 measured; 0 filtered out; finished in 43.50s
```

The runner uses the workspace packageManager version of Bun if available
in its standard home directory. The identity-parent and pose_now tests
compare raw IEEE results. Returning f32 directly in an output slice keeps
the sign of the arithmetic NaN. Packed storage still uses the canonical
conversion. A direct negative-NaN round trip through f32_to_bits lost the
sign in all three arms. See the reproducer in the lane blockers.

## Joining landed providers

After the merge at e1c90be60 the pose group supplies affine and frame
operations. Tree dropped its interim affine.lsrk. The bridge now converts
the compact 23-word row to GcPoseFrame. Keep-world asks the pose owner
for both matrices, checks inversion and finite values and publishes only
after success. Pose owns the specialized game/math code. The step uses
mask bits in the original HierFault order.

Links is five required Option<Entity> fields in tag order 0 through 4.
The game data reader in delivery supplies Boolean and little-endian reads.
Tree checks the supplied wire tags, distinguishes absence from a forged
dead id, and emits the same logical row and allocation charges. The
private wire probe covers reordered fields, truncated handles, invalid
booleans, unknown and missing fields. The store has already admitted the
column and its schema before the second pass. Formatting uses gd_decimal
and gd_copy from the base join. All ten diagnostic strings are taken
from Rust Display and compared as bytes.

One mutation experiment failed to compile because the seeded edit used
a u32 as a u64. The diagnostic was `[LSR0105] type mismatch: expected
u64, found u32`. Giving the faulty value the right width let the test
reject it at run time. The mutation driver requires a named failing
test for each variant and refuses build failures.
