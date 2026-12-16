# Route, dialog and scroll coverage interfaces

Run `./check.sh` with the environment in the parent PLAN and RUST_TREE
set to the pinned workspace. `./check.sh k` replays committed inputs without
Rust source. `./check.sh bench` measures live coverage selection on identical
ordered and shuffled entry lists and scales reverse-order selector and mount inputs. Use alternating optimized calls and report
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
| Entries, rows, pushed | CeRoutesVisit, ce_routes_index, ce_routes_inspector, ce_routes_publication, ce_routes_visit_at | route projection and inspector placement |
| replace, reset | ce_routes_command_kind, ce_routes_apply, ce_reset | route transaction and reset broadcast |
| attach_inspector | ce_attach_inspector | visit, detail and generation-qualified slot |
| dismiss_modal, dismiss | ce_routes_command_kind, ce_routes_apply | route intent and presentation |
| selected_tab_orders | ce_routes_orders | route order interval |
| set_back_to_first_tab | ce_set_back_to_first_tab | window policy |
| back_top_visit, back_popped_visits | ce_back_top_visit, ce_back_popped_visits | active route and inspector pair |
| post_back_fenced, last_dispatch_verdict | ce_post_back_fenced, ce_last_dispatch_verdict | route sequence and dispatch result |
| fence_last_queued_for_dialog | ce_routes_fences | queue fence loan |
| Covered, clear, forget, is_held | ce_routes_cover, ce_routes_mounts, ce_routes_invalidate, ce_routes_is_held | selected range and sorted slot cache |
| DialogState, clear_open, discard_replay | CeRoutesFlight, ce_routes_release_dialog | per-view command queues and presented stack |
| select_dialog_commands | ce_routes_select_dialog | selection, session validation and guard request |
| take_companion_dialog_commands | ce_routes_deliver | transfer of resolved commands |
| has_pending_dialog_show, back_top_is_guarded | ce_routes_showing, ce_back_top_is_guarded | flight and guard traversal |
| DialogCommands::acknowledge_dialogs, set_presented_dialogs | ce_routes_receive, ce_set_presented_dialogs | matching flight and host stack snapshot |

Other module-visible functions are internal steps of these operations.
Slot identity uses generation high. Option tags preserve visit zero.

## Storage and service boundaries

The 18 sources in join.list contain 1,146 lines of production K.
packet.lsrk and spelling.lsrk add 256 lines inside the separate
exact-route provider. The three local public record declarations are
imported by their K consumers. The scratch join removes import lines and
emits each definition once. CeEntries, CeCovered and CeDialogState in the
lead's types.lsrk remain the outer engine descriptors.

| File | K operations and storage | External services and loans |
|---|---|---|
| covered.rs | ce_routes_interval publishes selected orders. ce_routes_mounts sorts and deduplicates generation-qualified slots. CeCoverStore tracks the live prefix. ce_routes_cover tests the change, requests a projection on a miss, writes the cache and checks the ancestor path. ce_routes_scan requests one entry at a time. | The Cell lends a contiguous word buffer across calls on a shared engine reference. Session and scene supply rows, parents, number resolution and projection. The adapter sizes loans and forwards requests. |
| dialogs.rs | CeRoutesFlight holds selection, occupied counts and a CeCommandFlight for the bound revision. ce_routes_dispatch joins identifier lookup and ordered filtering. ce_routes_deliver binds or drains. ce_routes_receive calls ce_command_ack on nonempty batches and handles an empty bound revision separately. CeRoutesSlot indexes the reader. K also owns names, canonical key matching, guard traversal and precedence. | Session drains matching commands, provides a reader and delivers the selected press. The adapter lends buffers and mirrors the presented node slice for submit.rs. The engine acknowledges a revision before K consumes it. |
| routing.rs | ce_routes_apply edits the provider graph from typed words and UTF-8. ce_routes_index owns sorted visit rows and pushed metadata. ce_routes_inspector validates the live pair and edits placement. ce_routes_fences edits the shared queue's triples. ce_routes_render composes URL fragments and location errors. | The scene consumes Rows<Entry> converted directly at publication. The shared visit index supplies pushed status, text spans and inspector placement. The bridge calls session, journal and window services and transports the development diagnostic via thread-local storage. |

