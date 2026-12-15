# Native tables and presentation

This group owns the two source paths in [coverage.csv](coverage.csv).
The table gives the target interface. Coverage records what has run.

A plan owner lends decoded bindings, text, ancestor links, expressions
and handlers during a call. No borrowed view escapes. Native inspection
owns scratch, dispatch selection, validation and the command map. A session
owns mounted scene storage. Readers stage their updates there and return a
status for publication. The policy builder owns timing, rotation and handle
resolution until it publishes immutable rows in node order. The caller
releases those rows with the plan. On a trap discard unpublished results.

### `src/native_tables.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `native_tables` | `words / tables / targets / admit / readers / scroll` | native |
| `appkit_settings_shortcut` | `cp_native_tables_appkit_settings_shortcut` | native |
| `appkit_window_name` | `cp_native_tables_appkit_window_name` | native |
| `is_alertdialog_role` | `cp_native_tables_is_alertdialog_role` | native |
| `is_popover_command` | `cp_native_tables_is_popover_command` | native |
| `is_popover_hide_action` | `cp_native_tables_is_popover_hide_action` | native |
| `uikit_refuses_popover_root` | `cp_native_tables_uikit_refuses_popover_root` | native |
| `uikit_admits_popover_close` | `cp_native_tables_uikit_admits_popover_close` | native |
| `literal_viewport_cover` | `cp_native_tables_literal_viewport_cover` | native |
| `selection` | `cp_native_tables_selection` | native |
| `selection_for_native` | `cp_native_tables_selection_for_native` | native |
| `NativeTables` | `CpNativeTables` | native |
| `NativeTables::field` | `CpNativeTables.field` | native |
| `NativeTables::viewport` | `CpNativeTables.viewport` | native |
| `NativeTables::title` | `CpNativeTables.title` | native |
| `NativeTables::effect` | `CpNativeTables.effect` | native |
| `NativeTables::dialog` | `CpNativeTables.dialog` | native |
| `NativeTables::dialog_part` | `CpNativeTables.dialog_part` | native |
| `NativeTables::snap` | `CpNativeTables.snap` | native |
| `NativeTables::presentation` | `CpNativeTables.presentation` | native |
| `NativeTables::UIKIT_TEST` | `CP_NATIVE_TABLES_UIKIT_TEST` | native |
| `NativeTables::select` | `cp_native_tables_select` | native |
| `NativeTables::mask` | `cp_native_tables_mask` | native |
| `CommandTargets` | `CpCommandTargets` | native |
| `CommandTargets::record` | `cp_command_targets_record` | native |
| `CommandTargets::resolve` | `cp_command_targets_resolve` | native |
| `CommandTargets::is_empty` | `cp_command_targets_is_empty` | native |
| `Reader` | `cp_native_reader (viewport 2 or title 4)` | native |
| `Field` | `cp_native_field (1)` | native |
| `Effect` | `cp_native_effect (8)` | native |
| `Dialog` | `cp_native_dialog (16)` | native |
| `Part` | `cp_native_part (32)` | native |
| `Snap` | `cp_native_snap (64)` | native |
| `scroll_edges` | `cp_native_tables_scroll_edges` | native |
| `is_refresh_owner` | `cp_native_tables_is_refresh_owner` | native |
| `node_binds_refreshing` | `cp_native_tables_node_binds_refreshing` | native |
| `binding_is_refreshing` | `cp_native_tables_binding_is_refreshing` | native |

### `src/presentation.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `presentation` | `presentation / nodes` | native |
| `Policies` | `ordered ids and CpPresentation rows` | native |
| `Presentation` | `CpPresentation` | native |
| `Presentation::continuous` | `CpPresentation.continuous` | native |
| `Presentation::selection` | `CpPresentation.selection` | native |
| `Presentation::rotation` | `CpPresentation.rotation` | native |
| `Presentation::touch` | `CpPresentation.touch` | native |
| `Presentation::transitions` | `CpPresentation.transitions` | native |
| `Presentation::timing` | `CpPresentation.timing` | native |
| `Presentation::layout` | `CpPresentation.layout` | native |
| `Presentation::background` | `CpPresentation.background` | native |
| `Presentation::depth` | `CpPresentation.depth` | native |
| `Presentation::photo` | `CpPresentation.photo` | native |
| `Presentation::target` | `CpPresentation.target` | native |
| `hears_pan` | `cp_presentation_hears_pan` | native |
| `selects` | `cp_presentation_selects` | native |
| `Presentation::planar_rotation` | `cp_presentation_policy_planar_rotation` | native |
| `Presentation::styled` | `cp_presentation_styled` | native |
| `carries` | `cp_presentation_carries` | native |
| `uses_layout_motion` | `cp_presentation_uses_layout_motion` | native |
| `planar_rotation` | `cp_presentation_planar_rotation` | native |
| `invalid_handles` | `cp_presentation_invalid_handles` | native |
| `resolve` | `cp_presentation_resolve` | native |
| `scale_origin` | `cp_presentation_scale_origin` | native |
| `has_gesture` | `cp_presentation_has_gesture` | native |

