# Scene interface at Exact3 fa6a2bcc

The [group contract](../PLAN.md) sets the join order and the declarations in shared.lsrk.
The following table is the target interface. See coverage.csv for what is implemented.
### src/canonical.rs · scene

| Rust item and public members | K interface |
|---|---|
| `CanonicalTree { root, fragments, spaces, exclusions, lines, breaks }` | `LaCanonicalTree` |
| `canonicalize_fragment_tree` | `la_canonicalize_fragment_tree` |

### src/canonical_bytes.rs · scene

| Rust item and public members | K interface |
|---|---|
| `LineRecord::encode_into` | `la_line_record_encode_into` |
| `CanonicalTree::to_bytes` | `la_canonical_tree_to_bytes` |
| `LayoutReceipt::to_bytes` | `la_layout_receipt_to_bytes` |

### src/receipt.rs · scene

| Rust item and public members | K interface |
|---|---|
| `SceneKey` | `LaSceneKey` |
| `Geometry { size, overflow, scroll, padding, border, lines, baselines }` | `LaGeometry` |
| `Geometry<From ref_Fragment>::from` | `la_geometry_from_ref_fragment` |
| `Placement { parent, offset, ordinal }` | `LaPlacement` |
| `SceneRecord { geometry, placement }` | `LaSceneRecord` |
| `ReceiptOp { Insert, Update, Replace, Remove, Reorder }` | `LaReceiptOp.Insert / .Update / .Replace / .Remove / .Reorder` |
| `LayoutReceipt { base_root, new_root, ops }` | `LaLayoutReceipt` |
| `LayoutJob::published_child` | `la_layout_job_published_child` |
| `ReceiptDiffJob` | `LaReceiptDiffJob` |
| `ReceiptDiffJob::new` | `la_receipt_diff_job_new` |
| `ReceiptDiffJob::step` | `la_receipt_diff_job_step` |
| `ReceiptDiffJob<Drop>::drop` | `la_receipt_diff_job_drop` |
| `SceneModel { root, records }` | `LaSceneModel` |
| `SnapshotRequired` | `LaSnapshotRequired` |
| `apply_receipt` | `la_apply_receipt` |
| `fresh_walk` | `la_fresh_walk` |

### src/interim.rs · scene

| Rust item and public members | K interface |
|---|---|
| `ConstraintSpace::root` | `la_constraint_space_root` |
| `PublishedBox { fragment, origin, parent }` | `LaPublishedBox` |
| `InterimJob` | `LaInterimJob` |
| `InterimJob::new` | `la_interim_job_new` |
| `InterimJob::step` | `la_interim_job_step` |
| `InterimJob::cancel` | `la_interim_job_cancel` |
| `InterimJob<Drop>::drop` | `la_interim_job_drop` |
| `absolute_boxes` | `la_absolute_boxes` |
| `InterimJob<Job>::step` | `la_interim_job_job_step` |
| `InterimJob<Job>::deliver_shaping` | `la_interim_job_job_deliver_shaping` |
| `InterimJob<Job>::cancel` | `la_interim_job_job_cancel` |

## State and transfer

| Resource | Owner and lifetime |
|---|---|
| Graph rows, child edges, raw line words, spaces, overrides | The session lends these for one call. Fragment and space holds belong to graph. Boundary lookup borrows without a retain. |
| Canonical tables | K allocates first-use IDs during postorder traversal. On success the caller owns the returned snapshot including rewritten edges. The stack and maps retire at return. |
| Bytes | K advances the append cursor, selects option payloads and backpatches line sizes. The caller supplies capacity and discards an unpublished result on refusal. |
| Diff | K owns both hold requests, comparison stack, pending matches, priority order, collection cursor and completion. Charge before a batch. Drop returns the holds and retires outstanding storage. A receipt transfers once. |
| Scene | The reader owns the records. K checks the base before writes, processes removals before edits and publishes the new root last. Fresh and absolute walks build independent maps. |
| Interim | K validates the space, requests the base hold and spends one credit before requesting the producer's rows. K builds child lists and chooses reuse. The job holds the result until drop. Cancel disables the producer. |

Run ./check.sh with LASER, LASER_LEAN_CHECK, CARGO_TARGET_DIR, LASER_CACHE_DIR
and RUST_TREE set. Use ./check.sh bench for the paired samples.
