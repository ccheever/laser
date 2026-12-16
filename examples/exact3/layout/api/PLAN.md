# exact-layout handoff

The lead owns `shared.lsrk`, the join order, the interface index and the combined coverage report.
The table assigns **one writer per Rust file** at fa6a2bcc. Paths are relative to layout/api,
under src/ unless marked tests/ or examples/. Each cell lists basenames without .rs.
Tests inside a module travel with that module, including the two compile-fail examples.
Each writer puts production sources in its group directory, tests and oracle support there too,
and supplies its row updates to the integrator. Only the lead edits the root files.
Keep evidence separate until an integrated run can demonstrate the handoffs.

## Launcher assignments

[GROUPS.tsv](GROUPS.tsv) is the launcher's exact ownership list. The lead
has taken pages and lib into core. The first three files are complete. Pages
and collections are the next producer because nine groups directly use
their storage. The existing vendored layout/unit and base snapshot 007 table are included once. Lists
also owns space interning, and txn includes the product fixtures. This
keeps all 12 assignments between 987 and 4,851 Rust lines. The other
11 groups can start from the frozen contracts. The dependencies below
give the integration order. Use the directory name in the first column
as your group name and keep your own coverage.csv and check.sh there.
Put requests for changes to shared.lsrk under `## For the lead` in your
group's NOTES.md. Read LEAD-NOTES.md on each merge.

Each writer lists its own Rust files once in coverage.csv. The root ledger
covers the five core assignments. oracle/scope.tsv is the inventory, with
line counts and file kinds only. The combined check matches these paths
against GROUPS.tsv and Rust, then summarizes the individual claims.

## Order and interfaces

Read from top to bottom for link order. Peers with the same prerequisites can work in
parallel. A prerequisite names the value or service contract needed for integrated testing.
Use local K fixtures for unavailable producers, mark the gap, and omit fixtures at link time.
Test a consumer both on a valid result and on its producer's refusal.

| Group | Rust files | Needs | K API provided to the next group |
|---|---|---|---|
| core | types, ratio, host, pages, lib | - | Key tagging, physical axes, baseline selection, static offer/offset and forwarding, dependency replacements, aspect validation and transfer, host measurement and style edits. See the shared values below. Page index and pool loans over a high/low u64 key and typed payload index. Find, insert, remove, pop, mark and retire. Supply the collection operations used from lib and the FNV byte writer. Preserve the dense directory limit and radix fallback. |
| lengths | percentage, calculation, style/resolve, style_forms, positioned | core | LaCalcTable stores linear expressions and bounded comparison programs. la_resolve_length(value, basis, table) returns optional raw units or diagnostic. Supply edge, text, alignment and relative positioning operations. Wire the host resolver queries here. |
| text | shaper, lines, tests/line_records | core | Paragraph storage, fallback, request validation, deterministic shaping, line hashing and interning. Poll with lookup identity and edit budget. Return pending or a retained lines ID. Release by ID. Test the arena calls with graph. |
| lists | child_list, lanes, space | core | LaChildList handle, indexed get, cursor, COW append/replace/shift, transfer and one-chunk release. Emit retain/release intents to graph. Optional lane snapshot table holds no fragment ref. Normalize LaConstraintSpace with deps and hints. Intern, lookup, retain and release spaces, exclusions and tokens. Last space release returns both outgoing holds. |
| tree | style, style/tree, style/children, style/admission, style/order, style/state, style/undo, style/tests, job_tree | core, lengths | LaSimpleTree slots, read by generation, child scan, turn, mutation, admission, ordinal/bitmap maintenance, field snapshots and restoration. Return old values to txn. Supply immutable style projections and text versions. |
| graph | fragment, tests/publication, tests/reuse | core, text, lists | LaFragmentArena owns insert/get/retain/release, cache lookup/store, per-node records and drain. Bind the list, interner and line protocols here. Test cross-arena installs and reacquisition during drain. Use tree for reuse tests. |
| scene | canonical, canonical_bytes, receipt, interim, tests/fields, tests/receipts, tests/interim | core, graph | Postorder tables and little-endian bytes. LaReceiptDiffJob consumes one budgeted comparison at a time. Apply against base, fresh walk, root-only recomposition and publication. Use a borrowed override lookup for boundary patches. |
| views | scroll, paint, sticky | core, lengths, graph, tree | LaScrollContent accumulation and scrollport, paint order and sticky constraints from one published root. Use job publication revision as a guard. |
| leaf | leaf, tests/leaf | core, lengths, tree, graph | MeasureLeaf replies from a snapshot, constrained sizing, memo and frame answers. Use core shared metrics validation. Exercise installation with jobs. |
| observe | incremental/children, incremental/observe, incremental/state, incremental/state/compare, incremental/unfinished | core, tree, graph, scene | Record, clone retaining, compare and release questions and run summaries. Store non-owning bookmarks, implement resume cursors, development turn checks and state dump. |
| jobs | job, job/cold, job/shaping, retirement, tests/support/pair, tests/jobs, tests/frame_stack | core, graph, scene, tree, text, leaf, observe | LaLayoutJob starts, steps, polls, dispatches, queues writes and delivers tickets. Own cold frames, pools, retirement and release polling. Implement transaction hooks via explicit requests to txn. |
| txn | incremental, incremental/revalidate, incremental/rollback, examples/common/mod, examples/no_leaf, examples/seeded_leaf_storage, examples/with_leaf, tests/paid_by_use, tests/style_forms | core, jobs, observe, tree, scene, views | Begin/edit/validate/commit/rollback. LaRevalidationResult carries receipts, retired keys, spent and visit counts. Handle isolated job requests through jobs. Register the fixed solver, run with and without leaf support, preserve negative link seed, verify style admission and refusal across jobs. |