The crate-only calls are cp_native_tables_uikit_scene, cp_native_tables_handlers,
cp_native_tables_binding, cp_native_tables_admit, cp_check_sheet,
cp_presentation_android_motion_refusal and cp_presentation_appkit_transition.

## Measurement rule

For the Settings shortcut scan, compare optimized Rust and K on identical
UTF-8 including misses and late hits. Alternate order after warmup and
include a second Rust control. Check every checksum. Report raw samples,
median paired ratio and process peak memory. This isolates the scan and
its ABI cost. It cannot establish integrated performance parity.

## Current ownership

The 886 lines of production K implement the checks, reader decisions,
target map, arithmetic, interaction stack and policy resolution. The
table above names destinations. The default-build adapter has 203 lines
for native tables and 269 for presentation. It still owns const host
descriptors, traversal of plan bindings, projected domains and site facts,
temporary buffer allocation, conversion to Rust errors and publication
as a boxed result. Its replacement modules contain no calls back into
the original two modules. Calls to code, sites, style selection and core
still read those groups' Rust inputs. The host builds and passes the
typed plan. It retains the strings and all publication storage.

The mounted exact_native callback table, the conversion from carried
properties to row inputs, collection of each node's last declared id,
and installation in exact_scene::Sides remain integration work.
The default build exercises the hostless API. The isolated leaf tests
and private K tests exercise native-only behavior separately.
Neither row claims complete ownership or credit for another group's tests.

### Calling the fragments

Use the order in join.txt. The lead supplies the shared schema once.
For standalone builds oracle/join.py includes only the reachable vendor
declarations, with the original definitions in snapshot order. Run
`python3 -B oracle/join.py` from here after changing dependencies. The
committed join fragments omit providers listed in NOTES.md.

* Each binding packs kind in the high half and the wire id in the low
  half. The dispatch result stores mask, host, check and eight reader
  tokens in CpNativeTables order. Absent is 0xffffffff. Check token 51
  enables the joint admission walk. Sheet and admission findings are
  0 accepted, 1 missing binding, 2 missing value, 3 bad transport.
* Carried words use byte spans with exclusive ends. Both offsets equal
  0xffffffff for absence. A field receives markup, capitalization, input
  mode, enter key, autocomplete, autocorrect and spellcheck. Its first
  eleven words follow FieldHints. The disabled mask represents smart
  quotes, smart dashes and text replacement, in low-bit order.
  Reader failures return a property id or a transport or token status.
  Throw away staged rows on failure. An absent reader leaves the row alone.
* Command storage starts with two zero words and a separate byte pool.
  Reserve one end and node pair per unique target. Status 1 denotes
  malformed input, 2 insufficient space. Retry with enlarged storage.
  A lookup returns presence in bit 32 and a full-width node number.
* Give each node a fresh zeroed row of 75 u32 words. Apply styles in
  declaration order. The first 11 words follow CpPresentation, with
  2 for no selection and zero for absent rotation. Relative offsets
  11, 15, 55 and 65 address axis and angle, four ordinary timings,
  layout and background. Timing uses duration, delay, curve, x1, y1,
  x2, y2, stiffness, damping and mass. Float slots carry binary32 bits.
* Resolve takes seven words per node as described in nodes.lsrk and a
  separate event pool. It returns count in the high 32 bits and status
  in the low 32. Consume ids in order only on success. Invalid handles
  use the same return scheme and pairs of node and offending property.
  The caller owns reservation and reclamation for all these slices.

## Running

Use the pinned LASER and LASER_LEAN_CHECK, writable LASER_CACHE_DIR
and CARGO_TARGET_DIR, and RUST_TREE pointing at the unchanged Exact3
workspace. Supply KPORT with compiler-pin and exact3-pin or set the
full LASER_COMMIT and EXACT3_PIN. Use rustc 1.100.1, Cargo with the
offline dependencies, Python 3, Node, and GNU time for the benchmark.

| Command | Work |
|---|---|
| `./check.sh build` | Release static library and bindings from K alone |
| `./check.sh replay` | Three-way replay of stored vectors with private tests |
| `./check.sh differential` | Regenerate and compare Rust answers, replay, verify with Lean, run wasm and targeted faults, write evidence |
| `./check.sh` | All differential checks, release ABI comparisons and both complete Cargo suites, write evidence even on failure |
| `./check.sh bench` | Warm up, alternate nine timed pairs and Rust controls, write baseline.json |
| `MUTATIONS=40 oracle/mutate.sh words` | Sample scan mutations in disposable copies |
| `oracle/mutate.sh targets tables readers scroll admit presentation nodes` | Sample six faults per remaining file |

Integration uses the unmodified workspace and a private source copy in
scratch. It replaces only the two implementations and adds the binding
include and library link. It compares binary and test names, outcomes
and the emitted census SHA-256. A failure on both sides still fails
the command. Logs survive in the reported build directory.

The Rust harness has 610 lines for vectors, 134 for the release ABI
and 32 for the benchmark, separate from the 472 adapter lines.
The replay helpers have 339 lines of K before generated calls. See
research.md for what each comparison covers and what it cannot show.
