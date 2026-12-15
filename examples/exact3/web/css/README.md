# Static web CSS and gesture projection

This group contributes to the combined web build in [PLAN](../PLAN.md).
This is the interface inventory. [Coverage](coverage.csv) records what has
actually landed. The Rust items below have crate visibility. The three test
files remain Rust, including StyleSession, its new and read_development
methods and its Engine and StyleRead implementations. CoreEngine owns
their style snapshots and event state.

| Rust in css_sheet.rs | K interface | Owner |
|---|---|---|
| fmt_css_num | web_css_number | K selects precision and renders into a borrowed buffer |
| fold_js_style_parts | web_css_fold | K accumulates adjacent JSON strings and quotes each run |
| can_share_class | web_css_share | Census supplies sheet and region facts |
| can_hoist_site, can_hoist_prefix, dynamic_style_ids | web_css_site | K reduces borrowed binding facts to eligibility and exclusions |
| normalize_css | web_css_normalize | K owns declaration spans, group selection, order and rendering |
| Sheet, Sheet.enabled, Default | web_css_init, web_css_enabled | One private sheet per census, cleared on reinitialization |
| Sheet.MARK, SHEET_SLOT | WEB_CSS_MARK, WEB_CSS_SLOT | Immutable protocol bytes |
| init_for_build, init | web_css_init | K admits the build and clears entries, counts and ranks |
| apply_doc, next_doc | web_css_apply, web_css_next | K owns document number and irreversible disable within a build |
| html_attr, js_attr, html_prefix_attr, js_prefix_attr | web_css_attr | K interns a body before finalization and emits tokens or final attributes |
| emit_js_style_attrs | web_css_js | K selects prefix, shared or inline output. Census owns accepted attributes |
| finalize | web_css_finalize | K owns savings order and class assignment |
| snapshot_uses, diff_uses, replay_uses | web_css_snapshot, web_css_diff, web_css_replay | Sheet counts uses, activation cache retains copied deltas |
| resolve | web_css_resolve | K parses markers, emits substitutions and records used IDs and breakpoints |
| rules_css, rules_pairs | web_css_rules | K orders selected rules by class rank |
| finalize_files | web_css_sheet_emit | K selects document classes, installs rules and remaps activation ranges. Publication owns files |

| Rust in motion.rs | K interface | Owner |
|---|---|---|
| Motion, Clone, Default, enabled field and method | WebMotion, web_css_motion_enabled | Plan and census hold copies of the three flags |
| Motion.detect, is_motion_event | web_css_motion_detect, web_css_motion_event | K combines handler and property facts |
| Motion.init | web_css_motion_init | K selects required runtime parts and asset deltas. Publication owns accepted files |
| WASM_FIX, DYNAMIC_STYLE_HELPER_JS | web_motion_emit | K owns immutable advice and script bytes |
| runtime | web_motion_emit | K selects script and photo rule. Plan retains the rule set |
| dynamic_style | web_css_motion_style | K selects property and unit, census and bindings supply expression and scope |

All text arguments are UTF-8. A synchronous writer returns the byte count
or -1 for capacity, -2 for malformed UTF-8 and -3 for bad tags or layout.
Only success publishes output. The caller discards failed scratch and
retries with more space on capacity refusal. No view survives a call.

Run `./check.sh` with RUST_TREE, CARGO_TARGET_DIR, LASER, LASER_CACHE_DIR,
LASER_LEAN_CHECK, EXACT3_PIN and K_PIN set. `./check.sh bench` measures
alternating pairs of optimized calls over the same numeric CSS inputs,
comparing bytes before timing. Retain raw durations and memory measurements.
The Rust oracle and adapter are scaffolding and excluded from coverage.
