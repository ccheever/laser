# Contract lowering transforms

This group owns the following interface under the parent PLAN.md. See
coverage.csv for current evidence. A row in the table alone earns no credit.

| Rust | K | State and publication |
|---|---|---|
| native::is_module_tag | cl_is_module_tag | Borrows one UTF-8 name synchronously. Invalid bytes cannot pass the ASCII grammar. |
| native::module_tags, module_tags_in | cl_module_tags, cl_module_tags_in | Job lends component views. K publishes occurrence IDs in walk order, retaining duplicates and spans. |
| native::names_tokens_outside_views | cl_names_tokens_outside_views | Reads design, source and view projections from one job. |
| native::tag, leftover, declared, split_declared, refused, name_the_fix | cl_native_tag, cl_native_leftover, cl_native_declared, cl_native_split_declared, cl_native_refused, cl_native_name_the_fix | K partitions attribute IDs and chooses ordered diagnostics. Caller owns the source attributes. |
| native::check_command, Lowerer::native_bindings | cl_native_check_command, cl_native_bindings | K checks target identity and repetition, orders props and stages plan edits. The builder owns completed code and handlers. |
| native_typed::DeclaredView and its extension, props, required, defaults, events | ClDeclaredView in ../types.lsrk | The job owns the five indexed fields and lends a generation for each query. |
| native_typed::EVENT_MARKER | CL_EVENT_MARKER | Immutable K bytes. |
| native_typed::declared, declarations, used_extensions, declares_prop | cl_native_typed_declared, cl_native_typed_declarations, cl_native_typed_used_extensions, cl_native_typed_declares_prop | K selects declarations and ordered extension IDs. |
| native_typed::fits, receives, names_case, Lowerer::prop_schema, view_event | cl_native_typed_fits, cl_native_typed_receives, cl_native_typed_names_case, cl_native_typed_prop_schema, cl_native_typed_view_event | K owns variance, schema walk, event marker and parameter checks. |
| a11y_merge::needs_pass, lower_a11y_merge, lower_a11y_merge_with_templates, component_template, mark_merged_view | cl_a11y_merge_needs_pass, cl_lower_a11y_merge, cl_lower_a11y_merge_with_templates, cl_a11y_merge_component_template, cl_a11y_merge_mark_merged_view | K owns bottom-up merge frames, label expressions, hide edits and errors. |
| chrome::needs_pass, lower_chrome | cl_chrome_needs_pass, cl_lower_chrome | K owns route bindings, scroller and tablist selection, edits and errors. |
| swipe_rows::expand_row_deletes, grouped, cells, unplaced, stray | cl_expand_row_deletes, cl_swipe_rows_grouped, cl_swipe_rows_cells, cl_swipe_rows_unplaced, cl_swipe_rows_stray | K owns placement, expansion, warning and attribute order. Grouped styling belongs to groups. |

The caller supplies disjoint storage and releases scratch on every return.
A capacity refusal discards unpublished writes. Retry from the original
projection with more space. A trap abandons the generation. No borrowed
pointer escapes a call. Rust test adapters live under oracle/adapter.
Run ./check.sh with the environment in ../../../PORTING.md
and ./check.sh bench for module admission on the vector corpus.
