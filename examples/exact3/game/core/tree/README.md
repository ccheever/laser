# Hierarchy

The [group ledger](coverage.csv) distinguishes implemented behavior from the target interface below. The simulation owns the World and the arena loans for one hierarchy. Only tree changes relation rows. Only the store publishes a component write or retires a live generation. A tree operation returns its decision and ordered effects before the caller releases the loans. Unpublished work is disposable on trap.

| Rust in game/core | K interface | State and publication |
|---|---|---|
| Links, InHierarchy | GcTreeLinks, gc_tree_place, gc_tree_codec_*, gc_tree_links_planned | Tree keeps parent, previous, next, first and last in attachment order. An empty row is absent. Derived membership marks follow placement. K owns Links' Data in the published game/data graph: declaration, saved bytes, decode in place or by a save's plan, skip, shape and about. The adapter converts K's answers into DecodeError, Shape and About. |
| WorldMatrix, Rebuild for WorldPose, WorldMatrix, InHierarchy | GcPoseAffine, gc_pose_affine_columns, gc_tree_rebuild, gc_tree_codec_* (debug Data of WorldMatrix) | Tree walks from roots. Pose provides value arithmetic. The store holds only parented derived poses and matrices for shear. |
| ParentRefused (Dead, ItsOwnParent, Cycle, Singular, NotFinite) | GcParentRefused, gc_tree_message | Caller gets reason and offending handles. Rejection publishes no transform, links or break. |
| LinkRule (Dead, NotReciprocal, NotAnEnd, NotInItsParentsList, Cycle) | GcLinkRule, gc_tree_message | Validation reports the first offending row and any dead handle before load commits. |
| HierFault, HierWork | GcHierFault, GcHierWork | Simulation owns the development bit mask in declaration order and eight u64 counters. |
| Hier, fault, inject, count, work, reset, resume | gc_tree_fault, gc_tree_inject, gc_tree_count, gc_tree_work, gc_tree_reset, gc_tree_resume | Tree owns requests and reusable scratch. Resume releases pending changes. |
| Epochs, start_over | gc_tree_start_over, gc_tree_epoch_slot, gc_tree_epoch, gc_tree_apply_breaks | Presentation keeps per-index serials, reset revision and pending breaks outside saves. K decides whether a restart clears them (the owner truncates its Vec), chooses the length the table must reach and the slot a break writes, and writes the one slot the owner lends. |
| World::set_parent, set_parent_keep_world | gc_world_set_parent, gc_world_set_parent_keep_world | Tree checks life, cycle and unchanged parent before any inverse, then publishes edits and queues a break. |
| World::parent, children, descendants | gc_world_parent, gc_world_children, gc_world_descendants | Borrowed link reads. Depth first excludes the starting entity. Every handle carries a presence bit. |
| Children, Iterator::next, DoubleEndedIterator::next_back | GcChildren, gc_tree_next, gc_tree_next_back | Cursor owns both remaining ends and their presence. Neither operation retains a loan. |
| World::forge_links | gc_world_forge_links | Development replacement through the same row writer. |
| Read::parent, children, descendants | gc_read_parent, gc_read_children, gc_read_descendants | Reads records a row dependency for parent and a column dependency for iteration. |
| Read::pose_epoch, epochs_start_over | gc_read_epoch_slot, gc_read_pose_epoch, gc_read_epochs_start_over | Epoch and life dependencies for an index, reset for the strict revision test. K decides whether a live entity's slot lies inside the table; the owner lends that slot or nothing. |
| World::pose_now | gc_world_pose_now | Tree folds current local transforms up to the root. No value without a local. |
| Read::poses_marked | gc_read_poses_marked | Store lends ordered presence marks. Reads observes WorldPose and lives. |
| collect, seeded_exit, place, union | gc_tree_collect, gc_tree_seeded_exit, gc_tree_place, gc_tree_union | Tree owns dirty indices, sorted merge cursors, comparison charges and placement effects. |
| links, propagate, despawn, changed_subtrees | gc_tree_links, gc_tree_propagate, gc_tree_despawn, gc_tree_changed_subtrees | Tree reduces dirty roots and break roots independently. Despawn retires in reverse preorder. |
| relation, check | gc_tree_relation, gc_tree_decode, gc_tree_check | Detached run and row storage belongs to the load. Validation scratch is proportional to the saved rows. |

## Ownership and limits

The source rows list the K files reached through the integrated
adapter. The standalone World and batch functions in `world.lsrk`
and `batch.lsrk` have separate replay evidence at rung 2. They
are additional entry points for the combined K build.

