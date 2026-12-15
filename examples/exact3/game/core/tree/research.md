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
operations. The first pose join supplied quaternion and vector helpers
and root admission. A temporary affine.lsrk supplied the remaining value operations
locally pending the pose join. The adapter also replaces Frame arithmetic.
The full hierarchy filter passed 88 tests including five hourly cases
with those calls routed through K. Other groups still own store access,
query hazards, observation recording, poison handling and presentation.

The [raw samples](oracle/bench.csv) include a Rust ABI call per K cursor
operation and the real Rust Store on both arms. With optimized builds
and 200,000 mixed-direction cursors, the separate medians were 68.47 ms
for Rust and 101.95 ms for K at 378c10b8. The earlier baseline at
dc92ac9b measured 30.71 ms and 46.72 ms respectively. Each median process peak was 2,304 KiB.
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

## Interface change in Pose

The lead reproduced a failure in the joined tree at d45a2a5d3.

```
LSR0105 type mismatch: expected `u64`, found `GcPoseCount`
```

The previous call returned a scalar. The updated call reports overflow
and count. In the batch, an overflow stops before publishing that row.
The bridge starts its charge at zero each time. The shared data files
now enter through base/data.join, once in each production library.

## Additional test inputs

The two internal tests and the whole hierarchy suite are run on the
reference and in the overlay. The scripts compare passing case names
against [cases.txt](oracle/cases.txt). This includes 15 compose cases
owned by Pose. Their results are excluded from Tree coverage totals.
Tests that use a generic store also exercise Rust behavior. In
particular, borrow refusal tests first build and step two trees via K,
then the Rust query owner enforces exclusions.

Four breaks cases pass interpolation callbacks rather than changing a
tree. The oracle invokes the original checks with observers passing
the same two poses, phase and break flag into the selected Rust math
function. K replays 31 calls through gm_between and its two seeded
variants. The test join selects their dependencies from unchanged
game/math snapshots in vendor/game/math. All ten output words must
match. There is no platform transcendental call in the Tree algorithms.
Two registration failures in follow.rs occur before World creation.
The registration probe captures the original list ids, duplicate
position and outcome. The K check calls the shared schema registry.

Two reads cases inspect Rust source directly. The recorder keeps the
Rust source parser and captures its ordered allowlist and signatures
just before comparing them. The original, extra-function and missing-key
inputs produced 18, 19 and 18 functions respectively. K compares names,
World arguments and EngineKey requirements. The three K results matched
the original success and the two different Rust refusal categories.
The Rust test runner still checks exact diagnostic phrases.

## Scope of the differential

The vectors cover the cursor, forged saves, diagnostics, two 30-edit
streams, registration, signatures and interpolation. The seeded streams
start with eight live Transform slots. Each transition checks parent,
children, depth-first order, break count and serials for all eight
entities and local, world and optional matrix words for one observed
entity. Private tests check short loans and retry, work accounting,
queue and epoch limits, memo reuse, release, masked faults and publication.
Large randomized worlds, drops, query conflicts and presentation effects
are exercised in the integrated Rust tests. They are not fully transcribed
into standalone Pilot vectors. The case manifest verifies that both
runners execute the same cases. It cannot certify every path that a
particular Rust test takes through the overlay.
