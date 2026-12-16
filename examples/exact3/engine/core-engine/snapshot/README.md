# Core engine style snapshots

The interface below covers the five files in the snapshot group. The table is
the target contract. Only the rows and portions identified in coverage.csv
have evidence. Join the lead's types once before this group per PLAN.md.
View IDs start at one. Plan IDs are zero based. Tables belong to a plan
or a single snapshot, never a process. Completions borrow the session and
release all loans before reentry. The builder publishes a whole candidate
only after application succeeds. Drop failed candidates and their scratch
storage. Keep the old snapshot until its reader releases it.

| Rust type | K representation | Owner |
| --- | --- | --- |
| PlanIndex | CePlanIndex | One immutable plan plus lazy lookup and constant caches |
| SsrInstanceStep (Row, Arm) | CeSsrInstanceStep | Snapshot frame path with a key handle or optional arm |
| SsrCollectionRow (index, root) | CeSsrCollectionRow | Builder records the first root per visible row |
| SsrCollection (count, rows) | CeSsrCollection | Snapshot stores full count and cold window rows |
| SsrEvalOutcome (value, reads) | CeSsrEvalOutcome | Evaluation transfers the value and ordered direct reads |
| SsrViewId | u32 | Snapshot allocator |
| SsrNode | checked tree handle | Reader borrows from snapshot |
| DevStyleSnapshot | CeDevStyleSnapshot | Snapshot owns tree, sites, frames, tokens, modes, collections, journal, evaluation and bidirectional maps |
| Builder, DevSlotLink | ce_snapshot_build_* | Unpublished traversal stack, frame chain, caller links and style commands |
| DevFrame, EvalState, DevScope | CeDevFrame, CeEvalState, CeDevScope, CeEvaluation in CeSnapshotMount | Snapshot owns lexical values and root cache. One evaluation owns temporary code and reads |
| ChildItem, PkFind | ce_snapshot_index_* | Plan owns stable adjacency and field/key descriptors |
| static_resources, viewport_record, row_keys_for | ce_snapshot_* | Snapshot owns resource rows and canonical keys |

## Public functions

