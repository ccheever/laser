# Route, dialog and scroll coverage interfaces

Run `./check.sh` with the environment in the parent PLAN and RUST_TREE
set to the pinned workspace. `./check.sh k` replays committed inputs without
Rust source. `./check.sh bench` measures live coverage selection on identical
ordered and shuffled entry lists. Use alternating optimized calls and report
raw times, output lengths and temporary storage. No shipping decision follows.

The table describes the target interface. coverage.csv tracks achieved ownership.
One open engine lends one session, scene reader epoch, number table, plan and
journal. Window registration and the FIFO belong to windows and state.
The route owner requests mutations of those services. It may publish a new
projection only after session commit. Revision acknowledgement precedes
dialog transfer. Clearing an open session drops both pending and flight data.

| Rust | K | Owner |
|---|---|---|
| checked (session_routes) | ce_session_routes | link location admission |
| Entries, rows, pushed | CeEntries, ce_routes_entry | route projection and inspector placement |
| replace, reset | ce_replace, ce_reset | route transaction and reset broadcast |
| attach_inspector | ce_attach_inspector | visit, detail and generation-qualified slot |
| dismiss_modal, dismiss | ce_dismiss_modal, ce_dismiss | route intent and presentation |
| selected_tab_orders | ce_selected_tab_orders | route order interval |
| set_back_to_first_tab | ce_set_back_to_first_tab | window policy |
| back_top_visit, back_popped_visits | ce_back_top_visit, ce_back_popped_visits | active route and inspector pair |
| post_back_fenced, last_dispatch_verdict | ce_post_back_fenced, ce_last_dispatch_verdict | route sequence and dispatch result |
| fence_last_queued_for_dialog | ce_fence_last_queued_for_dialog | queue fence loan |
| Covered, clear, forget, is_held | CeCovered, ce_routes_clear, ce_routes_forget, ce_routes_is_held | selected range and sorted slot cache |
| DialogState, clear_open, discard_replay | CeDialogState, ce_routes_clear_open, ce_routes_discard_replay | per-view command queues and presented stack |
| select_dialog_commands | ce_select_dialog_commands | selection, session validation and guard request |
| take_companion_dialog_commands | ce_take_companion_dialog_commands | transfer of resolved commands |
| has_pending_dialog_show, back_top_is_guarded | ce_has_pending_dialog_show, ce_back_top_is_guarded | flight and guard traversal |
| DialogCommands::acknowledge_dialogs, set_presented_dialogs | ce_acknowledge_dialogs, ce_set_presented_dialogs | matching flight and host stack snapshot |

Other module-visible functions are internal steps of these operations.
Slot identity uses generation high. Option tags preserve visit zero.
