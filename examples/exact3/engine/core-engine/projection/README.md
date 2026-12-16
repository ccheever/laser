# Core engine projection

[PLAN](../PLAN.md) fixes the shared descriptors and the lifetime of each
reader epoch. This table specifies the target interface. See coverage.csv
for implemented subsets. Names in parentheses denote Rust fields or methods
which share the preceding owner's lifetime.

| Rust item | K interface | Writer and release |
| --- | --- | --- |
| Sites (authored, clips, repeated, columns, native, presentation, roots, plan, flags, stacking_written, unsupported_colours), new | CeSites, ce_sites_new | Projection retains the plan and declaration cache through close |
| Defects, refuse_after_row, rebuild_siblings, copy_stacking, repeated_reads | test_ce_projection_* | Test driver injects faults and counts reads |
| side, insert, UNNAMED_CONTROL | ce_projection_insert, CE_PROJECTION_UNNAMED_CONTROL | Candidate owns each table key and text |
| Sites.control, pressed, button_caption, image_paint, site | ce_projection_control, ce_projection_pressed, ce_projection_caption, ce_projection_image_paint, ce_projection_site | Read the mounted site and its parent under one epoch |
| Sites.project, Projection, as_ref | ce_project, CeProjection, ce_project_tables | Candidate holds numbers, items, keyed, stacking, navigation and dialogs until transfer or refusal |
| keeps_stacking, structure_keeps_stacking, update_stacking_inputs | ce_projection_keeps, ce_projection_structure_keeps, ce_projection_update_inputs | Projection owns retained inputs, paint computes order |
| update, update_in_place, Staged, drop_last_row, install | ce_projection_update, ce_stage, CeStaged, test_ce_projection_drop, ce_projection_install | Stage holds changed items, dialog updates, sides and removals until commit |
| extent, is_split_placeholder, navigates, Keyed | fields group exports | Re-export from helpers, fields owns the index |
| Built, change, native_change, retain_native_rows, stage_menus, install | CeProjectionBuilt, ce_projection_change, ce_projection_native_change, ce_projection_retain, ce_projection_menus, ce_projection_apply | Structural candidate owns runs, held index, fresh rows and staged numbers, lends the native tables once |
| with_text_ancestors, structure | ce_projection_ancestors, ce_projection_structure | Candidate owns expanded edits and temporary order |
| entry_back_guarded, apply_back_guards | ce_projection_guard, ce_projection_guards | Projection updates entry flags on borrowed routing rows |
| ImageNodeRow, VectorNodeRow | CeImageNodeRow, CeVectorNodeRow | Snapshot owns source and palette handles, colour words and optional tint |
| CoreEngine.webview_policy, webview_grant, webview_size_for_source, webview_size | ce_webview_policy, ce_webview_grant, ce_webview_size_for_source, ce_webview_size | Reader grants immutable source, live session takes accepted measurements |
| has_image_nodes, project_tables, project_companion_snapshot, image_and_vector_rows | ce_has_image_nodes, ce_project_tables, ce_project_companion_snapshot, ce_image_and_vector_rows | Snapshot retains a private number map, tables, side rows and list IDs |
| retire_image_sizes, image_sizes, image_sizes_for_scene, image_sizes_raw | ce_retire_image_sizes, ce_image_sizes, ce_image_sizes_for_scene, ce_image_sizes_raw | Engine retains intrinsics by node and generation. Apply only after a successful batch, record its first change once |
| node_generation, image_scroll_visible, image_scroll | ce_node_generation, ce_image_scroll_visible, ce_image_scroll | Borrow live mounts, send observed scroll and writes to the record owner |

Run `./check.sh` with the port environment and RUST_TREE pointing at the
pinned workspace. `./check.sh bench` will compare the weighted child order
and reversed update lists with allocation included, using paired elapsed
nanoseconds and peak resident memory. No shipping performance claim.

## Implemented boundary

The table above is the interface plan. The three sources are partial.
The public entry points actually called in the scratch bridge are
described here. No private shared-record definition is copied.

