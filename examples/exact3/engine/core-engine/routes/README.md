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

## Current boundary

The eight files in join.list contain 685 lines of production K. The
table above names the intended owner and each public method's entry
point. The backing descriptors in types.lsrk are the lead's interface.
The present ABI passes scalars and slices into the individual operations.
All three production rows are partial.

| File | Work executed in K | Work still executed or retained in Rust |
|---|---|---|
| covered.rs | Stable ordering, selection by outlet and modal group, tab interval, slot identity, cache layout, lookup, live versus published decision, movement and invalidation from the delta | Cell and Vec storage, construction of the live projection, traversal through reader and snapshot ancestors, the resolved SlotId set and miss handling |
| routing.rs | Entry fields and push history, tab names, geometry, inspector pairing and placement, admission, diagnostic bytes, turn and fence decisions. The route and core-route K providers compute router changes, stack layout and canonical URLs. | Typed Entries map, inspector and queue payloads, thread-local diagnostic transport, session and journal calls, selected visit reads and publication. Rust serde_json transports Table, Router, steps, stack presentations, splits, geometry, projected entries and refusals across the route provider ABI. |
| dialogs.rs | Command recognition, identifier allocation and interning, root traversal, last numbered match, filtering and ordering, guard search and precedence, acknowledgement matching, retention and release masks | DialogState buffer allocation and lifetimes, selected and presented fields shared with other groups, flight and acknowledgement transport, mapping reader slots to dense positions, draining the session and delivering the chosen action |

K retains strings as bytes and end offsets. Index zero denotes a missing
name. The adapter lends growable storage until resolution, then drops the
name table. Resolved commands use the high word for the action and the low
word for the target. A matching acknowledgement transfers the flight once.
Back guards borrow reader rows for one dispatch. No reader pointer escapes
to the cache or an outstanding command. The storage and service handoffs
above prevent a claim of fully replaced Rust bodies.

## Running and reviewing the evidence

Set RUST_TREE to the pinned Exact3 root. The other inputs are LASER,
LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR, K_PIN or LASER_PIN,
EXACT3_PIN and the pinned Rust toolchain. Cargo uses offline locked builds.
Use a fresh target directory when changing the Rust checkout.

* `./check.sh` verifies and builds both targets, replays the vectors and
  runs the eight targeted mutations. It checks recorded sweep results,
  regenerates the observed Rust data in scratch, compares the original
  tests under the adapter and runs the extended native comparisons.
  evidence.json records the highest verified rung and the separate
  integration result. A matching stock and adapted E0063 leaves the
  integration result false. Other unexpected errors fail the command.
* `./check.sh k` builds and runs the K suite without Rust source.
  `./check.sh refresh` rewrites the two vector files from the pin.
  Run the normal check after inspecting any vector change.
* `./oracle/mutations.sh covered cache routing navigation dialogs guards diagnostic names`
  regenerates the per-source TSVs. Each trial uses a private copy.
* `./check.sh bench` runs the live entry selector. See research.md for
  the paired measurements and limitations.

The original tests stay Rust. The portable and native cargo filters
include two local_drag cases assigned to input. The coverage ledger
only counts the 23 tests in routing_tests.rs, two in its heading
submodule and nine in declarative_scene_1209.rs. The brief treats
heading.rs as kind src even though it contains only tests.

Scaffolding counts use newline counts. The top-level files in oracle
with extensions py, rs, lsrk, js or sh contain 1,678 lines, plus nine
in check.sh. Direct files in oracle/adapter contain 874 lines. The route
adapter source copies contribute another 539 and the two copied core-route
adapter files 540. These counts exclude vectors, measurements, mutation
logs, vendored production sources, ABI output and build artifacts. None
of the scaffolding is counted as ported code.
