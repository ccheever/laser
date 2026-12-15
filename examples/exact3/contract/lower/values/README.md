# Contract lowering · values

The table defines the target interface. [Coverage](coverage.csv) records
which calls are implemented. Join the production files in sources.txt
order after the [lead prefix](../PLAN.md). Run `bash check.sh` with
LASER, LASER_LEAN_CHECK, K_PIN, EXACT3_PIN, RUST_TREE, LASER_CACHE_DIR
and CARGO_TARGET_DIR exported. Use `bash check.sh bench` for paired samples.

| Rust module and items | K interface | State owner |
|---|---|---|
| values · split_width, glass_group, numeric_literal | cl_values_split_width, cl_values_glass_group, cl_values_numeric_literal | K selects result kinds and replacement bytes. The job owns the expression store. |
| describe, four_sided, scheme_colours, scheme_colour | cl_values_describe, cl_values_four_sided, cl_values_scheme_colours, cl_values_scheme_colour | K selects schema rows, reason and pair order. |
| check_position_area, check_paragraph_dirs | cl_values_check_position_area, cl_values_check_paragraph_dirs | K selects the first failing attribute ordinal. |
| Lowerer::check_style, check_style_value, check_prop_value | cl_values_check, cl_values_check_style_value, cl_values_check_prop_value | K owns visit order and refusal. Types, fonts, design and kernel responses belong to their producer generation. |
| aria_words, aria_takes_bool, aria_bool_literal, bool_words | cl_values_aria_words, cl_values_aria_takes_bool, cl_values_aria_bool_literal, cl_values_bool_words | K owns literal admission and static vocabulary. |
| flex_component, flex_longhands, flex_bounds, flex_basis_bounds | cl_values_flex_component, cl_values_flex_longhands, cl_values_flex_bounds, cl_values_flex_basis_bounds | K owns factor parsing and the basis range. |
| prop_syntax · PropSyntax, prop_syntax | ClPropSyntax, cl_values_prop_syntax | K owns syntax precedence, words and diagnostics. |
| style_syntax · StyleSyntax, style_syntax, row_syntax, grid_tokens, Lowerer::check_gap_results | ClStyleSyntax, cl_values_style_syntax, cl_values_row_syntax, cl_values_grid_tokens, cl_values_check_gap_results | K selects grammar, substitutions and validation order. The job lends theme and function rows. |
| edits · RoleEdit, role_hint, shifted, lead, clause, value_edit | ClRoleEdit, cl_edits_role_hint, cl_edits_shifted, cl_edits_lead, cl_edits_clause, cl_edits | K owns word selection, replacement range and text. |
| box_transform · lower | cl_box_transform | K owns function order, factors, choice folding and row insertion. |
| containment · check_content_visibility, check_contain_intrinsic_height_leaf, contain_intrinsic_height_wire | cl_containment_visibility, cl_containment_leaf, cl_containment | K owns keyword, pixel and rewrite decisions. |
| overflow · Overflow, of, may_scroll, scrolls_y, may_scroll_y | ClOverflow, cl_overflow, cl_overflow_may_scroll, cl_overflow_scrolls_y, cl_overflow_may_scroll_y | K owns ordered pairs and uncertainty. The caller keeps the borrowed text alive through the final query. |
| contain · CONTAINS_ABSOLUTE, contains_absolute, positioned | CL_VALUES_CONTAINS_ABSOLUTE, cl_values_contains_absolute, cl_values_positioned | K owns containing block and implicit position decisions. |
| metrics · grouped, names, refuse_authored | cl_values_grouped, cl_values_names, cl_values_refuse_authored | K owns spelling, metric lookup and the authored guard. |
| values/tests · record_string_arm_visit | cl_values_computed_string_arm visit count | The test harness observes per-call scratch. |

Synchronous projections use u32 ordinals and byte ranges into checked UTF-8.
The job owns input storage, output capacity, original spans and release.
K borrows disjoint buffers for a call, publishes only a successful prefix
and leaves failed scratch to be discarded. CL_NONE denotes absence where
specified. No pointer or loan escapes. The reference and shipping pipeline
remain Rust. Oracle and adapter lines count only as scaffolding.
