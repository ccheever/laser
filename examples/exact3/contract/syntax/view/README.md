# View group

This group owns the nine parser modules below. They expose no crate-public items.
The table includes all parent-visible entries. Sibling productions keep their
own parser state and results. The planned integration boundary is a synchronous
request for a child production, allowing a caller to drive recursive grammar
without recursive K calls. A view production borrows published tokens and UTF-8
text, edits CsParser and stages rows and ordered children in caller loans.
The document owns completed declarations, names, extents and CST intervals.
Only cursor publishes a partial file. On refusal keep token progress and the
error location. Cancel discards scratch and a retry starts with fresh lengths.

| Rust module | Rust entry | K entry | K state or decision |
| --- | --- | --- | --- |
| anatomy | `parts_section` | `cs_p_parts_section` | Part names, groups and first definition |
| color_profile | `color_profile` | `cs_p_color_profile` | Dashed name and profile publication |
| decorations | `decoration` | `cs_p_decoration` | Literal rows and style declaration |
| decorations | `atom` | `cs_p_atom` | Literal rows and style declaration |
| keyframes | `keyframes_decl` | `cs_p_keyframes_decl` | Ordered selectors and constant attributes |
| parts | `at_part` | `cs_p_at_part` | Part names, state restrictions and attribute merge |
| parts | `part` | `cs_p_part` | Part names, state restrictions and attribute merge |
| parts | `part_in_state` | `cs_p_part_in_state` | Part names, state restrictions and attribute merge |
| states | `at_state` | `cs_p_at_state` | State validation and attribute merge |
| states | `state_part` | `cs_p_state_part` | State validation and attribute merge |
| theme | `theme` | `cs_p_theme` | Entry order and uniqueness |
| view | `record_extent` | `cs_p_record_extent` | View order, nesting, extent and heading rewrite |
| view | `view_block` | `cs_p_view_block` | View order, nesting, extent and heading rewrite |
| view | `view_rest` | `cs_p_view_rest` | View order, nesting, extent and heading rewrite |
| view | `node_if` | `cs_p_node_if` | View order, nesting, extent and heading rewrite |
| view | `node_for` | `cs_p_node_for` | View order, nesting, extent and heading rewrite |
| view | `node_match` | `cs_p_node_match` | View order, nesting, extent and heading rewrite |
| view | `case_end` | `cs_p_case_end` | View order, nesting, extent and heading rewrite |
| view | `node_use` | `cs_p_node_use` | View order, nesting, extent and heading rewrite |
| view | `node_element` | `cs_p_node_element` | View order, nesting, extent and heading rewrite |
| view | `heading_tag` | `cs_p_heading_tag` | View order, nesting, extent and heading rewrite |
| vnext_decls | `parse_fragment_member` | `cs_p_parse_fragment_member` | Declaration payloads, bindings and side tables |
| vnext_decls | `parse_chrome_member` | `cs_p_parse_chrome_member` | Declaration payloads, bindings and side tables |
| vnext_decls | `parse_query_member` | `cs_p_parse_query_member` | Declaration payloads, bindings and side tables |
| vnext_decls | `parse_grouped_use_names` | `cs_p_parse_grouped_use_names` | Declaration payloads, bindings and side tables |
| vnext_decls | `parse_indented_fn_body` | `cs_p_parse_indented_fn_body` | Declaration payloads, bindings and side tables |
| vnext_decls | `parse_style_vnext` | `cs_p_parse_style_vnext` | Declaration payloads, bindings and side tables |
| vnext_decls | `parse_indented_style_rows_pub` | `cs_p_parse_indented_style_rows_pub` | Declaration payloads, bindings and side tables |
| vnext_decls | `parse_api_decl` | `cs_p_parse_api_decl` | Declaration payloads, bindings and side tables |
| vnext_decls | `parse_source_target` | `cs_p_parse_source_target` | Declaration payloads, bindings and side tables |
| vnext_decls | `parse_assert_decl` | `cs_p_parse_assert_decl` | Declaration payloads, bindings and side tables |
| vnext_decls | `parse_preview_decl` | `cs_p_parse_preview_decl` | Declaration payloads, bindings and side tables |
| vnext_decls | `parse_app_decl` | `cs_p_parse_app_decl` | Declaration payloads, bindings and side tables |
| vnext_decls | `parse_data_decl` | `cs_p_parse_data_decl` | Declaration payloads, bindings and side tables |

Run `./check.sh` with the environment in PORTING.md and RUST_TREE pointing
at Exact3. The first implementation slice replays authored extents.
The benchmark compares the same trailing structural token runs on optimized
Rust and K, alternating pair order and retaining raw timings and peak RSS.
See oracle for the test projection and benchmark. No adapter in this slice.
