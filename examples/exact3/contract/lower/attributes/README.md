# Attribute lowering

The table gives the group interface and allocation boundary. See coverage.csv
for which operations actually exist. Names in the K column omit cl_. A
synchronous call borrows one checked generation. The caller retains text,
syntax occurrences, spans, type and Plan IDs until return. Attribute indices
always refer to the supplied sequence, including repeated names. The job
discards unpublished results on failure and retries capacity with fresh
storage. No pointers survive return.

| Rust in contract/lower/src | K | State owner |
|---|---|---|
| attrs::compile_positional_prop | compile_positional_prop | Expression assembler, attribute conversion and builder code |
| Lowerer::attr | attrs | Attribute dispatch and ordered explicit binding rows, job owns surface and font handles |
| attrs::check_owner_clearance, check_layout_pan | check_owner_clearance, check_layout_pan | First conflicting attribute and source occurrence |
| handlers::unheard_toggle, Lowerer::handler | unheard_toggle, handlers | Handler validation and argument order, job lends action and signature tables |
| tables::tag, is_div | tables_tag, tables_is_div | Static tag descriptors and wrapper classification |
| tables::check, implied_bodies | tables, tables_implied_bodies | Content errors and synthetic body ranges, caller retains child trees |
| scroll_bounds::check, stacks, insets_bound, shrinking_scroll, bounded_column | scroll_bounds, scroll_bounds_stacks, scroll_bounds_insets_bound, scroll_bounds_shrinking_scroll, scroll_bounds_bounded_column | Per-element fold and parent flags, values supplies numeric and flex semantics |
| routes::DeclaredRoutesMeta {slot, back, scrolls}, from_file, scroll_expr | ClDeclaredRoutesMeta, routes_from_file, routes_scroll_expr | Job owns slot, back and ordered scroll expression handles |
| routes::top_id_expr, entry_id_expr, is_stack_list, route_arm_match | top_id_expr, entry_id_expr, is_stack_list, route_arm_match | Synthetic syntax and route arm recognition |
| Lowerer::declare_routes, compile_route_guards, compile_path | declare_routes, compile_route_guards, compile_path | Ordered route metadata, deduplication and path instructions in private builder |
| routes::NavPlace {Outside, RootChild, TabbedRootChild, PanelChild, InRoot, InRoute} | ClNavPlace | Element stack owns path, tab links and primary id |
| routes::split_placeholder, matches_id | split_placeholder, matches_id | First index and closed choice fold |
| NavPlace::unnamed, grouped_page, sheet_page, primary_scroll, is_route, enter | routes_unnamed, routes_grouped_page, routes_sheet_page, routes_primary_scroll, routes_is_route, routes_enter | Implied rows, navigation transitions and refusal, elements restores ancestor state |
| match_view::MatchSubject {Resource, Mutation, TaggedEnum, StringEnum}, classify_subject | ClMatchSubject, classify_subject | Subject kind and payload in checked scope |
| match_view::ArmBindingSource {Subject, MutationOk, ResourceFailure, MutationFailure, EnumField}, resolve_arm_bindings | ClArmBindingSource, resolve_arm_bindings | Ordered bindings and field operands |
| match_view::emit_pattern_cond, emit_guarded_unwrap, emit_arm_binding_value | emit_pattern_cond, emit_guarded_unwrap, emit_arm_binding_value | Per-body labels and assembly requests |
| Lowerer::push_unsettled_derive, lower_match_arms | push_unsettled_derive, match_view | Builder owns derives, sites and arm scopes |
| Lowerer::lower_let_node, lower_with_style_node, with_style_defaults | lower_let_node, lower_with_style_node, with_style_defaults | Lexical frame stack, shadowing and inherited row selection |

Run `bash check.sh` with the environment in PORTING.md and RUST_TREE
set to the pinned workspace. The benchmark workload is repeated table
wrapper classification over the same mixed names. Report raw paired
elapsed times and memory with both builds optimized.
