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
on identical permutations with allocation included, using paired elapsed
nanoseconds and peak resident memory. No shipping performance claim.
