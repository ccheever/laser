# Web list windows

This is the windows group of exact-static-web. The table specifies the
intended interface. See coverage.csv for implemented portions and evidence.
All function names below take the prefix `web_`. Each call borrows
read-only plan facts and publishes to its caller only on success. A
writer returns its byte count or a negative refusal per PLAN.md. The
caller retains and releases the destination. Window, selection, drag and
pointer tables belong to one plan generation. Census owns publication
of diagnostic deltas. No row stores a Rust borrow.

| Rust item in scope | K counterpart | Owner |
|---|---|---|
| list_window::Window (pitch, port, document, measured, pins, end, start, scroll, fragments, edge_margin, lazy, recycle, item_only_key, row_root) | WebWindow and window flags with raw f64 payloads | windows, cached by facts |
| Window::cold_count, row_fields | window_cold_count, window_row_fields | projection takes count and field bytes |
| pitch, enabled, contains_region, owns_intersection, contains_node | window_pitch, window_enabled, window_contains with three policies | windows reads indexed ancestry |
| lazy_parent and lazy::lazy_parent | window_lazy_parent | windows filters cached parent |
| kept_ports, containment, unwindowed_reach | window_kept_ports, window_containment, window_unwindowed_reach | windows reduces live plan facts |
| Selection (reach, measured_reach, measured_end, scroll, fragments, patch_items, edge_margin, margin, lazy, page_items_indexed, recycle) | WebWindowSelection and selection flags, margin payload | census owns accumulated selection |
| Selection::include, include_lazy, merge_from, estimated, enabled | list_window_select, window_include_lazy, window_merge, window_estimated, window_selection_enabled | windows computes selection deltas |
| route_restore, runtime | window_route_restore, window_runtime | windows assembles JS, history takes restore bytes |
| lazy::classify, parts, LazyParts (recycle_selection, close_scopes, discover_open, discover_close, slot_scope_drop, clear_stub, leave_slot, enter_slot, pool_drain, drop_node_scope, patch_runtime, slot_item, lazy_runtime) | window_classify and inline lazy fragments of window_runtime | windows owns eligibility and JS |
| reach::EdgeMargin::{Uniform, StartOnly}, default, parse, start_only, uniform, nonzero, expressions | WebWindowsMargin and margin_default, margin_parse, margin_start_only, margin_uniform, margin_nonzero, margin_expression | windows owns lengths and unit flags |
| reach::enabled, admit, runtime | reach_enabled, reach_admit, reach_runtime | windows emits refusal and edge helper |
| grouped::{LIST, ROW, SYMBOL}, selected, neutral | WEB_WINDOWS_LIST, WEB_WINDOWS_ROW, WEB_WINDOWS_SYMBOL, grouped_selected, grouped_neutral | windows drafts neutral bindings, code and remaps |
| grouped::symbol_mark, row, document_sheet | grouped_symbol_mark, grouped_row, grouped_emit | windows owns marked attributes and sheet |
| grouped::PointerChecks, pointer_checks, admit | pointer guard table, grouped_pointer_checks, grouped_admit | windows retains guard identities through lowering |
| height_drag::{HeightDrags, Checked}, releases, admit, selected, attributes | target and handle tables, height_releases, height_drag_read, height_selected, height_attributes | windows owns ordered target choices and first refusal |
| HeightDrags::choice_declaration, style, script, transition_css | height_choice_declaration, height_style, height_script, transition_css | windows writes declarations and spring script, facts owns transition use |

Run `./check.sh` with the port environment and RUST_TREE pointing at
the pinned Exact3 checkout. Use `./check.sh bench` for paired samples.
The named baseline is cold projection count for fixed, measured and
document windows, comparing equal result sums over the same repeated
inputs with optimized native builds. Record elapsed nanoseconds and
process peak RSS, with no speed threshold.
