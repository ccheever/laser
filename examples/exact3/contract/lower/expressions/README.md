# Expression and action lowering

This group follows [the crate plan](../PLAN.md). The table describes the target
interface. See [coverage](coverage.csv) for implemented portions and evidence.
All references are generation-local u32 ordinals. CL_NONE denotes absence.
The entry job owns the builder and the checked generation. Temporary views expire
on return. Each body has private assembly, patched before publication. On capacity
failure discard the unpublished body and retry with fresh storage. A trap loses
its charge. Only entry may publish the final plan.

| Rust surface | K counterpart | Owner |
|---|---|---|
| expr module, command_args | cl_expr_command_args | K orders borrowed expression IDs and holes into the caller's destination |
| LocalScope (scope, locals), FnBudget | ClLocalScope, ClFnBudget | One lowering job owns scope frames, local cursor, expansion counters and ternary cache |
| compile_or_none, compile, compile_value | cl_expr_code with optional input and motion mode | Body owns work stack, instructions, patches and local accounting |
| field_operand, members | cl_expr_field_operand, cl_expr_members | Foundation checks widths, expression pass selects the diagnostic and span |
| declare_shapes | cl_declare_shapes | K schedules declarations, builder owns type interning and stops at first error |
| emit_static_data_ref, emit_constant_value | cl_expr_static_ref, cl_expr_constant | Job owns lazy derive map, each emitter owns a value work stack |
| coerce_id, compile_format_id | cl_expr_coerce_id, cl_expr_format_id | Body selects the carrier conversion |
| enum_ty_id, emit_zero, compile_variant, compile_match | cl_expr_enum_ty_id, cl_expr_zero, cl_expr_variant, cl_expr_match | Builder owns record IDs, K owns inactive fields, arm order, local lifetime and patch sites |
| action_body, slot_named, local_write, canvas_targets | cl_stmts, cl_expressions_slot_named, cl_expressions_local_write, cl_expressions_canvas_targets | Action owns write and host-call site ordinals, block locals and patches. Job owns the effects receiver and target set |
| AssertItem (span, lhs, rhs), compile_assert_plan | ClAssertItem (same fields), cl_compile_assert_plan | Temporary evaluation job owns code, ordered errors and items. Success transfers plan and items together |
| RoutePagesItem (route_name, pattern, span, code), compile_route_pages_plan | ClRoutePagesItem (same fields), cl_compile_route_pages_plan | Same lifetime, with route and pattern references retained through evaluation |

Run ./check.sh with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR,
RUST_TREE and the pin variables set. The timing workload is command argument
ordering on the same input batch with every result consumed. Compare adjacent
optimized runs in alternating order, reporting raw samples and memory use.