| Rust owner | Rust method | K function | State owner |
| --- | --- | --- | --- |
| `CoreEngine` | `dispatch_node_event` | `ce_dispatch_node_event` | Session and event log |
| `CoreEngine` | `dispatch_test_id_event` | `ce_dispatch_test_id_event` | Session and event log |
| `CoreEngine` | `dispatch_node_event_args` | `ce_dispatch_node_event_args` | Session and event log |
| `CoreEngine` | `drain_session_commands` | `ce_drain_session_commands` | Session and event log |
| `CoreEngine` | `host_navigate_go` | `ce_host_navigate_go` | Session and event log |
| `CoreEngine` | `host_navigate_back` | `ce_host_navigate_back` | Session and event log |
| `CoreEngine` | `set_committed_router` | `ce_set_committed_router` | Session and event log |
| `CoreEngine` | `committed_router` | `ce_committed_router` | Session and event log |
| `CoreEngine` | `defer_due_mutation` | `ce_defer_due_mutation` | Session and event log |
| `CoreEngine` | `queue_stall_basis` | `ce_queue_stall_basis` | Session and event log |
| `CoreEngine` | `land_due_now` | `ce_land_due_now` | Session and event log |
| `CoreEngine` | `deliver_unlanded` | `ce_deliver_unlanded` | Session and event log |
| `CoreEngine` | `resource_args_by_name` | `ce_resource_args_by_name` | Session and event log |
| `PlanIndex` | `new` | `ce_plan_index_new` | Shared plan |
| `crate` | `project_static_snapshot_at` | `ce_project_static_snapshot_at` | New snapshot |
| `crate` | `project_static_snapshot_indexed` | `ce_project_static_snapshot_indexed` | New snapshot |
| `crate` | `project_static_snapshot` | `ce_project_static_snapshot` | New snapshot |
| `DevStyleSnapshot` | `plan` | `ce_dev_style_snapshot_plan` | Borrowed snapshot |
| `DevStyleSnapshot` | `viewport_dark` | `ce_dev_style_snapshot_viewport_dark` | Borrowed snapshot |
| `DevStyleSnapshot` | `tree` | `ce_dev_style_snapshot_tree` | Borrowed snapshot |
| `DevStyleSnapshot` | `tree_mut` | `ce_dev_style_snapshot_tree_mut` | Borrowed snapshot |
| `DevStyleSnapshot` | `roots` | `ce_dev_style_snapshot_roots` | Borrowed snapshot |
| `DevStyleSnapshot` | `view_node` | `ce_dev_style_snapshot_view_node` | Borrowed snapshot |
| `DevStyleSnapshot` | `select_chosen` | `ce_dev_style_snapshot_select_chosen` | Borrowed snapshot |
| `DevStyleSnapshot` | `find_views_by_test_id` | `ce_dev_style_snapshot_find_views_by_test_id` | Borrowed snapshot |
| `DevStyleSnapshot` | `head` | `ce_dev_style_snapshot_head` | Borrowed snapshot |
| `DevStyleSnapshot` | `inactive` | `ce_dev_style_snapshot_inactive` | Borrowed snapshot |
| `DevStyleSnapshot` | `view_site` | `ce_dev_style_snapshot_view_site` | Borrowed snapshot |
| `DevStyleSnapshot` | `view_site_path` | `ce_dev_style_snapshot_view_site_path` | Borrowed snapshot |
| `DevStyleSnapshot` | `view_sites_all` | `ce_dev_style_snapshot_view_sites_all` | Borrowed snapshot |
| `DevStyleSnapshot` | `collection` | `ce_dev_style_snapshot_collection` | Borrowed snapshot |
| `DevStyleSnapshot` | `node` | `ce_dev_style_snapshot_node` | Borrowed snapshot |
| `DevStyleSnapshot` | `map_back` | `ce_dev_style_snapshot_map_back` | Borrowed snapshot |
| `DevStyleSnapshot` | `site_of` | `ce_dev_style_snapshot_site_of` | Borrowed snapshot |
| `DevStyleSnapshot` | `sites_all` | `ce_dev_style_snapshot_sites_all` | Borrowed snapshot |
| `DevStyleSnapshot` | `row_token` | `ce_dev_style_snapshot_row_token` | Borrowed snapshot |
| `DevStyleSnapshot` | `view_row_token` | `ce_dev_style_snapshot_view_row_token` | Borrowed snapshot |
| `DevStyleSnapshot` | `node_tokens` | `ce_dev_style_snapshot_node_tokens` | Borrowed snapshot |
| `DevStyleSnapshot` | `tuple_at` | `ce_dev_style_snapshot_tuple_at` | Borrowed snapshot |
| `DevStyleSnapshot` | `view_tuple_at` | `ce_dev_style_snapshot_view_tuple_at` | Borrowed snapshot |
| `DevStyleSnapshot` | `modes` | `ce_dev_style_snapshot_modes` | Borrowed snapshot |
| `DevStyleSnapshot` | `modes_of_view` | `ce_dev_style_snapshot_modes_of_view` | Borrowed snapshot |
| `DevStyleSnapshot` | `active_regions` | `ce_dev_style_snapshot_active_regions` | Borrowed snapshot |
| `DevStyleSnapshot` | `journal` | `ce_dev_style_snapshot_journal` | Borrowed snapshot |
| `DevStyleSnapshot` | `slot` | `ce_dev_style_snapshot_slot` | Borrowed snapshot |
| `DevStyleSnapshot` | `derive` | `ce_dev_style_snapshot_derive` | Borrowed snapshot |
| `DevStyleSnapshot` | `resource` | `ce_dev_style_snapshot_resource` | Borrowed snapshot |
| `DevStyleSnapshot` | `resource_is_placeholder` | `ce_dev_style_snapshot_resource_is_placeholder` | Borrowed snapshot |
| `DevStyleSnapshot` | `route_top_value` | `ce_dev_style_snapshot_route_top_value` | Borrowed snapshot |
| `DevStyleSnapshot` | `route_matches` | `ce_dev_style_snapshot_route_matches` | Borrowed snapshot |
| `DevStyleSnapshot` | `visit_location` | `ce_dev_style_snapshot_visit_location` | Borrowed snapshot |
| `DevStyleSnapshot` | `location_beneath` | `ce_dev_style_snapshot_location_beneath` | Borrowed snapshot |
| `DevStyleSnapshot` | `eval_root` | `ce_dev_style_snapshot_eval_root` | Borrowed snapshot |
| `DevStyleSnapshot` | `eval_root_tracking` | `ce_dev_style_snapshot_eval_root_tracking` | Borrowed snapshot |
| `DevStyleSnapshot` | `eval_at` | `ce_dev_style_snapshot_eval_at` | Borrowed snapshot |
| `DevStyleSnapshot` | `eval_at_view` | `ce_dev_style_snapshot_eval_at_view` | Borrowed snapshot |
| `DevStyleSnapshot` | `find_by_test_id` | `ce_dev_style_snapshot_find_by_test_id` | Borrowed snapshot |
| `DevStyleSnapshot` | `handlers_of_view` | `ce_dev_style_snapshot_handlers_of_view` | Borrowed snapshot |
| `CoreEngine` | `style_snapshot` | `ce_style_snapshot` | Session and event log |

