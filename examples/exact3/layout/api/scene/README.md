# Scene interface at Exact3 fa6a2bcc

The [group contract](../PLAN.md) sets the join order and the declarations in shared.lsrk.
The table lists the source counterparts. [Coverage](coverage.csv) records the evidence for each file.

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

## Rust boundary

The five implementation files in SOURCES total 1,089 K lines. The table
names the K types and operations. Slice exports marshal their state in
fixed-width words across the ABI. For example, la_scene_job dispatches
new, keep, kept and drop, while la_scene_poll advances the same diff.
[Loan layouts](NOTES.md) give the caller's capacity and lifetime obligations.

The adapter holds the Rust producer closure, lends backing arrays, converts
the public values, and submits requests to the existing arena and release
queue. It preserves the async checkpoints and passes through the budget
words that K updates. The other groups' Rust services stay in the integrated
test workspace. The standalone K build joins the lead's shared, unit, base
and core providers and the lists and graph sources once each. No generated
Rust source or binding is needed to reconstruct the K library.

The Rust adapter is 1,033 lines plus 44 lines of Python for the overlay.
The remaining oracle harness is 1,505 lines of Python, Rust, JavaScript
and K. These counts exclude check.sh, generated bindings, vector data and
the sample CSV. Only the five implementation files count as ported K.

## Reproduction

Run from this directory. Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR
and CARGO_TARGET_DIR to the compiler, checker and writable cache paths.
The lane environment also selects the Rust toolchain. Point RUST_TREE to
the Exact3 pin for differential testing, integration and timing.

* `./check.sh build` verifies and builds native64 and wasm32 and compiles
  native Rust bindings. It needs no Exact3 checkout.
* `./check.sh` harvests vectors against the stock release library, compares
  them to the frozen inputs and answers in oracle, runs the standalone
  Wasm replay and the three K test builds, checks the seeded faults, and
  runs both unmodified Rust suites through a scratch overlay. It refreshes
  evidence.json. Cargo uses the locked workspace and offline mode.
* `./check.sh mutate` runs the supplemental kmutate sample on the five
  implementation files. It writes one TSV per file under the scene build
  directory. Compare any accepted faults with mutation-survivors.tsv.
* `./check.sh bench` prints raw paired samples of the mixed root offers.
  The initial measurements are in [samples.csv](oracle/samples.csv).