The file group owns extensions even when their Rust receiver belongs elsewhere.
For example, lists supplies the arena's lane-record operations and scene supplies
published_child. Jobs owns scheduling, txn owns the journal. Keep the interface
acyclic by passing actions and results between them. The integration step routes a
request before resuming the requesting cursor. No closures or Rust callbacks should
implement K logic. Product tests and cross-group cases run once their services join.

## Shared contract

Generate the public module and private preamble from `shared.lsrk` as
described below. Start the entry with the preamble, then the production
files in group order. Append the lead's projection.lsrk, boundary.lsrk, observation.lsrk, work.lsrk,
journal.lsrk, roots.lsrk, shaping.lsrk and cold.lsrk after txn and before the tests
in the full production join. It uses the completed service manifests
without any adapter source. Each imported exchange record has one declaration in
exchange.lsrk. Keep the sum-dependent records with the sums. Prefix types
with La, functions with la_, constants with LA_ and discoverable tests with test_la_.
Use snake case receiver then method, e.g. la_node_key_owner. See README for the full
name index. Keep helper names group-specific. Private storage records, cursor internals
and group-specific success values stay with the writer. Request additions to shared
through the lead. Do not fork shared types.

* LaNodeKey contains index and generation u32. The anonymous bit is bit 31 of
  generation. Tree looks up the owner with this bit removed. IDs are u32 by domain,
  epochs and revisions u64. Optional IDs have independent presence, including ID 0.
  Raw LayoutUnit is signed i32 with 64 units per pixel. Saturate at each operator.
  LaLayoutPoint, LaLayoutSize, LaLayoutRect and LaLayoutSides use physical order.
  Axis 0 is x or inline per the caller. Arrays of sides use top, right, bottom, left.
* LaWriting, LaBaselines, LaOutOfFlow, LaSubtreeDeps, LaSubtreeHints and
  LaAspectRatio are values. Never fold node-local hint flags into the child counts.
  Forwarding reads only the needed parent and child style projections when no
  containing block exists. LaHostBlock consumes one immutable LaLeafMetrics reply.
  Root style works on a local copy. Resolve padding then requested insets and caps
  against the specified basis. Commit both axes on success only.
