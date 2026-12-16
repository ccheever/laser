# Interfaces owned by exact-layout

Grid consumes the layout API's own declarations. The [vendored
schema](vendor/layout/api/shared.lsrk) defines LaNodeKey, LaOutOfFlow,
LaConstraintSpace, LaChildList and LaLaneCheckpoint. Grid must not
fork those declarations. The operations below concern the live
resources of a host job. They are not requests to redeclare a record.

All paths in the table are relative to `layout/grid/src/`. The counts
are newline counts. A source may use more than one interface. The
initial inventory had no partial source rows. The sizing lane later
reopened sizing.rs for arithmetic and audit work. These counts refer
to the files that consume each loan.

| Rust type | Owner | K interface used or needed | Consumers | Lines |
|---|---|---|---|---:|
| BoxChildren, NodeKey | exact-layout, tree | Use the published constructors and edge requests in tree/children.lsrk with the original node index and generation. | lib.rs, lanes.rs, placement.rs | 3,231 |
| LayoutTree, TextScan | exact-layout, tree | Borrow the tree for a single edge or text query. Preserve the text source identity and version across suspended scans. The tree lane supplies the cursor and scan code. | placement.rs, lanes.rs | 1,808 |
| ConstraintSpace, QuestionKind | exact-layout, jobs | Lend a typed pending question across a yield. A reply consumes the loan once. Cancellation must return the same hold to the job. | lib.rs, lanes.rs, position.rs | 3,026 |
| OutOfFlow | exact-layout, views | Transfer a live LaOutOfFlow slot with optional rectangle and containing block between the fragment and the frame. Preserve nested options when handed back. | lib.rs, oof.rs, simple_inline/support.rs | 2,502 |
| FragmentArena, FragmentId | exact-layout, graph | Retain, release and retire a typed slot on the job's existing release queue, including cancellation at every prefix. | lib.rs, placement.rs, simple_inline/support.rs | 2,821 |
| ChildList | exact-layout, lists | Lend the host job's child store to the published LaChildList operations for push, prefix copy and replacement. Preserve identity on reuse. | simple_inline.rs, simple_inline/patch.rs, lanes/incremental.rs | 3,731 |
| LaneCheckpoint | exact-layout, lists | Transfer a checkpoint with the live child list and restore the retained prefix without copying the host's identity. | lanes.rs, lanes/incremental.rs | 2,527 |

The lead now vendors tree/children.lsrk and tree/scan.lsrk unchanged
from layout/api at cc030652dc. The stored callback uses those operations
in the combined adapter. The Rust solver supplies the live tree loan.

The layout API already supplies K value operations for several rows.
The remaining dependency is access to the same live job, tree, fragment
and checkpoint storage that the Rust solver trait receives. An independent
copy of an arena cannot satisfy the lifetime or identity contract.
