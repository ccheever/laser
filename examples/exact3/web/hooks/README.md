# Control hooks

This group takes immutable projections of the authored and lowered plans.
The controls group owns admission, needs and specialized text and ordinary
writers. Events owns handler facts. Hooks owns the reduction, cold script,
shared writer, restoration and DOM fragments. One synchronous call builds a
private draft. The caller owns the destination and publishes only a successful
prefix. The page owner installs the result and retains region edits.

| Rust surface in web/src | K interface and state |
|---|---|
| control::admission, gesture_values, needs, Needs, readonly_diagnostic | Controls group modules and WebNeeds. Borrow their decisions. |
| COLD_MODELS, drain_button, textarea_markup | web_control_emit. Hooks owns constants, interpolation and escaping. |
| retain_focus, row_kind, readonly | web_hooks_retain_focus, web_hooks_row_kind, web_hooks_readonly. Borrow reachability, binding and node facts. |
| ColdControls (routed, press, control_press, reader, submit, mounted_reader, mounted, discrete, choice_reader, range_reader, calendar_reader, calendar, select_reader, checked_reader, unread, gesture_values, single, text_inputs, no_textarea) | WebColdControls and flags in declaration order. The page owns the frozen selection. |
| ColdControls::actions, ordered, bind_action, activation, cold_doors | web_hooks_actions, web_hooks_ordered, web_control_emit. Hooks owns recorder order, sampling, binding, replay and cleanup bytes. |
| Hooks::for_plan, Hooks (adopt_discrete, startup_restore, cold_ime, continuation, presses, text_node, change, ordinary) | web_control_hooks reduces node facts. Caller retains WebHooks with flag, reader, optional text site and gesture tables. |
| Hooks::event_dispatch, activates_early, restores_at_startup | web_hooks_dispatch, web_hooks_early, web_hooks_restores. Read only. |
| Hooks::boot_turn, finish_adoption, activation, bootstrap, retire, rows | web_control_emit writes the selected script or row field. Parent retains the accepted strings. |
| activate | web_hooks_activate returns insertion and edit information. Page owns final commit and releases a rejected draft. |
| control_emission::ROW_PLACEMENT, PAYLOAD, CHECKED, NUMBER, CONTROL | web_hooks_literal, immutable bytes selected by audit mode |
| owned, routed_payload, parts | web_hooks_owned, web_hooks_payload, web_hooks_parts. K owns property scan, decimal conversion, ordered expansion and anchor validation. |
| RowHooks::default and fields | web_hooks_defaults. The row owner holds attrs, record, binding, rebind, listeners, retire, after_patch, mount, press and click plus dispatch, focus, reach, margin, event, input and window flags. |
| RowHooks::placement, drop_child, remove, runtime, row_runtime (test only) | web_hooks_literal, web_hooks_remove, web_hooks_runtime. Hooks owns substitution and failure. The test helper uses defaults. |

The executable inventory is in coverage.csv. The oracle and adapter are
scaffolding (initially zero lines). Run ./check.sh with the tool and build
variables from PORTING.md and RUST_TREE set to the pinned checkout.
