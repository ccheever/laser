# Hierarchy

The [group ledger](coverage.csv) distinguishes implemented behavior from the target interface below. The simulation owns the World and the arena loans for one hierarchy. Only tree changes relation rows. Only the store publishes a component write or retires a live generation. A tree operation returns its decision and ordered effects before the caller releases the loans. Unpublished work is disposable on trap.

| Rust in game/core | K interface | State and publication |
|---|---|---|
| Links, InHierarchy | GcTreeLinks, gc_tree_place | Tree keeps parent, previous, next, first and last in attachment order. An empty row is absent. Derived membership marks follow placement. |
| WorldMatrix, Rebuild for WorldPose, WorldMatrix, InHierarchy | GcWorldMatrix, gc_tree_rebuild | Tree walks from roots. Pose provides value arithmetic. The store holds only parented derived poses and matrices for shear. |
| ParentRefused (Dead, ItsOwnParent, Cycle, Singular, NotFinite) | GcParentRefused | Caller gets reason and offending handles. Rejection publishes no transform, links or break. |
| LinkRule (Dead, NotReciprocal, NotAnEnd, NotInItsParentsList, Cycle) | GcLinkRule | Validation reports the first offending row and any dead handle before load commits. |
| HierFault, HierWork | GcHierFault, GcHierWork | Simulation owns the development bit mask in declaration order and eight u64 counters. |
| Hier, fault, inject, count, work, reset, resume | gc_tree_fault, gc_tree_inject, gc_tree_count, gc_tree_work, gc_tree_reset, gc_tree_resume | Tree owns requests and reusable scratch. Resume releases pending changes. |
| Epochs, start_over | gc_tree_start_over, gc_tree_apply_breaks | Presentation keeps per-index serials, reset revision and pending breaks outside saves. |
| World::set_parent, set_parent_keep_world | gc_world_set_parent, gc_world_set_parent_keep_world | Tree checks life, cycle and unchanged parent before any inverse, then publishes edits and queues a break. |
| World::parent, children, descendants | gc_world_parent, gc_world_children, gc_world_descendants | Borrowed link reads. Depth first excludes the starting entity. |
| Children, Iterator::next, DoubleEndedIterator::next_back | GcChildren, gc_tree_next, gc_tree_next_back | Cursor owns both remaining ends. Neither operation retains a loan. |
| World::forge_links | gc_world_forge_links | Development replacement through the same row writer. |
| Read::parent, children, descendants | gc_read_parent, gc_read_children, gc_read_descendants | Reads records a row dependency for parent and a column dependency for iteration. |
| Read::pose_epoch, epochs_start_over | gc_read_pose_epoch, gc_read_epochs_start_over | Epoch and life dependencies for an index, reset for the strict revision test. |
| World::pose_now | gc_world_pose_now | Tree folds current local transforms up to the root. No value without a local. |
| Read::poses_marked | gc_read_poses_marked | Store lends ordered presence marks. Reads observes WorldPose and lives. |
| collect, seeded_exit, place, union | gc_tree_collect, gc_tree_seeded_exit, gc_tree_place, gc_tree_union | Tree owns dirty indices, sorted merge cursors, comparison charges and placement effects. |
| links, propagate, despawn, changed_subtrees | gc_tree_links, gc_tree_propagate, gc_tree_despawn, gc_tree_changed_subtrees | Tree reduces dirty roots and break roots independently. Despawn retires in reverse preorder. |
| relation, check | gc_tree_relation, gc_tree_check | Detached run and row storage belongs to the load. Validation scratch is proportional to the saved rows. |

Run `./check.sh` with the environment in [PORTING](../../../PORTING.md) and RUST_TREE set to the pinned checkout. The production order is [join](join) after the lead's base, world and pose sources. Use `./check.sh build` without Rust or `./check.sh bench` for paired samples. The benchmark workload is alternating child reads of the same forest in an optimized loop. Time the entire iterator loop including each boundary crossing, compare checksums, and report process peak resident memory.
