# Web events

This experiment covers the events group in [PLAN](../PLAN.md). All Rust
declarations below have crate or parent visibility. No external web API
changes. The coverage table tracks implementation separately from this design.
Run `./check.sh` with RUST_TREE pointing at the pinned workspace and
the compiler, Lean, cache and Cargo variables from the port environment.
Use `./check.sh bench` for the paired baseline.

## Interface and ownership

Names in the right column have the prefix `web_` except for types.
The staging order is lexical. The caller lends immutable plan rows for
one generation and scratch for the result. Writers return byte counts,
-1 for insufficient space, -2 for invalid UTF-8 and -3 for invalid tags.
Refused drafts never enter the page. Census owns committed flags and errors.
The caller releases scratch on success, refusal or trap. No retained borrow.

| Rust module and items | K counterpart and state owner |
|---|---|
| events Carried, Attachment, Lowered, Disposition | WebEvent carried, attachment, dom and inline_code. Events owns immutable spellings, tags and refusal text. |
| disposition, admit, admit_for, extended, on_control | events_lower, events_extended, events_control. Events selects a row or refusal for each wire ID. |
| arguments, event_field | events_argument, events_field. Events owns order, arity errors and output bytes. |
| replace_once, retirement_turn, wire, row_wire | events_replace, events_retirement, events_wire, events_click. Events owns hook counts and ordered edits. Hooks owns the enclosing row template. |
| reach | Sibling reach.rs, owned separately. Events requests its runtime for edge rows. |
| form, multiple, extended_events, kinds | events_form, events_multiple, events_extended_events, events_kinds. Borrowed node ranges and handler facts. |
| node_has_gesture, binding_declares_gesture, layout_pan | events_gesture, events_declares, events_pan over dataset, instruction and handler facts. |
| keyboard, menu_record, key_record, hover, focused_blur | events_keyboard, events_menu, events_key, events_hover, events_blur over the current handler set. |
| runtime, direct_form_runtime | events_runtime with selection flags. Events owns JS selection, order and text. |
| commands Selection, enabled, browser, requires_sync_activation, reaches_command, selected | commands_select, commands_enabled, commands_browser, commands_activation, commands_reaches. Events owns feature bits, facts caches per plan. |
| HandlerSite, handler_body, handles_key, dialog_command | WebHandlerSite, commands_handler, commands_handles_key, commands_dialog. Census supplies the expression and owns the body. Events returns row capture. |
| prove_row_ids, share_dialog_copies | commands_prove, commands_share. Events returns ordered handler and alias deltas, nodes supplies idref facts. |
| lower, transactional, popovers | commands_lower, commands_transactional, commands_popovers. Events decides validity, effects and ordering. |
| turn_template, wire | commands_turn, commands_emit. Events owns dialog hooks, rollback and queue scripts. |
| SchemeCookie, scheme_path, scheme_head, scheme_turn | WebSchemeCookie, commands_path, commands_head, commands_scheme. Census retains cookie strings. Events computes prefix and turn edits. |
| focus reachable, validate, row, runtime | focus_reachable, focus_validate, focus_row, focus_emit. Events owns mount counts, nearest row and script. |
| press_haptic marker, install, publish | events_marker, events_install, events_haptic. Facts caches cue presence. Events returns marker and script. |
| press_rows PressRows, press_rows | events_press_rows. Events owns address indexes, source map, flags and manifest. |
| destructive uses_ink, live, stylesheet | events_ink, events_live, events_stylesheet. Events owns reachability selection, ink and CSS. |
| shortcuts Policy, read, publish | events_shortcuts_read, events_shortcuts. Events owns chord vectors and policy encoding. |
| tooltip Policy, from_manifest, publish | events_tooltip_read, events_tooltip. Events owns settings, template alternatives and style deltas. |

## Measurement plan

Compare the 92 event dispositions in wire order, repeated in a release
loop with identical observable checksums. Keep raw alternating pairs,
a repeated Rust control, resident memory and median paired differences.
Only a stable speedup with uncertainty excluding no improvement on this
and integrated publication would support adoption. Keep shipping Rust.