* Use explicit tags in stored records and at the ABI, in declaration order starting
  at zero unless named constants specify otherwise. Match sums inside K. Use
  LaLengthValue, LaBoxStyle, LaTextStyle, LaConstraintSpace, LaIntrinsicInput,
  LaMinMaxSizes, LaPlacedChild, LaFragment, LaLineRecord, LaShapeTicket,
  LaSceneKey, LaGeometry and LaPlacement for exchange. Variable collections are
  owner-relative handles or LaSpan(start, count) indices into that owner's tables.
  No slice survives a return. Validate UTF-8 once on entry, keep byte ranges u32
  and aggregate byte counts u64. Preserve raw glyph float payloads in the codec.
* LaBudget(remaining, spent) is edited by exactly one running call. Charge before
  attempting work. Checkpoint polling offers at most one unit and restores withheld
  credit. Distinguish yielded, needs shaping, done and refused. LaFrameStep
  distinguishes continue, ask, shape, finish and refuse. LaFrameAnswer transfers
  either one fragment hold or min/max values. LaLayoutRefusal preserves the
  discriminant and payload, including named solvers, leaf failure and unit diagnostic.
  Never read edited state or infer exact charge after a trap. Discard the unpublished
  job and invalidate its outstanding tickets.

## Ownership and cleanup

1. One session owns the tree, arena and job directories. The tree is the sole writer
   of generation, epoch, style, text, admission and measured-source slots. Resolve a
   key and its generation at every resume. Tree edits transfer replaced records to
   the transaction journal or retire them immediately outside a transaction. The
   journal returns them on rollback and retires them on commit. Restore saved
   dependencies, child order and ancestor proofs with the fields. Turns only advance.
   The session lends txn a single cursor into the saved observation rows.
   A header or absent observation requires only a log record. The session
   stages cursor changes locally and dispatches graph work before publication.
2. The graph allocates monotonically named immutable fragments. Reserve publication
   storage, outgoing holds and queue capacity before exposing an ID or overwriting
   a cache entry. Hold the space, its optional dependencies, explicit exclusions,
   break and line references separately. Each held list chunk owns its child edges
   once per arena. Detach on mutation or foreign installation. A displaced cache
   entry releases once. Lookup borrows. A pending final release still counts.
   Reacquire before drain can leave the fragment live. Charge bounded FIFO work in
   order including new releases enqueued during a callback. Drop all table loans
   before reentry. A refused reservation leaves the parent, holds and task order
   available for retry. The queue retains unfinished iterators until requeue succeeds.
3. Jobs hold active frames, current questions, provisional observations and shaping
   batches until answer, cancellation or retirement. Validate session, generation,
   job, node, epoch and run before consuming a reply. Cancel invalidates pending
   work and releases drafts. Only accepted roots replace prior publications.
   Bookmarks borrow by identity and require a matching held observation and space.
   Revalidation stages patches and receipts under the journal. A receipt consumer
   checks the base before applying ordered operations. Paint and sticky readers
   borrow the published revision. Interim jobs retain base and result until drop.
4. Closing hands the job to LaLayoutReleases once. It owns waiting and active jobs,
   drains bounded batches and performs final synchronous shutdown at last drop.
   Session-owned K arenas hold the actual tables. No process-global mutable state.
   Value helpers allocate no persistent memory. A copied ID conveys no hold.

