# Tree handoff

The interface follows the [core index](../README.md). Live entity words
use the low half for the index and the high half for the generation.
All ones represents absence on live links. On load keep presence and
the dead-link mask until validation, even for an all-ones forged handle.
No tree operation retains an address.

## For the lead

No changes to types.lsrk. The local affine provider has been removed.
Tree uses the landed GcPoseFrame and GcPoseAffine and the operations in
pose/join. After merging 57ddbe47c, Tree now
uses base/data.join for the reader, codec and shape definitions.
No duplicate codec is listed in tree/join. Both callers use the
GcPoseCount record. gc_tree_propagate_roots returns status 1 before
publishing a frame on overflow. The single-row charge starts at zero.

Tree currently provides the GDTree declaration and index operations.
Include them once if a second group needs the same game/data routines.

The current World specialization has only generation, live, Transform
and pending break storage. World callers provide 5 relation words and
24 derived words per slot. They must clear these companion rows on reuse.
Call gc_tree_retire for subtree release. With a general component store,
pass the actual live, page and revision observations to the decision
functions and apply the ordered effects to that store. The runtime
oracle uses those calls. It still uses Rust to drive the page, ancestor
and traversal loops and apply the typed store and presentation effects.

With the updated pose count, the 118-source combined build at 57ddbe47c
passed native64 and wasm32. Lean approved 4,301 of 8,015 sites on each.
The standalone Tree build approved 1,559 of 2,724 sites on each target.

### Seams for hier.rs (shared types round)

Tree imports records.lsrk, shapes.lsrk, values.lsrk and diagnostics.lsrk
through shared.py `internal()` (oracle/replay.py `look`), and redeclares
none of them. tree/codec.lsrk now declares Links, its Option<Entity>
field and the debug WorldMatrix with `gds_shape_declare`. It writes them
with `gds_write_*`, reads them with `gds_read_next`, and gives `gds_what`
texts. The Data derive is gone from both types in hier.rs. What the
published forms lack for the row:

1. **game/store::Capture / Column has no host ABI.** versions, fetch,
   effective, kind and detached all borrow `Arena[...]`. `internal()`
   refuses `@export_abi` there, so the Rust crate at rung 3 cannot call
   them. The Links, WorldPose, WorldMatrix and InHierarchy rows
   therefore stay in game/store's Rust columns, and hier.rs reads and
   writes them as effects: `store.get/insert/remove`, `at`, `alive`,
   `despawn`, `own_pages`, `column_any_marked` and `work().add`. Needed
   for `complete`: a slice-based form of a column's page words and
   presence that the Rust store can lend, or a rung-3 store that runs on
   gs_column_*. Until then hier.rs stays `partial` with that remainder.
2. **No public Shape::skip.** `gds_read_next` refuses a sequence count
   past the bytes as `Reader::count` does: Invalid at the count.
   `Shape::skip`, which steps over a retired field, uses `skip_many`
   instead: count times the item's least width, End after the count.
   Tree calls base's `gd_skip_value` on the node words that
   `gds_shape_read` reports (`nodes`, `node_words`). This assumes that
   the shared graph keeps base's node layout. Requested:
   `pub fn gds_shape_skip(graph, words, shape, src) -> GdsStatus`, with
   `read` as the end.
3. **A refused flag's position.** `Reader::bool` takes the byte before
   refusing it. The cursor's `pos` stays before the byte. Tree adds one
   for code 2 so that a caller's reader stands where the derive's
   would (WorldMatrix is public). Requested: the stock reader position
   in the refused event.
4. **GdsAbout is not the whole About.** It has no record form
   (Named, Positional, Unit), no field unit, no default and no `marked`
   reference. Tree returns the form in its own record. It also asserts,
   from Rust's recording, that both types have empty units, no
   defaults and DESCRIBED.
5. **Shape and About hold `&'static str` and `fn() -> About`.** K's
   answers are data. The adapter leaks K's names once per type and maps
   each Items chain depth (1 or 2) to a fixed Rust function. A
   published host builder from GdsAbout rows and the names stream
   would remove that per-type table.
6. **A saved plan arrives as Shape values.** `Reader::saved_fields`
   gives `Rc<[WireField]>`. The adapter re-encodes each retired shape
   with `Shape::encode` for K to decode into a scratch graph. A host
   form of the plan (tags plus encoded skips) would avoid the
   round trip.

7. **Cost.** Per Links row the published writer and reader take about
   940 ns each way, against 16 ns (encode) and 125 ns (decode) for the
   derive. A Forest(1000) save and load is about twice as slow
   (research.md; oracle/bench-codec.txt). The binding copies nothing.
   The time is in interpreting the graph for each value. A checked
   handle validated once, or a per-shape specialized reader and writer,
   would be the place to start.

The game/derive seam is still `open` in SEAMS.tsv, but hier.rs no
longer depends on it.

## Update 3 handoff

The compiler is 2f0700f0. At 9a723f226 plus the Tree commits both the
140-source join and Tree built for both targets. The counts are
4,893/9,000 and 1,604/2,786 respectively. The Pose return type is
handled at both call sites.

The request drivers in hier.lsrk and copy.lsrk now select the marked
words, step and rebuild phases, frame chain, scratch growth, epoch
reports and change feeds. See the table in README.md for the division
of work. No shared types need changing. The sole maintained Tree ledger
is tree/coverage.csv. Please use its rows when refreshing the aggregate.
The snapshot in core/coverage.csv still describes the initial Tree slice.

## Clean archive audit

The Tree ledger now uses wc -l for all 15 files. It counts 4,870 lines
including 1,390 source lines. The assignment inventory adds one terminal
empty line per file. Keep using the Tree ledger when generating the
aggregate. Tree writes its fresh evidence.json inside the work directory
printed by check.sh. The committed receipt is a snapshot.

The combined 170-file build at aa1a78cb3 plus the Tree changes passed
on both targets with 5,947 of 10,813 sites approved. The standalone
Tree join passed with 1,613 of 2,806 approved. Validation now checks
the dead mask when inspecting a later neighbor and returns rule 7
if a saved owner is missing. Both changes use the existing row layout.