Tree has two consumers. In the joined World specialization,
`gc_tree_change` reserves moved and break capacity before splicing the
links or committing a Transform. Status 9 requests a bigger loan or the
end of staging. The owner lends five u64s per relation, one u32 epoch,
24 u32s per derived row, and scratch. A derived row starts with pose,
matrix, membership and two mark flags, then holds ten pose words, one
matrix flag and twelve matrix words. A discarded subtree releases its
descendants before their parent. Caller storage is reusable. The step
consumes sorted sets and reserves scratch before writing. A failed
reservation leaves the uncommitted prefix disposable.

The second consumer is the Rust World with the real generic store.
The [adapter](oracle/adapter) passes typed observations into K at run
time and applies the returned effects. K holds the operation, progress,
charge, growth request and next index. It chooses the order of work
and publication. Each completed request resumes the K driver. A caller
that stops before publication discards its candidate and its loans.

| Request | K decision | Rust effect |
|---|---|---|
| gc_tree_scan, gc_tree_placement | Stop at the last relevant page, request masks by word, advance both merge positions, charge, place or remove | Lend marked Transform words and masks, observe life and membership, publish the requested component |
| gc_tree_presence, gc_read_poses_marked | Stop or resolve an index and emit the presence bit | Pull the typed revision stream and resolve the current generation |
| gc_tree_tick | Probe, release early, sort, collect, merge, reduce, walk, charge, write, place and release | Execute each request with the simulation's scratch loans and column handles |
| gc_tree_report | Select serial, reduction, subtree order and report position | Resolve live handles and pass each report to presentation |
| gc_tree_restore | Select the sink and roots, complete walks before publication, recompose if requested | Query Links, stage rows and insert the requested typed values |
| gc_tree_feed, gc_tree_chain | Select revision streams, reduce roots, follow parents and fold transforms root first | Supply marked indices and requested parent or local values |

A handle is a u64 (index low, generation high), and absence is not a
value of it: a forged `Entity(u32::MAX, u32::MAX)` has the all-ones
bits. So every optional handle that crosses the ABI travels with a
presence bit (`some` masks in GcChildren, GcTreeYield, GcTreeVisit,
GcTreePatch, GcTreeLinks and the arguments of gc_world_set_parent and
gc_tree_root), and only K's own World specialization, which stores live
handles alone, reads the all-ones word as absence. On load, dead-link
masks distinguish a forged all-ones handle from absence while an earlier
row checks a neighbor. Rust's epochs can reach index u32::MAX for a
forged descendant; K chooses the slot and the length the table must
reach, and the owner resizes and lends that one slot, not the whole
vector. If a saved owner is
missing, K returns rule 7 before checking the relation and the adapter
raises the original store-invariant panic. The normal store admits only
live owners. The u32 ABI checks scalar counts and loan lengths before
entry. A larger loan cannot cross this interface in a single call.

The generic store owns column iteration, component lifetimes, publication,
revisions and borrows. Rust lends growable memory, converts entity and
pose records and supplies the presentation sink. The old-step comparison
remains under cfg(test). K's standalone World specialization covers empty
and Transform bundles. It owns companion storage on caller loans.
The complete integrated port still depends on the other groups for those
typed World and store services in an all-K application.

For differential floating point comparisons, any two NaNs agree.
Every other value, including signed zero, must have identical bits.
Packed World words canonicalize NaNs. Live pose output uses an f32 loan
so that the unchanged Rust tests can examine the arithmetic result.

## Reproduction

Use the environment in [PORTING](../../../PORTING.md) and the pinned
Exact3 tree as RUST_TREE. Its game subdirectory is the workspace.
K_PIN and EXACT3_PIN supply the compiler and reference commits. The
script prints a new work directory under CARGO_TARGET_DIR. Python, Node, the pinned Rust
toolchain, a populated offline registry and the workspace version of
Bun are needed for the full check.

* `./check.sh build` needs no Rust checkout. It verifies and builds the
  production join on native64 and wasm32. The order is base/join,
  base/data.join, the shared look buffer (which the World's Shown
  publisher borrows, joined with its exports private as the world group
  joins it), world/join, pose/join, then [join](join).
* `./check.sh` regenerates the vectors, checks the committed bytes,
  compares the complete hierarchy test list in both runs and exercises
  the native library via the unchanged core and camera tests. It writes
  evidence.json in the printed work directory after success. The
  [committed receipt](evidence.json) is a snapshot of a successful run.
  The separate hierarchy run includes normally ignored cases and
  overlaps the core count.
  The check also generates one million single-row and one million
  multi-run inputs, comparing result, error, reader progress and work.
  It then compiles the adapter's codec.rs unchanged against the
  original derives: one million Links cases (in place and by saved-field
  plans with reordered, missing, unknown, repeated and retired fields)
  and one million WorldMatrix values. It compares value or refusal,
  reader position, skip and the bytes written again.
  It compares public reads and all 19 load vectors against both crates.
  Each ABI entry needs a successful call and a separate test that skips it. The
  receipt distinguishes a changed result from a missing call.
  The compiler `laser --version` reports must equal K_PIN, and
  LASER_PIN and `$KPORT/compiler-pin` wherever they exist, at the start
  and again at the end; the receipt lists the sources compared. Every
  `laser test` call reads the JSON report and requires exit status 0,
  `ok`, the one entry asked for `complete` and every test run (an
  `invalidated` entry is a failure), or, for the mutant file, exactly
  the seeded mutants failed.
