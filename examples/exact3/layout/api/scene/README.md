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

The five implementation files in SOURCES total 1,260 K lines. The table
names the K types and operations. Slice exports marshal their state in
fixed-width words across the ABI. For example, la_scene_job dispatches
new, keep, kept and drop, while la_scene_poll advances the same diff.
[Loan layouts](NOTES.md) give the caller's capacity and lifetime obligations.

The adapter holds the Rust producer closure, lends backing arrays, converts
the public values, and submits requests to the existing arena and release
queue. It lends only the fragments a call reaches (a diff's two trees and
patch replacements, a walk's or canonicalization's tree), renumbered in
arena order, so a call's cost and bounds follow its trees. It preserves the async checkpoints and passes through the budget
words that K updates. The other groups' Rust services stay in the integrated
test workspace. The standalone K build joins the lead's shared, unit, base
and core providers and the lists and graph sources once each. No generated
Rust source or binding is needed to reconstruct the K library.

The Rust adapter is 1,179 lines plus 69 lines of Python for the overlay.
The remaining oracle harness is 4,929 lines of Python, Rust, JavaScript
and K. These counts exclude check.sh, generated bindings, vector data and
the sample CSV. Only the five implementation files count as ported K.

## Evidence

[The stock harvest](oracle/trace.rs) compiles one caller against the
unmodified Rust library and writes 509 vectors to oracle/vectors.xz. Each
vector starts with a tag:

| Tag | Count | Rust call | K entry |
|---|---|---|---|
| 0 | 123 | `canonicalize_fragment_tree`, `to_bytes` | `la_canonicalize_fragment_tree`, `la_canonical_tree_to_bytes` |
| 1 | 154 | `ReceiptDiffJob` at budget 1, `LayoutReceipt::to_bytes` | `la_scene_poll`, `la_layout_receipt_to_bytes` |
| 2 | 31 | `LineRecord::encode_into` | `la_line_record_encode_into` |
| 3 | 46 | `ConstraintSpace` interner sequence | lists space owner |
| 4 | 1 | interim publication | `la_interim_plan` and its cursor |
| 5 | 22 | `fresh_walk` | `la_fresh_walk` |
| 6 | 22 | `absolute_boxes` | `la_absolute_boxes` |
| 7 | 44 | `apply_receipt`, including stale bases and the scene left by a panic | `la_apply_receipt` |
| 8 | 66 | `Geometry::from` | `la_scene_geometry` |

Generated vectors vary every fragment, space and line field and share
children between trees. Each tag-1 vector with at most 2,000 rows also
runs through the 28-word elastic protocol: every loan, the page meta and
pool included, starts empty and grows only to the length K requests,
under budgets that include zero, and a cold diff also takes the direct
path. Every other vector caps the operation window at six operations,
so K passes its operations out in parts. The K test build has 682 tests:
the 464 vector traces, 152 elastic replays, the five root offers and
61 hand-written tests in private.lsrk, fault.lsrk, regressions.lsrk,
protocol.lsrk and replay.lsrk. protocol.lsrk pins each loan and size guard
at its boundary. Its shortcut test checks that the diff's step shortcut
agrees with la_scene_advance on crafted inputs.

[The runtime audit](oracle/audit.rs) also runs 2,000 seeded rounds of
generated arenas (trees and DAGs, shared chunks, repeated keys, extreme
offsets) through stock Rust and the adapted crate and requires identical
output lines: canonical bytes, absolute boxes, cold and warm diffs under
random budgets, and apply_receipt including the scene after a panic. Its
`ids` mode puts 8.4 million other live fragments next to a two-node tree
and compares the diffs, canonical bytes and walks of that tree.

`./check.sh mutate` runs kmutate on each implementation file, at most 40
faults and two jobs a file. A fault runs the file's quick subset first
(`--fast`, oracle/fault.py) and, if that accepts it, every vector and test
(`--run`). [The sweep table](mutation-sweeps.tsv) records, per file, the
counts and the hashes of the K file, of everything the sweep reads and of
the compiler. [The ledger](mutation-survivors.tsv) gives the reason for
each survivor, with the same hashes. The full check verifies these
hashes instead of rerunning the sweep. `./check.sh seeded` runs each
seeded fault of oracle/mutations.py through the runtime audit and both
suites; [seeded-faults.json](seeded-faults.json) is its last report.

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
  scratch evidence.json with the committed report. The check never
  writes into the source tree.
* `./check.sh mutate` runs kmutate on each production file
  (`SCENE_MUTATE_FILES` limits it to some) and writes the sweep tables
  under the scene build directory. Commit them with a reason for each
  survivor.
* `./check.sh seeded` runs each seeded fault through the runtime audit
  and the two suites and writes seeded-faults.json under the scene build
  directory.
* `./check.sh bench` writes paired mixed root offers to the scratch
  samples.csv. The [original samples](oracle/samples.csv) remain available.

The gate compiles [one extra caller](oracle/audit.rs) in two scratch copies
of the pinned crate. One keeps the stock code. The other uses the same
overlay as Cargo and adds a dispatch trace to the generated ABI bindings.
The gate compares normal results, checks the panic payload for each invalid
input and requires a successful dispatch for every scene entry. Every
adapter entry holds a guard while it runs: a call that returns or unwinds
without a successful K call fails the gate. It then injects an early
return at each K entry in turn, including each lifecycle command, and
withholds K's answers from each adapter entry in turn; the caller must
fail or its output change each time. A compiled control in which
published_child answers an empty table in Rust must be refused. The
report separates caller failures and output changes from skips visible
only in that trace. No monitoring code goes into the library
used for the original suites.
