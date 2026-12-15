# Web expressions

The group implements the expressions rows of [the web plan](../PLAN.md).
The table is the interface target. [Coverage](coverage.csv) records the implemented subset.
Run `./check.sh` with the port environment and RUST_TREE pointing at the pinned workspace.
Use `./check.sh k` for standalone replay and `./check.sh bench` for paired measurements.

| Rust surface | K surface | Owner and lifetime |
|---|---|---|
| expr::Disposition, opcode, function | WebDisposition, web_expr_disposition | K owns constant forms and refusal reasons by wire number |
| Scope including flags, command_site, component_def, enclosing_kept, with_command_args | WebScope, web_expr_scope | Caller retains plan handles and the frame table for the lexical walk |
| Scope::next, with, in_region, at_arm, owner, shift | web_expr_next, web_expr_push, web_expr_region, web_expr_arm, web_expr_owner, WebScope.shift | Scope owns ordered frames and visibility |
| Scope::slot, values, uses_route_frames, frame_region, only_item_frame, in_region_scope, row_item, item | web_expr_slot, web_expr_values, web_expr_joined, web_expr_frame, web_expr_only_item, web_expr_contains, web_expr_item | K resolves names, returns outer reads to facts |
| expr, lower, collect, collect_with_sites, CollectedError | web_expr_read, WebCollectedError | K owns operand, local, choice and callback stacks and ordered diagnostic deltas. Caller publishes results |
| finite, DeriveFacts, capture_thunk, constant, id_text, indexed, navigation_hints, any_finite_alternative | web_expr_finite, analysis and alternatives providers in lower | Lower owns finite evidence and analysis. Expression reader consumes facts |
| call_can_refuse, call_check, CallCheck, checked_concat, concat_fits, function_helper, Helper, Helpers | lower call and helper tables, WebHelpers | Lower owns helper definitions, caller merges bits |
| printer::print, conditional, primitive_arity, primitive | web_expr_print, web_expr_conditional, web_expr_arity, web_expr_primitive | Writer owns substitution cursor, output is caller scratch |
| merge_entries, unprojected_payload, resource_failure, resource_value, literal, optional_result | web_expr_merge, web_expr_payload, web_expr_literal, web_expr_optional | Reader owns entry flags, bindings and text spans |
| fold_function, event_arguments, joins_strings, check_list, ordered_instruction, can_refuse | web_expr_fold, web_expr_arguments, web_expr_join, web_expr_list, web_expr_ordered, web_expr_refuses | Eval supplies value operations. K selects guards and emission order |
| page_read, request_expr, page_budget, call | web_expr_page, web_expr_read, web_expr_budget, web_expr_call | Page scope owns budget, helpers and trap deltas |
| scripts::finite_helper, SCRIPT_START, script | web_expr_finite_helper, WEB_SCRIPT_START, web_expr_script | K assembles bytes from head, helper and encoder provider results |
| dataset::collect_dataset, collect_native_props, definitions | web_dataset_emit, web_dataset_definitions | K owns key checks, field order, omissions and object bytes |
| guarded_dataset_resources, guard_resource_turn | web_dataset_guarded, web_dataset_turn | Caller supplies plan facts. K selects and rewrites runtime |
| project_record, Scope::{Off,Live,Layout,NativeView}, live, enabled, string, group, lower_group | web_dataset_project, web_dataset_scope, web_dataset_group, web_dataset_emit | K owns stack projection and source ranges |
| Word, surface_colors, snapshot_words | WebExpressionsWord, web_dataset_colors, web_dataset_words | K owns ordered word spans until transfer |
| dataset::format::text | web_dataset_text | K unwraps one option and owns scalar formatting and NUL refusal |
| number_rows::wire | web_number_rows | K selects hook, checks uniqueness and emits retained-row helper and body |

All production items are internal to the Rust crate. Reexports stay with their defining
groups. Tests, including their public fixture helpers, stay Rust. Synchronous writers
borrow validated UTF-8 and an exclusive destination. Only a nonnegative length publishes
a prefix. See the web plan for capacity, encoding and tag errors. Private jobs release
their temporary storage on exit. No handle survives the call.
