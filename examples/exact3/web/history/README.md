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
| route_instances instances | route_instances | K depth table, token edits, view and head/tail deltas |
| route_kept build_note, scope_key, session | kept_build_note, kept_scope_key, kept_session | K warning and ordered keys, hashed with base SHA-256 |
| route_kept InstanceSlots, ordinary, select, keeps, kept_depth | ordered index/depth rows, kept_select, kept_ordinary, kept_keeps, kept_depth | K owns checked frame paths and slot selection |
| route_kept instances, wire | route_kept_emit, kept_wire | K specializes runtime, inserts cleanup after commit |
| route_scroll entries, entry_tabs, entry_frame, frame, entry_depth | scroll_entries, scroll_entry_tabs, scroll_entry_frame, scroll_frame, scroll_entry_depth | K classifies stack projections and frame offsets |
| route_scroll private_paths, path_rules, private_pattern | scroll_private_paths, scroll_path_rules, scroll_private_pattern | K computes exclusion pattern |
| route_scroll enabled, wire_mount, RETRY_IDENTITY, SCROLL_RUNTIME | scroll_enabled, scroll_wire_mount, WEB_HISTORY_RETRY_IDENTITY, WEB_HISTORY_SCROLL_RUNTIME | K selects script constants and hook bytes |
| route_scroll scroll_kinds, dom_parent, scroll_selector, scroll_session | scroll_kinds, scroll_dom_parent, scroll_selector, route_scroll_emit | K owns ordered sites, selector and session text |
| route_scroll back_or_select, client, scalar_session | scroll_back_or_select, scroll_client, scroll_scalar_session | K classifies actions and session facts |
| route_split pane, literal_value, default_binding, browser_default, width | split_pane, split_literal_value, split_default_binding, split_browser_default, split_width | K checks property codes and widths |
| route_split is_placeholder, push_placeholder_attr, selected, active, has_resizable, unwitnessed | split_placeholder, split_placeholder_attr, split_selected, split_active, split_resizable, split_unwitnessed | K tracks declared and witnessed panes |
| route_split owns_property, modal, owns_modal_presentation, has_route_modal, MODAL_ESCAPE_JS, append_cold_modal_attrs | split_owns_property, split_modal, split_owns_modal, split_has_modal, WEB_HISTORY_MODAL_ESCAPE_JS, split_cold_attrs | K modal selection and cold attributes |
| route_split style_for, runtime_for | split_style, route_split_emit | K groups widths and composes CSS and script |
| route_split selected_stack, cold_decl_split_info, cold_root, cold_modal, stack_root | split_stack, split_columns, split_cold_root, split_cold_modal, split_stack_root | K owns visit projection and column assignment |
| route_window app_id_hash, has_link_window, enabled, runtime | window_hash, window_link, window_enabled, window_emit | K hashes deployment key, selects sparse policies, writes runtime |
| tab_keys Selection, enabled, authored, select, select_arms, applies | enabled flag and authored site set, tab_select, tab_select_arms, tab_applies | K walks guarded roles and handlers |
| tab_keys emit, idempotent_inline_install | tab_emit, tab_install | K owns root, shadow and lazy keyboard scripts |
| web_keep eligible_indices, plan_digest12, wire_runtime, runtime | keep_indices, keep_digest, keep_wire, web_keep_emit | K filters requests and owns storage keys and substitutions |
| web_persist eligible_slots, has_persisted_slots, wrap_init, wire_commit, runtime | persist_slots, persist_has, persist_init, persist_commit, persist_emit | K selects root slots, decoders and save point |
| web_settings Settings (re-export in web_persist), slots, Slot, read, runtime | WebSettings, string and legacy path rows, settings_read, settings_emit | K validates namespace and migration policy and emits imports |

Run ./check.sh with the lane environment and RUST_TREE pointing to Exact3.
The benchmark workload is first accepted commit insertion over a repeated
runtime with two markers. Compare paired optimized samples including output
storage, check the result and record peak RSS. No parity claim.

First slice scaffolding under oracle has 34 Rust harvest lines and 21 Rust
benchmark lines. No adapter yet. Run ./check.sh replay without Rust.