The failure and handoff cases follow [LLP 0035](../../../../llp/0035-exact3-release-port.research.md#layout-lifetime-graph)
and [LLP 0040](../../../../llp/0040-exact3-port.research.md#charging-a-batch-of-flex-work).
The earlier queue, reference, cache and flex trials are design evidence only. They
leave host duties and require rechecking against this pin before reuse.

## Joining the shared definitions

The declarations in shared.lsrk contain the exchange definitions. K accepts
fieldless sums. A matched tag selects the payload in its enclosing record.

| Sum | Carrier | Active payload |
|---|---|---|
| LaCalcValue | LaCalcTerm | linear, number or comparison |
| LaReceiptOp | LaReceiptEntry | key plus selected fields of value |
| LaQuestionKind | LaQuestion | space for Layout and Measure, intrinsic otherwise |
| LaFrameAnswer | LaAnswer | fragment or sizes |
| LaFrameStep | LaStepResult | none, question, shape, answer or refusal |
| LaLayoutRefusal | LaRefusal | name for strings, detail for limits or error tags |
| LaPoll | LaPollResult | none, batch, accepted or refusal |

LaBoxStyle.host groups the fields used in host sizing. The tree owns side tables
for the optional columns, flex outset, text properties and grid tracks. The u32
fields for lane indices, column count and font weight require u16 range checks
when admitted. Column count zero means absent, as Rust's payload is nonzero.
A zero line count is invalid. The initial line count is two. IntrinsicSizeKeyword
starts at one because zero denotes no keyword. Do not equate every Rust default
with an all-zero record (notably HeightProof, Available and ColumnFill).
LaAxes represents a pair of flags in array order. A logical pair stores inline
in x and block in y. LaDebugBudget holds the optional instrumentation separately.
Leaf must reuse la_leaf_metrics_fixed and la_leaf_metrics_valid from core/host.lsrk.
The lead supplies the shared release-budget primitives in core/budget.lsrk. Jobs
implements checkpoint withholding and the scheduling rules.

## Frozen join contract

The initial shared.lsrk is frozen at 3f127761. Only the lead may amend it.
Keep private implementation and test types with their group. Use
shared.lsrk as the single source of exchange types. On compiler
3214567e the aggregate splits this source between two files.

1. Call oracle/imports.py's modules on the complete text of shared.lsrk.
   Write the returned public definitions in exchange.lsrk beside the entry
   file. Every participating module imports the actual dependencies it
   names directly from exchange.lsrk, including nested record types.
2. Start the entry with the returned private preamble. Append the unit
   snapshot, the base table, the lead core, each group in GROUPS.tsv
   order and the session services. Each appears once. Call
   `consumer(body, fields, module="exchange.lsrk")` to prepend the import line.
   Repeat the selection for smaller test programs. Unused imports
   cause LSR0202 and a missing nested declaration causes LSR0203.
3. For a separate group build, python3 -B oracle/imports.py --emit
   writes fields.lsrk and preamble.lsrk under
   $CARGO_TARGET_DIR/layout-api-imports/shared. Use a simple sibling
   filename. Apply the same consumer function after appending the
   desired definitions. A module which uses only public records and
   no shared constants needs only its direct imports. Existing group
   harnesses may still include the single original shared.lsrk for
   tests that need private functions. Never include a record twice.

Read these sources through oracle/run.py's source function. The lead
keeps core/product.lsrk for lu_product in this unit snapshot. Update 5
also links the raw snapshot under LLVM 22. Review the substitution at
the next unit refresh. Keep the published file byte-for-byte intact.
A group must never modify or duplicate another group's sources. The lead runs
the combined check. Use the same seven columns as the root CSV. The
coordinator takes the strongest claim for each path from all CSVs.

For HostBlock, the lengths service answers a LaHostAction request with a
LaResolvedLength at its definite basis. Slots 1–4 mean padding in TRBL order,
5–6 mean top and bottom insets, 7–8 mean inline and block caps. Request 0
publishes the host projection, 9 refuses it. No result may be installed until
the action is terminal. Forwarding takes the fragment's size, offset and a
LaForwardStyle from the tree. The child lookup only needs position.

Keep every Rust test intact. Each group records the calls to its interface
made by those fixtures plus seeded and boundary inputs. Replay Rust answers
under laser test, then mutate, verify both targets and integrate the adapter
with stock suites. A test file counts as replayed only after all its cases run
against their K owners. Rung 3 requires the original suite and a real consumer
through the adapter. See [the updated rules](../../PORTING.md).

## Combined build

Use `./check.sh build` with LASER, LASER_LEAN_CHECK, CARGO_TARGET_DIR
and LASER_CACHE_DIR set. It verifies and builds the native library
and Wasm module with Lean and stops there. No replay, Rust toolchain
or Rust checkout is required. Run `./check.sh joined` for the additional
consumer tests and checked-in stock replays. The root
joins shared.lsrk, vendor/layout/unit/lib.lsrk, vendor/base/table.lsrk, the core sources listed
in oracle/run.py, then production files in GROUPS.tsv order. Each group
may specify a SOURCES file with one group-relative path per line. See
LEAD-NOTES.md for automatic discovery.

The module build stages these inputs in producer order.

1. For text, add the named writers and delivery operations in
   text/oracle/{shape_abi,line_abi,adapter_ops,delivery}.lsrk. They
   provide the concrete hash writer and shape batch callback.
2. Use tree/session.lsrk in place of tree/portable.lsrk. Add provider,
   journal, pages, calcs, transactions and debug from tree/. The provider
   defines la_tree_bind_removed and la_tree_take_removed. Stop tree/undo.lsrk
   at the parent reference loops marker. The journal supplies the two
   production child walks. Keep the loops in the independent comparison.
   Pass the editable heap through txn/restore.lsrk. Move the wire style
   into LaTxnNodeSave.style and leave fields.styles empty while held.
3. Include observe/saved.lsrk, all nine jobs/CONSUMERS, txn/owners/SOURCES,
   the private operations in oracle/groups.py shared_services() including
   txn/live/SHARED, then txn/live/SOURCES. Finish with the ordered view
   in oracle/storage/bookmarks.lsrk and the eight session files.
4. Coalesce imports by module before the first declaration. Copy the
   transitive siblings from shared/ unchanged. The field journal uses
   fields.lsrk. Generate exchange.lsrk once for both the entry and the
   postings sibling. Keep the page client in tree/pages.lsrk in the
   entry and the page table module in shared/pages.lsrk as a sibling.

Flat callers still read the group SOURCES manifests unchanged. The
portable jobs comparison imports the three overlay operations directly
and retains its original generated fields.lsrk when the field journal
and exchange imports are absent.

The full `./check.sh` additionally
uses RUST_TREE, runs each group's check from a scratch copy of its directory, verifies both
combined targets, probes every shared declaration and runs the lead gate.

The 335a4d45 probe built 129 of the original 137 record layouts on native64 and
wasm32. It passes a constructed value to an imported reader in each
case. The earlier 9d7587d8 and 91ed8193 builds accepted 39. Booleans
and nested public records now work. Sums still block LaCalcTerm,
LaReceiptEntry, LaQuestion, LaAnswer, LaRefusal, LaStepResult,
LaPollResult and LaStepContext. The last contains LaAnswer.
Keep those eight and the seven sums in the private preamble.
The other declarations retain all field names, types and order.
The new LaAcceptedRoot payload for the live directory is an additional
numeric record. The expanded probe builds 130 of 138 on each target with both
335a4d45 and 3214567e.
Its space, solver and fragment fields are all u32. Its
owner lends the row array to la_accepted_read and la_accepted_change.
The latter writes an old value back into the caller's single row only
when replacing or removing a live entry.

Lengths uses LaCalcTerm. Tree and jobs use LaRefusal. The other
nine groups name only records that now qualify. Constants, private
functions and sums still require shared source where used. The
import test records each group's direct references and checks that
the emitter and the two-target experiment agree.


On 3214567e an entry can also construct a local FixedArray of imported
numeric records with nested numeric fields and pass an edit slice to a
sibling. Keep the padded array size within 4096 bytes. Include any bool
state in a separate record passed by value or by edit, outside the row
slice. See the nested row example in Update 7 of COMPILER.md.

Use oracle/laser_tests.py for lead tests. Pass every intended entry
explicitly. A successful version 2 report must give one complete entry
per requested path in order, exit 0, ok true and every test passed.
Imported test functions run only if the containing file is itself named.
Seeded failures require complete entries too. Invalidated runs must be
repeated. The native timeout for lead suites is 3,600,000 ms.

For a consumer of shared/postings.lsrk, name the generated public
module exchange.lsrk and pass that name as the module argument to
consumer. This also permits shared/fields.lsrk, the field undo
operations, to be a sibling. Both the entry and posting module must
refer to the same generated declarations. Standalone groups that do
not use these siblings may keep their existing fields.lsrk name.
