# Core plan bytecode and static queries

This group owns engine/core-plan/src/code.rs and queries.rs at the Exact3
pin. The following interface uses the frozen parent schema. A scan borrows
the admitted Plan and owns its cursor, ordered instruction output, local
depths, candidate values, derive visit set and work lists until return.
The caller lends scratch and output capacity. Only initialized output
prefixes are visible. A closed-domain scan may yield a prefix before
refusing an open slot writer. Predicates consuming those rows can stop
at any refusal. A command hit finishes the current body. No loan escapes.
The clipboard cache belongs to the admitting caller.

| Rust surface | K counterpart | State or result |
|---|---|---|
| Instruction, Scan, walk | CpInstruction, cp_scan_walk | cursor and ordered operands with optional string and function |
| Value, ExpressionError, literal | CpLiteral, cp_literal | raw bits, shape or offending opcode and charge |
| native_action_entries | cp_native_action_entries | distinct action indices in first-seen order |
| clipboard_module, clipboard_command, clipboard_writer_required | cp_clipboard_module, cp_clipboard_command, cp_clipboard_writer_required | module shape, alias resolution and reachable commands |
| ClipboardSite, admit_clipboard | CpClipboardSite, cp_admit_clipboard | package selection and lazy required flag |
| derive_order, derive_evaluation_order, resource_evaluation_order | cp_orders | ready queue, dependent joins and projected orders or cycle |
| valid_guard_flow, guard_call | cp_valid_guard_flow, cp_guard_call | depth and callback stack, selected call table |
| literal_numbers, closed_values, guarded_values, binding_values | cp_literal_numbers, cp_closed_values, cp_guarded_values, cp_binding_values | ordered outcomes and seen pairs |
| binding_literal_value, binding_closed_values | cp_binding_literal_value, cp_binding_closed_values | direct and strict domains |
| closed_words, closed_string_words, word_domain | cp_closed_words, cp_closed_string_words, cp_word_domain | text indices and exhaustion |
| optional_displays, display_toggles, local_display_guard | cp_optional_displays, cp_display_toggles, cp_local_display_guard | feature masks and local proof |
| external_slot, value_expr, offset_values, string_choice | cp_external_slot, cp_value_expr, cp_offset_values, cp_string_choice | ownership, expression span and alternatives |
| has_press_action, active_press_cue | cp_has_press_action, cp_active_press_cue | handler and style predicates |
| any_command | cp_any_command | command stream per executable body |
| root_font_command_required, dialog_commands_required, haptic_commands_required, list_seek_required | cp_command_required | command selection by kind |
| needs_dialogs, back_guards_required | cp_needs_dialogs, cp_back_guards_required | property and word scan |
| app_source_names, app_sources, has_app_sources | cp_app_source_names | ordered source indices, copied names or nonempty result |
| never_wakes | cp_never_wakes | source, action, MIDI and scheduling facts |
| surface_resource_reads | cp_surface_resource_reads | transitive visited derives and sorted resource names |

Run `RUST_TREE=/path/to/exact3 ./check.sh` with the compiler, Lean checker
and cache directories from the port environment. The interface above is
the target. See coverage.csv for implemented rows and evidence.json for
the checks run. Oracle and adapter code earn no coverage.
