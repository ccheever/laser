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
| `ReceiptDiffJob::keep` and `kept` | `la_receipt_diff_job_keep` and `la_receipt_diff_job_kept` |
| `ReceiptDiffJob::diff_with_patches` | `la_scene_patch_table` and `la_scene_poll` with a borrowed patch table |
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

The five implementation files in SOURCES total 1,165 K lines. The table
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

The Rust adapter is 1,081 lines plus 51 lines of Python for the overlay.
The remaining oracle harness is 2,109 lines of Python, Rust, JavaScript
and K. These counts exclude check.sh, generated bindings, vector data and
the sample CSV. Only the five implementation files count as ported K.

## Reproduction

Run from this directory. The environment supplies LASER, LASER_LEAN_CHECK,
K_PIN (or LASER_PIN), EXACT3_PIN and the pinned Rust toolchain. Set
RUST_TREE to the Exact3 reference checkout for the differential gate and
timing. LLVM tools including clang and llvm-ar, Cargo's offline dependencies,
the wasm32-unknown-unknown target, Python 3 and Node must be available.
The script uses CARGO_TARGET_DIR and LASER_CACHE_DIR if set and otherwise
allocates scratch space. It makes LLVM's ar available in its own PATH.

* `./check.sh build` verifies and builds native64 and wasm32 and emits
  the ABI. It needs no Exact3 checkout.
* `./check.sh` harvests against stock Rust, checks the frozen vectors, runs
  the independent Wasm replay and the three K test builds, checks seeded
  faults and runs both unchanged test suites in a scratch Rust workspace.
  Cargo uses the locked workspace and offline mode. Compare the printed
  scratch evidence.json with the committed report. The check creates a
  local report only if absent, as in the lead's disposable group copy.
* `./check.sh mutate` runs kmutate on each production file. The report
  for each file goes under the scene build directory. The command checks
  survivors against [the ledger](mutation-survivors.tsv).
* `./check.sh bench` writes paired mixed root offers to the scratch
  samples.csv. The [original samples](oracle/samples.csv) remain available.

The gate compiles [one extra caller](oracle/audit.rs) in two scratch copies
of the pinned crate. One keeps the stock code. The other uses the same
overlay as Cargo and adds a dispatch trace to the generated ABI bindings.
The gate compares normal results, checks the panic payload for each invalid
input and requires a successful dispatch for every scene entry. It then
injects an early return at each entry in turn, including each lifecycle
command. The report separates caller failures and output changes from
skips visible only in that trace. No monitoring code goes into the library
used for the original suites.