| File | K owns | Supplied by the live Rust engine |
| --- | --- | --- |
| publication.lsrk, walk.lsrk, candidate.lsrk | ce_sites_new selects features and ordered roots. ce_project builds the inverse index, pending stack and outlet state. ce_projection_entries fills visits. ce_stage checks mounted rows. ce_projection_site, ce_projection_flags, ce_projection_columns, ce_projection_state, ce_projection_menu, ce_projection_row and ce_projection_image_paint select row facts. ce_projection_stage_edits compares and stages complete changed nodes in stable order. ce_projection_command writes menu bytes. | Plan decoding, control and parent lookup, number registration, text and side tables, payload construction, native extraction, typed installation, fault injection |
| ledger.lsrk, visits.lsrk | CeProjectionEpoch retains the loans and child span pages. The routes index maintains CeRoutesVisit and inspector controls. ce_projection_visits reads the URL spans, matches navigation keys and emits bindings. ce_projection_install validates positions and sequences the four payload kinds. | Scene encoding, route stack inputs, storage for typed scene tables, rows, numbers, dialog entries and keys |
| built.lsrk | ce_projection_bind_built uses the shared builder to resolve keyed rows in the candidate preorder. | Mounted slot resolution, side payload movement, numbering and acknowledgement |
| media.lsrk | ce_projection_media_batch validates the current token and child ranges around the reader loan. | The live ReaderProjection and CoreSession layout transaction |
| companion.lsrk | ce_projection_tint resolves pairs, roles and current ink. ce_projection_keeps, ce_projection_structure_keeps and ce_projection_update_inputs decide retention, neutral creation and when to detach the shared table. | Paint values, the typed retained table, copy on write, opaque palette and vector payloads |
| order.lsrk, structure.lsrk, gaps.lsrk | ce_projection_stays selects the weighted subsequence. ce_projection_structure trims common ends. ce_projection_splice, ce_projection_index and ce_projection_holder build and search the held ranges. ce_projection_change orders edits. ce_projection_spans and ce_projection_apply validate and plan repair ranges. ce_projection_ancestors, ce_projection_guard and ce_projection_guards filter ancestors and navigation guards. ce_projection_gaps indexes children, weighs changes and emits cuts. ce_projection_schedule and ce_projection_retire_order sort numbering events and retirements. | Resolve cut boundaries to mounted rows, number new mounts, assemble native changes and menu deltas, apply changes to typed containers, transfer ownership to the publisher |
| image_sizes.lsrk, intrinsics.lsrk, walk.lsrk | The WebView entry points decide target, authorization, source and dimensions. All three image batch entry points decide refusal, stale skips and ordered edits. CeProjectionSizes owns the persistent sorted dimension arena, accepts staged edits, and compacts on snapshot or delta. ce_projection_intrinsic shares its typed operations for bounded pages. ce_retire_image_sizes, ce_node_generation, ce_image_scroll_visible and ce_image_scroll check retirement and events. ce_project_tables, ce_project_companion_snapshot, ce_has_image_nodes and ce_image_and_vector_rows select snapshot work and media. | Resolve reader sources, commit layout updates, build typed tables and list IDs, append events and notify status |

The reader lends dense six-word rows. Child IDs pair generation in the
high word with slot in the low word. Each row can be visited once. The
bridge retains each original row until the ordered walk consumes it.
An image batch uses a seven-word header and sixteen-word entries. Text
uses checked spans into the call's pool. The consumer discards tentative
edits on refusal. Each scratch engine holds a dimension session and a projection session. The live Rust
CoreSession must accept the entire layout change before the K owner
commits the index. The binding borrows the generated session briefly
for reads. The arena never leaves the K owner.

The lead owns the records in ../types.lsrk and the operations in
../shared/epochs.lsrk and ../shared/visit_store.lsrk. oracle/providers.py
reads those files in place. Its scratch join uses the lead's constructor
from state/state.lsrk and the routing and visit operations from routes.
The native ledger has a separate symbol prefix. In the joined graph
the lead supplies each shared declaration and route operation once.

## Reproduction

Use the environment described in PORTING.md. Set LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR, CARGO_TARGET_DIR, LASER_PIN, EXACT3_PIN, RUSTUP_TOOLCHAIN
and RUST_TREE. The harness builds under CARGO_TARGET_DIR/ce-projection.
Use a separate output directory per concurrent invocation.

* `./check.sh` regenerates the reference traces in a private copy, requires
  byte equality with the vectors, builds with Lean, runs the K suites,
  exercises the adapted engine and dependent, and writes evidence.json.
  `./check.sh --serial` defers Cargo until after K replay to bound load.
  Stock and adapted whole-package runs must have the same failure set.
  At this pin both stop compiling contract on the same missing field.
  This comparison can pass while the package itself remains blocked.
* `./check.sh k` runs the same K checks using the committed vectors and
  generated bindings without reading a Rust source tree. It omits Rust
  comparisons and does not write full evidence. `./check.sh quick walk`
  runs one suite with laser test.
* `./oracle/sweep.sh order structure walk publication companion image_sizes intrinsics candidate gaps ledger visits built media`
  samples kmutate on the Wasm replay. Inspect the TSV under
  CARGO_TARGET_DIR/ce-projection/sweep. A timeout is inconclusive.
* `./check.sh samples` verifies the saved Wasm samples against the K file,
  generated replay cases, committed input vectors, vendor files, mode and
  original compiler pin. It never replaces an execution of the main check.
* `./check.sh bench` prints paired timings and peak process RSS.

## Audit comparisons

The export test is compiled in the private package. It reads the pin's
plan and scene constants, computes independent Rust expectations and
compares the K return value and relevant output buffers. See
oracle/exports.rs and AUDIT-RESPONSE.md for the distinction between
these component references and the harvested engine results.
The per-entry controls discover binding calls in the installed adapter
and require the set in oracle/adapter-entries.txt. Each trial returns
the Rust scalar at one binding in place of the foreign call. The test
requires that the generated binding actually called that K function.
The nine engine-level controls separately exercise the Rust call sites.

Node equality uses Rust f32 semantics. Zeroes of either sign compare
equal and every NaN compares unequal, including a signalling NaN.
The frame fields and dimensions that cross the ABI are copied bit
patterns, so their bits must survive unchanged. There is no computed
NaN payload in this API. A computed NaN would be compared by class.

The benchmark reports the 2,048-child order run and reversed updates
at 20,000, 40,000, 65,536 and 80,000 rows. The last size is a synthetic
stress input above the engine slot limit. The change planner sorts
held keys with a heap and streams the merge with fresh runs.
