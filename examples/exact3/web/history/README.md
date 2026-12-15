# Static web history

The history group consumes borrowed plan facts and visit snapshots. Each K
writer owns its private scratch and all decisions about the output prefix.
The caller publishes a nonnegative byte count once and discards scratch on
failure. Retry with more capacity on -1. Invalid UTF-8 returns -2 and
invalid descriptors return -3. No borrowed data outlives a call. Browser
state belongs to the generated script on each mount. The parent web build
owns its census, compiled plan, session and publication.

## Interface first

These are target interfaces. See coverage.csv for implemented and verified
paths. A name after the first column uses the web_ prefix. Rust crate and
parent visibility are included.

| Rust module and item | K entry or representation | State owner |
|---|---|---|
| route_moves stores_live | stores_live | K operand stack and branch joins |
| route_fragments fragment_link, fragment_href | fragment_link, fragment_href | K source sets, locals, pending writes and sanitized bytes |
| route_instances instances | instance_depths, route_instances | K depth table, token edits, view and head/tail deltas |
| route_kept build_note, scope_key, session | kept_build_note, kept_scope_key, kept_session | K warning and ordered keys, hashed with base SHA-256 |
| route_kept InstanceSlots, ordinary, select, keeps, kept_depth | ordered index/depth rows, kept_select, kept_ordinary, kept_keeps, kept_depth | K owns checked frame paths and slot selection |
| route_kept instances, wire | route_kept_emit, kept_wire | K specializes runtime, inserts cleanup after commit |
| route_scroll entries, entry_tabs, entry_frame, frame, entry_depth | scroll_entries, scroll_entry_tabs, scroll_frames, scroll_frame, scroll_entry_depth | K classifies stack projections and frame offsets |
| route_scroll private_paths, path_rules, private_pattern | scroll_private_paths, scroll_path_rules, scroll_private_pattern | K computes exclusion pattern using scroll_frames |
| route_scroll enabled, wire_mount, RETRY_IDENTITY, SCROLL_RUNTIME | scroll_enabled, scroll_wire_mount, WEB_HISTORY_RETRY_IDENTITY, WEB_HISTORY_SCROLL_RUNTIME | K selects script constants and hook bytes |
| route_scroll scroll_kinds, dom_parent, scroll_selector, scroll_session | scroll_kinds, scroll_dom_parent, scroll_selector, route_scroll_emit | K owns selector and session text. Rust supplies ordered sites |
| route_scroll back_or_select, client, scalar_session | scroll_client (three decisions) | K classifies actions and session facts |
| route_split pane, literal_value, default_binding, browser_default, width | split_site, split_literal_value, split_default_binding, split_browser_default, split_site | K checks property codes and widths |
| route_split is_placeholder, push_placeholder_attr, selected, active, has_resizable, unwitnessed | split_placeholder, split_placeholder_attr, split_selected, split_active, split_resizable, split_unwitnessed | K tracks declared and witnessed panes |
| route_split owns_property, modal, owns_modal_presentation, has_route_modal, MODAL_ESCAPE_JS, append_cold_modal_attrs | split_owns_property, split_modal, split_owns_modal, split_has_modal, WEB_HISTORY_MODAL_ESCAPE_JS, split_cold_attrs | K modal selection and cold attributes |
| route_split style_for, runtime_for | split_style, route_split_emit | K groups widths and composes CSS and script |
| route_split selected_stack, cold_decl_split_info, cold_root, cold_modal, stack_root | split_stack, split_columns, split_cold_root, split_cold_modal, split_stack_root | K owns visit projection and column assignment |
| route_window app_id_hash, has_link_window, enabled, runtime | window_hash, window_link, window_enabled, window_emit | K hashes deployment key, selects sparse policies, writes runtime |
| tab_keys Selection, enabled, authored, select, select_arms, applies | enabled flag and authored site set, tab_select, tab_select_arms, tab_applies | K walks guarded roles and handlers |
| tab_keys emit, idempotent_inline_install | tab_emit, tab_install | K owns root, shadow and lazy keyboard scripts |
| web_keep eligible_indices, plan_digest12, wire_runtime, runtime | keep_indices, keep_digest, keep_wire, web_keep_emit | K filters requests and owns storage keys and substitutions |
| web_persist eligible_slots, has_persisted_slots, wrap_init, wire_commit, runtime | persist_slots (both), persist_init, persist_commit, persist_emit | K selects root slots, decoders and save point |
| web_settings Settings (re-export in web_persist), slots, Slot, read, runtime | WebSettings, string and legacy path rows, settings_read, persist_emit | K validates namespace and migration policy and emits imports |

