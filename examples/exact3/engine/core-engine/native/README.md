# Native scene projection

This group implements the private engine interface below. None of these
Rust items are exported outside the crate. The projection owner lends a
reader epoch and candidate storage for one synchronous call. It retains
the previous published snapshot until the complete candidate succeeds.
No view survives the call. Ordered side rows and UTF-8 bytes transfer
together. A refusal or trap discards the candidate. A retry starts from
the same reader with fresh scratch.

| Rust item | K interface | State owner |
| --- | --- | --- |
| Navigation, NavUpdate | CeNavigation, CeNativeUpdate | Projection holds navigation rows and child order across edits |
| Navigation::extract, node | ce_navigation_extract, ce_native_node | Extractor validates facts and builds the update before installation |
| Navigation::apply, remove | ce_native_apply, ce_native_remove | Navigation owns child lists, route keys and name membership |
| Navigation::publish | ce_navigation_publish | Navigation resolves ancestry, shapes and ordered items into candidate chrome and coverage |
| publish_drop, local_drop | ce_native_publish_drop, ce_native_local_drop | Projection holds policy bytes and preview flags. Dispatch owns the returned event |
| publish_drag_offer | ce_native_publish_drag_offer | Projection holds the combined payload, byte ends and lift hints |
| needs_dialogs | ce_native_needs_dialogs | Plan owns immutable declarations |
| DialogEntry, Dialogs | CeNativeDialogEntry, CeNativeDialogs | Projection holds roots, part properties and ordered ID targets |
| Dialogs::entry, visit, apply, remove | ce_dialog_entry, ce_native_visit, ce_native_dialog_apply, ce_native_dialog_remove | Dialogs replaces all facts for one node at once |
| Dialogs::independent, menu_for | ce_native_independent, ce_native_menu_for | Borrow the shown parent index and context row |
| Dialogs::publish, refuse_rebuild | ce_native_dialog_publish, test-only rebuild guard | Dialogs owns traversal and invocation order. Projection lends published positions |
| field, press_feedback | ce_native_field, ce_native_press_feedback | Projection owns hints, placeholder and cue rows |
| present, record_colour_scope | ce_native_present, ce_native_record_colour_scope | Projection owns gesture bytes, style rows, ramps and scope |
| POPOVER_ERR, Menus, openers, actions | CE_NATIVE_POPOVER_ERR, CeNativeMenus | One publication owns temporary maps for openers, actions and contexts |
| context_id, Dialogs::menus, Menus::resolve | ce_native_context_id, ce_menus, ce_native_resolve | Menu pass validates ownership within a mounted route |
| Sites::publish_tab_bars | ce_publish_tab_bars | Candidate owns bar, accessory, item specs and optional coverage |

Run `./check.sh` with the lane environment or the tool and tree variables
in the porting guide. See coverage.csv for implemented entries. This table
also names the intended interfaces for outstanding work.
