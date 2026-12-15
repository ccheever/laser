# Web events

This experiment covers the events group in [PLAN](../PLAN.md). All Rust
declarations below have crate or parent visibility. No external web API
changes. The coverage table tracks implementation separately from this design.
Run `./check.sh` with RUST_TREE pointing at the pinned workspace and
the compiler, Lean, cache and Cargo variables from the port environment.
Use `./check.sh bench` for the paired baseline.

## Interface and ownership

The table gives the intended split. See the measured limits below.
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
| SchemeCookie, scheme_path, scheme_head, scheme_turn | WebSchemeCookie (planned owner handle), commands_path, commands_head, commands_scheme. Census retains cookie strings. Events computes prefix and turn edits. |
| focus reachable, validate, row, runtime | focus_reachable, focus_validate, focus_row, focus_emit. Events owns mount counts, nearest row and script. |
| press_haptic marker, install, publish | events_cues, events_effect, events_attribute, events_install, events_haptic. Facts commits the cache and page bit. Events owns decisions, attributes and script. |
| press_rows PressRows, press_rows | events_press_map, events_press_rows. Events resolves templates, finds first addresses, selects the first fallback, and returns name-indexed source slots, flags and manifest. |
| destructive uses_ink, live, stylesheet | events_ink, events_live, events_stylesheet. Events owns reachability selection, ink and CSS. |
| shortcuts Policy, read, publish | events_shortcuts_read, events_shortcuts. Events owns chord vectors and policy encoding. |
| tooltip Policy, from_manifest, publish | events_tooltip_read, events_tooltip. Events owns settings, template alternatives and style deltas. |

## Measurement plan

Compare the 92 event dispositions in wire order, repeated in a release
loop with identical observable checksums. Keep raw alternating pairs,
a repeated Rust control, resident memory and median paired differences.
Only a stable speedup with uncertainty excluding no improvement on this
and integrated publication would support adoption. Keep shipping Rust.

## Measured boundary

The standalone build uses the lead's WebEvent and WebHandlerSite declarations and
the JS templates committed as byte strings. It has no Rust source
dependency. Results are private drafts until success. Index and cache
arrays belong to one call and are rebuilt on a short output. The
retained spellings required by Rust's static string interface live in
bounded OnceLock tables in the adapter. Verdict -4 describes a domain
refusal, such as a missing hook or a missing template. In the haptic
protocol -5 requests a view binding scan. The cached flag in bits
8 through 15 is unknown at 2. Bit 16 means the page needs the script.

The Rust glue reads plan tables, gets literals from route split, and
projects accepted values into the Rust types consumed by other groups.
Its command path also walks the active code, drives the proof plan,
retains selection and row state, queries the module, world, window
and idref providers, and sequences JS hook edits. Its event path
assembles the inputs to row hooks and reach, collects payloads and
renders refusals. The focus adapter still computes constant arm
facts and filters aliases. The destructive-ink adapter retains ancestor
traversal, route selection, the style snapshot and the unreachable set.
For shortcuts and tooltips the adapter still visits serde_json::Value,
maps field tags and errors and retains the policy, including defaults
and string lists. K owns field checks and output escaping. These
limits prevent an integrated replacement.

Template and path lookups are linear scans per route. No claim of
parity with Rust's ordered maps follows from disposition timings.
Repeated failed writes can multiply output work in the Rust host.
The lazy haptic protocol consults the plan-wide bindings only when
the marker requests them. The returned name-to-source relation is
materialized as a BTreeMap for the Rust consumer.

## Running the checks

Source the lane environment. Set RUST_TREE to the pinned Rust checkout
when running outside a lane. The driver uses CARGO_TARGET_DIR for private
copies and LASER_CACHE_DIR for compiler output. Cargo stays offline and
locked. The default check rebuilds the production library, replays the
vectors, regenerates them with the original Rust implementation,
runs generated comparisons, checks binding bypasses, runs the mutation
sweep, and exercises the linked and stock publisher. It writes
evidence.json even on failure. A red integration run exits nonzero.

* `./check.sh test` runs the three K paths without Cargo.
* `./check.sh harvest` compares freshly recorded Rust vectors with
  oracle/vectors.jsonl. The harness extends tests in scratch only.
* `./check.sh proof` runs the K and binding checks with the Cargo
  dependencies from harvest. `./check.sh bench` rebuilds the production
  archive and records the raw pairs.
* `./check.sh mutations` copies sources to scratch. The per-file driver
  `oracle/audit.sh` also accepts one or more source filenames. The
  ledger lists every accepted equivalent change from the last sweep.
* `./check.sh integration` uses the staged library. The linked web
  package replaces only the eight assigned production modules and
  adds library discovery in its private build script. The dependent is
  exact-web-routes-check. The targeted runs explicitly include the
  hourly cases of the assigned files. Their counts overlap the default
  Cargo run. A private wrapper records which test threads invoke K.
* `python3 -B oracle/join_check.py` stages the lead's assembly for
  this group, the lead subset, all landed groups, and a control
  excluding events. Run with TMPDIR under scratch.


## Scope of the recorded run

The 17 production K files contain 1,749 lines. The harness contains
741 Rust lines, 644 K test lines, 629 Python lines, 17 shell lines
and 14 JavaScript lines, plus the check launcher and the vectors.
The adapter has 1,467 additional Rust lines. Generated bindings,
dependencies and all scaffolding are excluded from coverage.

The full web run used the adapter at 5fc6bada2. Its original dependent
and hourly setup errors are retained in first-integration.json.
The isolated runs in linked.json use the current press changes. They
include the dependent, the four assigned integration targets, all
command tests, the ignored assigned integration subset, and the
native_controls target. See the per-thread lists of calls. Case names
with no K calls receive no replay credit. The complete web suite was
not rerun after the final two press changes. This is a limitation
of the recorded integration attempt.

Use `./check.sh census` to replay the two census consumer tests.
Use `./check.sh differential` to combine a completed proof, harvest,
census and mutation run. `./check.sh linked` runs the isolated suites.
The split-run control comparison reads the earlier full web transcript
and current linked logs. The default full check needs no prior logs.
