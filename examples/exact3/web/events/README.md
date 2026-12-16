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
The standalone staging order is lexical. The lead assembler uses order. The caller lends immutable plan rows for
one generation and scratch for the result. Writers return byte counts,
-1 for insufficient space, -2 for invalid UTF-8 and -3 for invalid tags.
Refused drafts never enter the page. Census owns committed flags and errors.
The caller releases scratch on success, refusal or trap. No retained borrow.

| Rust module and items | K counterpart and state owner |
|---|---|
| events Carried, Attachment, Lowered, Disposition | WebEvent carried, attachment, dom and inline_code. Events owns immutable spellings, tags and refusal text. |
| disposition, admit, admit_for, extended, on_control | events_lower, events_extended, events_control. Events selects a row or refusal for each wire ID. |
| arguments, event_field | events_argument, events_arity_error, events_field. Events owns order, arity errors and output bytes. |
| replace_once, retirement_turn, wire, row_wire | events_replace, events_patch, events_retirement, events_wire, events_click. Events owns hook counts and ordered edits. Hooks owns the enclosing row template. |
| reach | Sibling reach.rs, owned separately. Events requests its runtime for edge rows. |
| form, multiple, extended_events, kinds | events_view_form, events_view_flags, events_extended_events, events_view_kinds over the shared view. |
| node_has_gesture, binding_declares_gesture, layout_pan | events_view_gesture, events_view_declares, events_view_flags over binding rows and the plan bytecode cursor. |
| keyboard, menu_record, key_record, hover, focused_blur | events_keyboard, events_view_record, events_view_flags and events_blur. |
| runtime, direct_form_runtime | events_runtime with selection flags. Events owns JS selection, order and text. |
| commands Selection, enabled, browser, requires_sync_activation, reaches_command, selected | commands_resources, commands_walk, commands_select, commands_enabled, commands_browser, commands_activation, commands_reaches. Events owns feature bits, facts caches per plan. |
| HandlerSite, handler_body, handles_key, dialog_command | WebHandlerSite, commands_handler, commands_handles_key, commands_dialog. Census supplies the expression and owns the body. Events returns row capture. |
| prove_row_ids, share_dialog_copies | commands_prove, commands_share. Events returns ordered handler and alias deltas, nodes supplies idref facts. |
| lower, transactional, popovers | commands_lower, commands_error, commands_transactional, commands_popovers. Events decides validity, effects and ordering. |
| turn_template, wire | commands_turn, events_patch, commands_emit. Events owns dialog hooks, rollback and queue scripts. |
| SchemeCookie, scheme_path, scheme_head, scheme_turn | WebSchemeCookie (planned owner handle), commands_path, commands_head, commands_scheme. Census retains cookie strings. Events computes prefix and turn edits. |
| focus reachable, validate, row, runtime | focus_arm, focus_query, focus_reachable, focus_step, focus_result, focus_validate, focus_error, focus_row, focus_emit. Events owns mount counts, nearest row and script. |
| press_haptic marker, install, publish | events_cues, events_effect, events_attribute, events_install, events_haptic. Facts commits the cache and page bit. Events owns decisions, attributes and script. |
| press_rows PressRows, press_rows | events_press_map, events_press_rows. Events resolves templates, finds first addresses, selects the first fallback, and returns name-indexed source slots, flags and manifest. |
| destructive uses_ink, live, stylesheet | events_ink, events_ancestor, events_route_request, events_overlay, events_ink_finish, events_stylesheet. Events owns reachability selection, ink and CSS. |
| shortcuts Policy, read, publish | events_policy, events_chords, events_shortcuts. Events owns chord vectors and policy encoding. |
| tooltip Policy, from_manifest, publish | events_policy, events_tooltip_part, events_tooltip. Events owns settings, template alternatives and style deltas. |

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

The active owner publishes walk.lsrk and the plan bytecode cursor.
The shared plan owner supplies plan_view.lsrk and the Rust converter
shared/adapter/plan_view.rs. The group driver stages the same sources
for both targets. The lead joined build resolves walk as a peer.
The isolated build selects web_active_index from active/auth.lsrk
and the bytecode part of the reader. No plan record is redeclared.

K expands resource inputs and walks command roots and slot sets.
The adapter still supplies the view and cold root lists, proof plan,
module facts and shared capture and alias updates. The event path
asks sibling owners for the row template and reach geometry. K reads
handlers, actions, strings and gesture programs from the plan tables.
The immutable returned bytes become Rust static references in bounded
OnceLock slots. The slots contain only ABI results.

focus_next scans aliases, binding IDs and Str/Return values. It asks
for a lowered string only when an ID binding is present and its code
is more general. focus_path walks all enclosing arms. focus_region
decodes literal ranges and reads scoped expression facts. focus_step
folds each path into a private WebEventsFocus record. The ink reader
uses events_ink_targets and events_ink_view for the corresponding
property and ancestor lookups. K merges ordered snapshot pairs with
local When answers and preserves the sparse guard marker. The adapter
copies those pairs to the plan owner's map.

The two policy readers start with the already parsed application
manifest. A schema-independent transport represents the relevant
Value as a table of tags, offsets, scalar bytes and subtree ends.
Numbers carry eight little-endian bytes for u64, i64 or binary64.
K chooses integer or JSON float spelling and writes the refusal.
JSON numbers exclude NaN and infinities. The separate range check
rejects NaN by class. Both signs of zero have vectors.
K resolves map and sequence fields, checks tags, chooses defaults,
reports refusals and builds the output. The Rust policy containers
retain the resulting eight settings or an immutable table and the
indexes chosen by K. Rust inserts returned rules into the shared set.
Rust derives are used only in the reference comparison. Diagnostic
quoting uses a committed scalar table that is regenerated and checked
with the pinned rustc. NaN range inputs have no valid row count. No
floating-point NaN is compared by payload.