A zero name handle means missing. The name pool owns bytes and end
offsets. Command words carry the action above the node or identifier.
The header counts bound every read, so an old buffer tail cannot revive
a command. Unavailable projection covers a scroll and leaves the cache
unchanged. A missing fence, a fence without an expected visit and an
expected visit of zero have distinct representations.

For the publication boundary, see NOTES.md and repro/publication.lsrk.
The compiler probe is intentionally outside join.list. The shared URL spans remove the need for the rejected nested slice.

## Running and reviewing the evidence

Set RUST_TREE to the pinned Exact3 root. The other inputs are LASER,
LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR, K_PIN or LASER_PIN,
EXACT3_PIN and the pinned Rust toolchain. Cargo uses offline locked builds.
Use a fresh target directory when changing the Rust checkout.

* `./check.sh` verifies and builds both targets, replays the vectors and
  runs 19 targeted mutations including m1 and m6 plus eight shared-call
  bypasses. It checks recorded sweep results,
  regenerates the observed Rust data in scratch, compares the original
  tests under the adapter and runs the extended native comparisons.
  evidence.json records the highest verified rung and the separate
  integration result. With test report version 2 it checks the requested
  filename, completion status, unique test names and outcome totals.
  A matching stock and adapted E0063 leaves the
  integration result false. Other unexpected errors fail the command.
* `./check.sh k` builds and runs the K suite without Rust source.
  `./check.sh refresh` rewrites the two vector files from the pin.
  Run the normal check after inspecting any vector change.
* `./oracle/mutations.sh covered cursor diagnostic names navigation packet routing selection`
  regenerates the eight sweeps updated for the second review. Each
  trial uses a private copy and first runs only that file's K vectors.
  Use only the names whose inputs changed for subsequent sweeps.
  All 17 records use the Update 7 compiler. The script keeps kmutate's
  nonzero exit on survivors. The normal check requires every survivor
  to have an explanation for that exact change.
  oracle/sweep-pins.tsv binds the compiler, implementation, tests,
  vectors, vendor inputs and result. The eight refreshed records also
  hash the scripts and shared inputs. The other nine retain the old
  all-vendor key using the historical hashes of the unrelated canonical
  provider in oracle/prior-canonical.tsv.
* `./check.sh bench` runs the live entry selector. See research.md for
  the paired measurements and limitations.

oracle/adapter-entries.tsv lists installed functions, SHA-256 digests
and direct K calls. oracle/entries.py verifies the installed modules
before building each substitution and matches the rejected entry by
name. Review source changes before updating the corresponding manifest
rows with entries.inventory over the scratch engine src directory.
The guard stays active during integration. The 22 runtime controls
corrupt one binding result at a time. Eight extra Cargo tests exercise
the stock and adapted routing methods for ten of the controls.
oracle/query_limits.lsrk checks the provider's query bound on all
three native arms. See AUDIT-RESPONSE.md for the failure names.

The original tests stay Rust. The portable and native cargo filters
include two local_drag cases assigned to input. The coverage ledger
only counts the 23 tests in routing_tests.rs, two in its heading
submodule and nine in declarative_scene_1209.rs. The brief treats
heading.rs as kind src even though it contains only tests.

Scaffolding counts use newline counts. The top-level py, rs, lsrk,
js and sh files in oracle contain 4,427 lines, plus nine in check.sh.
Direct files in oracle/adapter contain 1,389 lines. The two unchanged
core-route adapter files contribute 540 more. These counts exclude
vectors, measurements, mutation logs, vendored production sources,
generated ABI output and build artifacts. Scaffolding earns no coverage.
