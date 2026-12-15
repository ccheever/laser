# Core engine fields

Interface plan for the four paths in [coverage.csv](coverage.csv).
The table names the intended join points, including crate-private items.
Coverage and evidence determine which calls are available. Run
`./check.sh` with the tools and trees in PORTING.md, or add `bench`
for paired samples. The projection loans input from one committed reader
epoch. The owner supplies bounded storage, commits successful results and
discards unpublished writes on trap. Lengths are u32 and byte totals u64.

| Rust | K | State and lifetime |
|---|---|---|
| CoreEngine::journal_lines, retained_strings, carried | ce_journal_lines, ce_retained_strings, ce_carried | Session owns journal, property pool and slot generations. K resolves the numbered node before fallback and fills ordered output. |
| CoreEngine::place, windowed_children | ce_place, ce_windowed_children | K filters committed sites, parent numbers and first keys. The caller keeps the output and its text pool together. |
| button_policy, separator_role | ce_button_policy, ce_separator_role | K selects from borrowed tags, styles and product facts. |
| VideoRow { flags, src }, video_props, video_flags | ce_video_props, ce_fields_video_flags | K selects source and computes playback bits. Source bytes live in the property pool. |
| native_view_payload, parse_keyboard_event | ce_native_view_payload, ce_parse_keyboard_event | K writes payload bytes and keyboard record fields, caller owns delivery. |
| material_row, box_shadow_row | ce_material_row, ce_box_shadow_row | K resolves glass spacing, style and visible layers into candidate rows. |
| range_bounds_from_props, sanitize_range_value, form_control_row | ce_range_bounds_from_props, ce_sanitize_range_value, ce_form_control_row | K owns parsing, snapping and authored state update. |
| shortcut_prop, uses_reorder, Sites::publish_refresh | ce_shortcut_prop, ce_uses_reorder, ce_publish_refresh | Plan owns usage and handler facts. K decides presence and flags. |
| transform_row, scroll_edge_row, press_feedback_row, keyframe_anim_row | ce_transform_row, ce_scroll_edge_row, ce_press_feedback_row, ce_keyframe_anim_row | K projects paint and policy into candidate side rows and wire buffers. |
| remove_table_key, merge_sides, diff_node_sides, remove_rows | ce_remove_table_key, ce_merge_sides, ce_diff_node_sides, ce_remove_rows | K updates candidate tables and removal order. Held scene stays borrowed during diff. |
| uses_pointer, keyboard_hints, pointer_target | ce_uses_pointer, ce_keyboard_hints, ce_pointer_target | K scans usage, event and binding rows, candidate owns retained text. |
| markdown_text, markdown, target_prop, control_type_of | ce_markdown_text, ce_markdown, ce_target_prop, ce_control_type_of | K selects retained words and concatenates Markdown pieces. |
| dialog_command_of, run_dialog_command_button | ce_dialog_command_of, ce_run_dialog_command_button | K checks command and target. Session owns modal state. |
| image_edges, image_is_lazy, progress_valued_state | ce_image_edges, ce_image_is_lazy, ce_progress_valued_state | K resolves image direction, load policy and fraction. |
| Sites::repeated_site, header_flags, editor_flags | ce_repeated_site, ce_header_flags, ce_editor_flags | Projection holds declaration cache across reads. Live role and value stay with the row. |
| Keyed { backs, nodes, by_key }, holds, walked_with_key, put | ce_keyed_holds, ce_keyed_walked_with_key, ce_keyed_put | K owns node membership and key order until projection release. |
| is_split_placeholder, navigates, extent, fault, sort_removals | ce_is_split_placeholder, ce_navigates, ce_extent, ce_fault, ce_sort_removals | K computes predicates, totals and diagnostic bytes, then orders borrowed removals by schema rank and key. |
| DevelopmentSites::read, sources, node_site | ce_site_read, ce_site_sources, ce_site_node | K validates XST, indexes entries and interns paths in lookup order. Each table owns immutable bytes and mutable index until drop. |

The benchmark workload is a batch of video flag combinations. Compare
identical Boolean inputs and output checksums, alternating optimized K and
Rust first. Record elapsed nanoseconds and scratch bytes. No shipping
performance claim.