## Measurement plan

Run ./check.sh from a sourced environment. Use ./check.sh bench for the
child-order workload. Compare stable adjacency of the same admitted children,
including ties and empty parents. Alternate optimized implementations, check
the output on every pair and record raw nanoseconds and temporary bytes.
A timing here does not decide production adoption.

## Current implementation

The table above maps the intended interface. Only the operations below
exist in this group. A target name alone does not imply the entire method
is available. [coverage.csv](coverage.csv) records the five source rows.
No separate Rust test file belongs to this assignment.

| Source | K ownership | Still outside K |
| --- | --- | --- |
| helpers.rs | Parses the whole address, strips row decorations, formats all key types, validates initial values, constructs typed defaults and viewport records, resolves prior-resource links and produces placeholder flags. | Adapter projects the first tagged scalar and admitted plan columns, loans capacity and reifies returned bytes as Rust values. |
| index.rs | Orders children, chooses first Each, groups scoped initializers, computes constant closure, selects programs, lowers cached and uncached steps, reports decoder errors and builds lazy two-word directories, symbol pools and first-match indexes. | The bridge projects plan columns and loans backing storage. It reifies typed children, Values and Rc arrays using the evaluator's handler table. |
| builder.rs | Traverses node, region, use and slot edges, selects arms, shares frame links, builds view-parent paths, caps cold collections, formats fallback keys, retains slot callers, batches operation handles, schedules mode and binding passes and chooses token, reset and animation effects. | All seven evaluation sites use the snapshot K job protocol. The bridge still executes Step callbacks, converts properties, installs themes, records names during binding, resolves keyframes and emits typed style operations. Direct traversal replay consumes observed subjects. |
| harness.rs | Chooses session requests, errors, clock and dispatch sequencing, navigation causes, routing and window requests, landing eligibility, stalls, opened handle order, writes and journal sequencing. | Rust lends handles, converts typed errors and invokes the other owners' Session, routing, delivery, journal and window operations. A journal request uses the actual events and writes returned by those owners. |
| mod.rs | Chooses static and committed slot values, pairs views by site and lexical keys, projects paths, reads frames, selects derive caches, filters tracked reads, decodes modes, searches visits and resolves live resource flags, tracked resource opcodes, mutation reads and authored names. | Rust retains the tree, live scope execution, session, route library, projection assembly and style accessors. eval_at in K resolves a frame handle only. Static inputs include results of initialization and route launch. |

The native differential also links the generated host interface directly.
It replays the harvested scope queries and tree walks through the owner
and rejects skipped and replaced binding and operation handles.

The snapshot imports the shared evaluation and scope_cache providers.
Each plan retains a K table of constant handles. Each snapshot keeps
its own K root cache, slots, resource cells, sparse tails, mutation
state and clock. A call owns temporary program handles and uses a
separate table for speculative key steps. The K job selects the next
request, switches back to the caller on a miss, and returns a value
or error handle. Nested derive reads bypass the outer K read stream.
Rust supplies the external evaluator and typed arguments to requests.

The native adapter creates a CeSnapshotMount session for each live or static
snapshot. Its K arenas retain the frame chain and binding payload handles,
views, tuples, token spans, collection rows, active regions, journal and
node pairs. Public borrowed collections are converted once from these
tables. Leaf references preserve sibling identity without copying a
chain. The owner uses the generated native host API. The scratch join
contains the shared providers once. The two partial rows still require
typed Value and Code storage, exact-core-eval execution and style providers. The
kernel style README lists the intended entry points. The [theme probe](repro/builder.lsrk)
needs the token reads made while applying a typed binding. That affects
builder.rs lines 313–395 (83/488, 17.0%). The [tree probe](repro/snapshot.lsrk)
needs computed node access after typed patch application. The shared CLI batch supplies topology and action destinations.
The computed row provides direction and font size. Snapshot readers also
need node properties, children, selection and theme read order. That affects
mod.rs lines 617–671, 700–705, 916–923, 1100–1104, 1134–1152,
1191–1193 and 1289–1293 (101/1,353, 7.5%). These spans include some
ported decisions. The percentages describe dependency exposure only.

