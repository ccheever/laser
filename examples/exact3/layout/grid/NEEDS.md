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

## Operations published at aa4e82d684

All seven requests above now have K operations. The [isolated
join](oracle/job_loans.py) checks the following unmodified layout API
sources against grid's frozen declarations. Include each file once in
the job that owns the storage. Use the entry points below when that
job can supply its live tables.

| File | Contract for the grid consumer |
|---|---|
| [Child lists](vendor/layout/api/shared/grid_children.lsrk) | Move the original directory into la_grid_child_lend. Keep the job, arena, slot and generation through push, replace and prefix. Apply every event, including on unwind. Take the list back once. |
| [Checkpoints](vendor/layout/api/shared/grid_checkpoint.lsrk) | la_grid_checkpoint_save retains the actual lane slot and moves its child directory. Restore into a separate empty key. Finish the old hold on completion or cancellation. |
| [Questions](vendor/layout/api/shared/grid_questions.lsrk) | Keep the ticket from la_grid_ask across yields. Return the space hold on reply or cancellation. Consume the answer once. Intrinsic requests carry no space hold. |
| [Fragments](vendor/layout/api/shared/grid_fragments.lsrk) | Pair the graph session with the actual fragment ID, including zero. Cancel against the original FIFO and resume after servicing it. Retire only its matching head. |
| [Out of flow](vendor/layout/api/shared/grid_flow.lsrk) | Loan one slot to one frame, read both optional fields and return to the original node. Keep the loan alive when the 17-word projection is too short. |
| [Tree and scan](vendor/layout/api/shared/grid_tree.lsrk) | Keep the packed tree identity, generation and mutation turn. la_grid_tree_step handles one edge or page using the frame's walk and nine scan words. Refuse stale loans and resume after growth. |

The [capture](oracle/job-loans.json) covers 14 API tests, a retained
walk started by grid's selector and [both grid factories](oracle/provider_turns.lsrk)
on the API frame stack. The [binding notes](EXPORTS.md) describe the
remaining provider request. The live solver still receives a Rust
layout job and a dynamic LayoutTree. It needs access to that job's
actual storage and release queue before these isolated operations can
replace the host calls. Copying the tables would change identity and
reference counts. The shared grid schema and the three grid-owned
interfaces remain unchanged.