## Implemented boundary

The table above records the intended split at the first commit. Some
target interfaces are still pending. The current exports use a read-only
u32 descriptor slice, a byte store and a mutable destination slice.
Strings are validated offset/length pairs. There is no retained pointer.
See the input layout at each writer and the exact packing in
[adapter/input.rs](oracle/adapter/input.rs). A successful tagged result
starts with a status byte. In fragment and persistence results, 0 means
text and 1 means diagnostic. A missing or repeated commit hook in
kept_wire returns -10. A storage refusal invalidates the draft.

| Area | Implemented entries and outstanding work |
|---|---|
| Routing | stores_live owns stack joins. fragment_link owns value flow. fragment_href calls the vendored K sanitizer. The plan-wide write cache remains open. |
| Instance state | route_instances edits tokens. instance_depths computes framing and JSON depths. route_kept_emit and kept_wire implement the runtime and cleanup. Rust still owns slot identity, sensitive-field warning, scope fingerprint and orchestration of the view, bindings and tail. |
| Scrolling | scroll_frames returns region tags, path rules or the private regex. scroll_client returns three client flags. scroll_selector and route_scroll_emit produce runtime bytes. Rust owns DOM and shared-path facts, mount integration, enablement and shifted depth lookup. |
| Split | split_site returns pane, placeholder, modal and property decisions with f64 bits. split_style owns container and media rules. route_split_emit owns script composition. Rust retains declarative activation, default handling, literal extraction, cold snapshot reads and witness diagnostics. |
| Windows | window_hash, window_enabled and window_emit consume routes, target literals and command facts. |
| Keyboard | tab_select owns role, event and ancestor classification. tab_emit and tab_install write the scripts. Rust projects guarded arms and supplies finite role values. |
| Storage | keep_indices, keep_digest, web_keep_emit and keep_wire consume encoded plan and fetch facts. persist_slots, persist_init, persist_commit, persist_emit and settings_read own root selection, typed decoding, runtime and domain refusals. The settings adapter still depends on serde for raw manifest shape. |

The UTF-8, decimal, Unicode, JSON quoting, hex and SHA-256 helpers are
unchanged snapshot 006 copies. The standalone sanitizer copy is removed
from the dependency graph when the lead joins sanitize and history.

## Reproducing the checks

Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR,
RUST_TREE, EXACT3_PIN, K_PIN and the pinned RUSTUP_TOOLCHAIN. The lane
environment supplies these except RUST_TREE, which defaults to its Rust
copy. The Rust archive is read-only. Scratch copies receive the extra
probes or body replacements. Use the toolchain's Cargo cache offline.
Node runs wasm32 and Bun supplies the original routed-turn generator.

* `./check.sh` verifies the native library and wasm32 with Lean, checks
  regenerated vectors, runs all three Laser arms and wasm32, exercises
  mutations, checks the joined build and runs both stock and linked
  suites. A failed linked suite exits nonzero. Read evidence.json,
  integration.json, stock.json and the saved diagnostics.
* `./check.sh replay` needs no Rust source. `./check.sh capture`
  regenerates vectors from the pin. `./check.sh seeds` continues a
  matching replay. `./check.sh audit` runs the additional kmutate
  sample. An unchanged closure must pass before the tool seeds an edit.
* `./check.sh join` runs the lead's combined build for embed, sanitize
  and history. `./check.sh stock` and `./check.sh linked` run separate
  controls. `./check.sh focused` limits static-web to the library and
  four integration targets. Both linked modes also run the routes
  client and both phases of the ignored routed-turn batch.
* `./check.sh bench` alternates seven optimized pairs on 10,000 first
  acceptance insertions. The original baseline is in baseline.txt.

The oracle and adapter are scaffolding. The Rust harvest and benchmark
total 384 lines. The Rust adapter totals 496 lines. The Python and
JavaScript drivers, generated tests and vectors are excluded from the
port count. See REPORT.md for current counts and remaining blockers.