Template and path lookups are linear scans per route. No claim of
parity with Rust's ordered maps follows from disposition timings.
Repeated failed writes can multiply output work in the Rust host.
The lazy haptic protocol consults the plan-wide bindings only when
the marker requests them. The returned name-to-source relation is
materialized as a BTreeMap for the Rust consumer.

## Running the checks

Source the port environment. Set RUST_TREE to the pinned Rust checkout
or supply EXACT3_BASE. The compiler and pins come from LASER, K_PIN
and EXACT3_PIN. The driver uses CARGO_TARGET_DIR for private
copies and LASER_CACHE_DIR for compiler output. Cargo stays offline and
locked. The default check rebuilds the production library, replays the
vectors, regenerates them with the original Rust implementation,
runs generated comparisons, checks binding bypasses, runs the mutation
sweep, and exercises the linked and stock publisher. It writes
evidence.json even on failure. The full check and report compare
linked failures with stock Rust by test name, count and panic site.
They require identical assigned publication and size diagnostics too.
An unmatched failure exits 3. An identical failure set is recorded as
"matches stock failures" and does not earn a rung 3 promotion.
An earlier assertion or driver failure exits 1.

* `./check.sh rung2` runs the same steps through the adapter oracle
  and mutation sweep. It omits the package gate and writes rung2.json.
  `./check.sh rung2-report` verifies saved checkpoints and the mutation
  ledger. Both exit zero on a successful rung 2 check.

* `./check.sh test` runs the three K paths without Cargo.
* `./check.sh harvest` compares freshly recorded Rust vectors with
  oracle/vectors.jsonl. Separate normal and EXACT_CONTROL_AUDIT=1
  builds produce the ordinary and audit-only rows. The harness
  extends tests in scratch only.
* `./check.sh proof` runs the K and binding checks with the Cargo
  dependencies from harvest. `./check.sh bench` rebuilds the production
  archive and records the raw pairs.
* `./check.sh page` compares the five publication paths individually
  and together with the original Rust in one test process. It also
  measures command reachability, focus validation and destructive ink
  separately on the same compiled button plan. It builds
  exact-static-web at opt-level 3, retaining the test profile for its
  dependencies. The separate benchmark build omits the test call
  recorder and the deliberate bypasses. See page-baseline.json.
* `./check.sh mutations` copies sources to scratch. The per-file driver
  `oracle/audit.sh` also accepts one or more source filenames. The
  ledger lists every accepted equivalent change from the last sweep.
  The measured inputs include the compiler pin, source, selected
  replay and reachable helpers, shared and vendored sources, runners
  and result table. Cached measurements must match all inputs. To
  refresh stale results run `./check.sh mutations`. Both report modes
  reject stale measurements. Each sweep uses at most two jobs and
  40 faults per file. The fast stage runs the affected K cases in
  wasm32. Only survivors go to the three other test arms.
  The proof stage also requires a named failing wasm32 assertion
  for each of the 20 independent audit mutations and five extra
  audit-only template changes. See [the response](AUDIT-RESPONSE.md).
* `./check.sh integration` uses the staged library. The linked web
  package replaces only the eight assigned production modules and
  adds library discovery in its private build script. The dependent is
  exact-web-routes-check. The targeted runs explicitly include the
  hourly cases of the assigned files. Their counts overlap the default
  Cargo run. A private wrapper records which test threads invoke K.
* `python3 -B oracle/join_check.py` stages the lead's assembly for
  this group, the lead subset, all landed groups, and a control
  excluding events. Run with TMPDIR under scratch.
* `python3 -B repro/import_control.py` checks whether the lead join
  resolves web_assets_url_for locally. It checks the recorded hashes
  before inspecting the staged imports. See import-control.json.
* `python3 -B repro/active_control.py` runs the lead assembler and Lean
  verification with only active. It records the failing cutpoints on
  each target in active-control.json and returns nonzero on failure.


## Scope of the recorded run

The 22 production K files contain 2,661 lines. The oracle contains
1,887 Rust lines, 1,438 K test lines, 1,365 Python lines, 25 shell lines
and 14 JavaScript lines, plus the check launcher and the vectors.
The adapter has 1,561 additional Rust lines. The provider examples
under repro contain 54 K lines. Generated bindings, dependencies and
scaffolding are excluded from coverage.

Use `./check.sh census` for the two census consumers. Their three
imports and staging signature are checked against the provider's
production files. Both modules import one JSON writer. After staging
the library and linked suite, `./check.sh direct` runs original and
K-backed functions side by side. It requires binding calls within
each comparison, then injects one fault at a time. All 25 public
event functions are replaced individually with the original Rust
implementation. The direct test requires a missing-call failure
even on a byte match. Every tested entry also has a control that
changes the binding result after K returns. Both normal and audit
builds compare generated runtime helpers, row_wire results and
argument spellings. Other generated inputs include route plans,
control names and gesture bytecode. The separate test build uses
a distinct build-script target. `./check.sh repro` runs the provider
examples with the regions and windows
sources and the actual assigned thread trace. It reports the cases
that never entered a binding. The trace examples describe coverage.
They do not count as differential observations.

The default command runs these stages from scratch. The individual
modes allow focused retests during a long full package run. After a
split run, `./check.sh report` verifies the recorded Rust and compiler
pins, host, rustc and production fingerprint before merging results.
An unmatched package failure or an unexplained mutant fails that command.