The index uses one temporary arena for suspended derive frames and
bounded loans for caller storage. Program interning requires six
zeroed directory words per possible unique slice. Dense entries
occupy the first four words per slice, followed by the hash index. Directory offsets index records, step and
frame IDs start at one, and zero is absent for optional handles. Return
values are meaningful only after the operation succeeds. A failed candidate
can be dropped or rebuilt with additional space. An acknowledged batch
retains its consumed prefix. See [research.md](research.md) for limits,
[NOTES.md](NOTES.md) for integration and [evidence.json](evidence.json)
for the exact commands and pins.

## Reproduction

Source the lane environment or provide LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE at the recorded pins.
The driver reads the compiler commit from `$LASER --version` and records
`rustc --version` at run time. It uses Cargo offline with the lockfile. It needs Node, Clang and a wasm linker. When
Clang cannot find its versioned wasm-ld the driver uses the toolchain's
rust-lld in scratch. The optional CE_SNAPSHOT_ABI environment variable
selects a separate output directory when comparing compiler pins. No generated bindings belong in source control.

| Command | Result |
| --- | --- |
| `./check.sh` | Rebuilds K, replays all vectors, seeds targeted faults, reharvests Rust, writes evidence, installs the adapter in scratch and runs the dependent and engine tests. Every failing suite keeps its exit and diagnostic in rung 3. The comparison gate accepts the same failures on stock and rejects a changed diagnostic or failing test set. Rung 3 requires all suites to pass. |
| `./check.sh differential` | Runs the checks through rung 2 and rewrites evidence for just those rungs. |
| `./check.sh k` | Verifies and builds the eight parts and the joined implementation without reading Rust. |
| `./check.sh replay` | Adds three-arm and wasm replays plus the targeted fault campaign without Rust. |
| `./check.sh mutate index code` | Name only the changed parts. Runs 40 faults each with Wasm first, native tests on survivors and at most two jobs. Review the results in $CARGO_TARGET_DIR/snapshot and copy mutation-results.tsv and mutation-inputs.json together into oracle/. |
| `./check.sh generated` | Uses the current native archives and stock Rust to run the seeded reader comparisons and growth checks. Run `./check.sh k` first. |
| `./check.sh harvest` | Replaces the committed vectors from the pinned stock engine. Normal checks compare them byte for byte. |
| `./check.sh bench` | Prints ten raw optimized paired timings and the writable storage sizes. |

[Audit results](AUDIT-RESPONSE.md) describe the per-entry seeded generator,
stress checks and the original skip controls. The current driver also checks each exported operation and owner
method separately in scratch. It uses the same fixed replays and returns
early from one entry per instance. The native adapter comparison covers
evaluation, visits, list limits and bindings against stock fixtures.
For each method marked with compare_k!, the comparison requires the
specified generated binding to report a successful call during that
method. Each control substitutes the known stock answer and verifies
that the missing K call is detected. These hooks live only in the
scratch comparison program. The automatic mutation campaign
is recorded in
[oracle/mutation-results.tsv](oracle/mutation-results.tsv). The driver
compares packed integers, UTF-8 and wire values byte for byte. Numeric
results that can be NaN use class equality, with the row-key conversion
comparing the canonical string NaN. No operation here returns an
arithmetic NaN payload. Serialized inputs and operands retain every bit
including the sign of zero. Row-key formatting intentionally maps
negative zero to 0, as in the Rust helper.

The eight implementation files total 1,898 K lines. This excludes
vendor/ and 285 lines selected from it in support/. The Rust oracle
and benchmark use 2,343 lines including 73 for the benchmark. The
adapter adds 1,437 Rust and 676 Python lines. The remaining oracle
scaffolding uses 697 Python, 20 shell, 40 JavaScript and 1,305 K test
lines. The launcher is 25 shell lines. Generated code and vector data
are excluded from the source counts.