* `./check.sh replay` stops after writing replay.json in the printed
  work directory. It omits the integration overlay and leaves the
  checked-in receipt alone.
* `./check.sh bench` measures alternating child reads over the same
  Forest, including each ABI crossing, and a save and load of that
  Forest (oracle/bench_codec.rs), whose Links rows K writes and reads.
  Before those it runs oracle/bench_rows.rs: Links' Data alone, the
  original derive against codec.rs over K in one process
  ([oracle/bench-codec.txt](oracle/bench-codec.txt)). The optimized processes run in
  alternating order. One warmup pair precedes seven recorded pairs.
  The command checks each checksum and reports nanoseconds and peak KiB.
* `python3 oracle/replay.py` joins the K and replays the committed
  vectors under `laser test` with no Rust tree. For the mutation sweep,
  `OUT=<dir> oracle/faults.sh validate.lsrk api.lsrk ...` runs
  `kmutate FILE --root <tree> --run 'python3 oracle/replay.py'` on each
  file (seed 1, 30 faults, TREE_CORE naming the crate directory for the
  shared K). The ordinary check repeats every formerly surviving fault
  of the earlier sweeps ([mutation-survivors.tsv](mutation-survivors.tsv)
  lists the equivalent ones, [oracle/restated.tsv](oracle/restated.tsv)
  the lines a later fix rewrote).
* The probe (`oracle/adapter/probe.rs` with `edges.rs`) runs the same
  program against stock Rust and Rust over K: public reads, the 19 load
  vectors, the CollectedByQuery charge for 0..40 and around each power of
  two up to 1025 rows, and 1106 forged-row cases (all-ones and low-index
  forged handles in every field of a root, a middle child and a lone
  entity, through every read and edit). Both programs must print the
  same bytes. The few cases on which stock Rust itself allocates 16 GiB
  (a break that reaches a forged first child of index u32::MAX) are
  left out on both sides, and the run stops if either passes 4 GiB.
  It also prints the authoring description (both shapes and abouts),
  WorldMatrix's shape, about and every cut of its bytes, and loads of
  forged saves: Links' fields reordered or rotated (K's plan), a field
  missing, and a bad flag in place and in a plan (K's text).

## Size and evidence

The 15 rows in the ledger cover 4,870 Rust lines by `wc -l`. The four source files
account for 1,390 lines.
All 11 test files have replays. Three of them require separate vectors
for computations that bypass hierarchy code in the integrated tests.

The following counts use physical lines, including comments and blanks.
Only the top-level implementation is Tree's production code. The adapter,
oracle, checks and unchanged dependency snapshots earn no coverage.

| Files | Lines |
|---|---:|
| Tree K including the private index declaration | 1,961 |
| Vendored game/data and game/math snapshots | 1,395 |
| Rust harness and benchmark in oracle | 1,304 |
| Private K probes and vector drivers in oracle | 1,712 |
| Python, Node and shell harness including check.sh | 766 |
| Rust transport, codec conversion and generic store drivers in oracle/adapter | 1,459 |
| Python overlay and integration runner in oracle/adapter | 494 |

[Research](research.md) records the cases, mutation sample, failures
and limits of the timing comparison. The raw sample in
[oracle/sample.tsv](oracle/sample.tsv) predates the initial private
probes. [oracle/sample3.tsv](oracle/sample3.tsv) records the compiler update sweep.
[oracle/sample4.tsv](oracle/sample4.tsv) records the audit fix sweep on
335a4d45: 30 faults in each of ten files, 68 accepted by the replay of
that day. Each is now refused by a Rust-recorded vector or a K test, or
listed with the reason it is the same program in
[mutation-survivors.tsv](mutation-survivors.tsv).
[oracle/sample5.tsv](oracle/sample5.tsv) records the third audit's
sweep on 3214567e (seed 1) of the files that round edited: api.lsrk,
roots.lsrk, and hier.lsrk twice, before and after its two new functions
moved to the end of the file. [oracle/sample6.tsv](oracle/sample6.tsv)
is a second api.lsrk sweep with seed 2. [oracle/sample7.tsv](oracle/sample7.tsv)
records the shared-types round (seed 1): the new codec.lsrk and
hier.lsrk after its encode left, 11 accepted of 60. Eight now fail
named tests and three are the same program. The check repeats every
accepted fault of the six samples that is not listed as the same
program.
