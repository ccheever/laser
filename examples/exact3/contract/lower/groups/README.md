# Grouped lists and cells

This group follows [the lowering plan](../PLAN.md). All functions in the
table have the cl_ prefix. The table fixes the target interface. See
coverage.csv for the implemented subset and evidence.

| Rust path and item | K name | Ownership |
|---|---|---|
| cells::sectioned, rows | cells_sectioned, cells | K walks region edges, decides vertical layout and opt outs from expanded attributes. |
| disabled_look::free_reads, styled | disabled_look_free_reads, disabled_look_styled | K owns the lexical scope walk and compares reads in the disabled and paint expressions. |
| row_look::ROW_LOOK, look, yielded | CL_ROW_LOOK, row_look, row_look_yielded | K selects surviving attributes. The new element reuses unchanged fields of the source generation. |
| grouped::declaration_arms | grouped_declaration_arms | K inserts unique owner pairs from both declaration streams. |
| grouped::STYLES, MARK, style | CL_GROUPED_STYLES, CL_GROUPED_MARK, grouped_check | K selects the style or first refusal with source occurrence. |
| grouped::row_separator, button_context, unsheet, split | grouped_row_separator, grouped_button_context, grouped_unsheet, grouped_split | K partitions in input order, discards control marks and removes prefixes. |
| grouped::covers_viewport, list_rows, grouped_choice, side_rows, Lowerer::class_with_sides | grouped_covers_viewport, grouped_list_rows, grouped_choice, grouped_side_rows, grouped_class_with_sides | K owns defaults, branch selection and shorthand expansion. Tags and styles own row and expression services. |
| grouped::ClassRows { rows, without_inherited, cx }, expand, own | ClClassRows, grouped_expand, grouped_own | Class and context producers lend ordered responses. K selects the effective rows. |
| grouped::sections, accessory, row | grouped_sections, grouped_accessory, grouped_row | K validates section order and lays out cards and rows. |
| grouped::actions::ACTION_MARK, mark, said, action_cell, disclosure | CL_GROUPED_ACTION_MARK, grouped_mark, grouped_said, grouped_action_cell, grouped_disclosure | K chooses action, disclosure and link ink. |
| grouped::cell::lines, text_stack, standard, text_lines, one_line, stacks, column, over, Stray, stray_label | grouped_cell, grouped_text_stack, grouped_standard, grouped_text_lines, grouped_one_line, grouped_stacks, grouped_column, grouped_over, ClStray, grouped_stray_label | K owns traversal frames, label selection and column decisions. |
| grouped::inputs::Field, column_row, input_type, switch, field_kind, field_beside_label, text_field, hidden | ClField, grouped_column_row, grouped_input_type, grouped_switch, grouped_field_kind, grouped_field_beside_label, grouped_text_field, grouped_hidden | K chooses field and visibility, case folds ASCII. |
| grouped::lines::stack_of_lines, subtitle, stack_lines | grouped_stack_of_lines, grouped_subtitle, grouped_stack_lines | K chooses line margins, text defaults and subtitle structure. |
| grouped::messages::stray_message, label, text_label, folds, fold_label | grouped_stray_message, grouped_label, grouped_text_label, grouped_folds, grouped_fold_label | K chooses diagnostics, tests arm ownership and builds folded choices. |
| grouped::native::native_rows, margins_said, native_row | grouped_native_rows, grouped_margins_said, grouped_native_row | K selects native insets, widest expression and height. |
| grouped::shadow::part, mark, keeps, class_rows, is_shadow, moves_to_card, card, transition, check_animations | grouped_shadow_part, grouped_shadow_mark, grouped_shadow_keeps, grouped_shadow_class_rows, grouped_is_shadow, grouped_moves_to_card, grouped_card, grouped_transition, grouped_check_animations | K owns the split and animation policy. Keyframes lend declaration rows. |
| grouped::title::title_button, title_face | grouped_title_button, grouped_title_face | K selects title occurrence and defaults. |
| grouped::value::boxed, sized, grows | grouped_boxed, grouped_sized, grouped_grows | K decides growth, wrapper range and movement of sizing rows. |

The lowering job owns the input and output generations, including text,
source spans, expression IDs, instance IDs and attribute payloads. Synchronous
K calls borrow them. Indices are u32. CL_NONE denotes absence. The caller
reserves destination capacity and publishes only a successful prefix.
Temporary K storage expires at return. A trap abandons unpublished work.
The oracle and runtime adapter count as scaffolding.

Run ./check.sh with RUST_TREE, CARGO_TARGET_DIR, LASER, LASER_CACHE_DIR,
LASER_LEAN_CHECK and K_PIN set. Use ./check.sh bench for paired samples.
