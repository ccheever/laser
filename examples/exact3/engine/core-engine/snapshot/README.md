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
| DevFrame, EvalState, DevScope | ce_snapshot_scope_* | Snapshot owns lexical values and root cache. One evaluation owns temporary code and reads |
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
