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
| `CommandTargets` | `targets.lsrk` branch and leaf rows, plus key handles | native |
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

The eight implementation files contain 1,104 lines of K. K selects the
reader slots, requests the properties and domain facts, validates the
values, formats public reader errors and directs scene insertion. It owns
the compressed binary trie, including the minimum node per name. It selects
declarations and builds ordered policies, including interaction, gesture
stack, timing, layout, rotation and handle decisions. Each comparison follows
the indexed path to one stored key. A second walk locates a split when
inserting a distinct key.

The adapter lends storage and projects typed data from the original
plan, code, sites, core, scene and selection owners. It calls their
accessors and converts K replies to the required Rust types, including
enum tags, static diagnostic names, Admission counters, side-table
insertions and boxed policies. It reserves key handles and two rows before
publishing a trie split. No call goes back into either replaced module. The
session and scene retain their objects and release them at retirement.
The K build uses the shared schema and committed dependencies. Every
mode checks the vendor tree against the checkout’s base snapshots.

The Rust constructor and mask accessor remain const. Before compiling
the adapter, oracle/config.rs runs the release K library for all 256
masks with and without scene admission. Its output supplies both tables. The adapter binds
those slots to typed forwarding functions. The probe compares every
mask and public callback presence with the original const constructor.
The default, exact_core_no_std and exact_native plus exact_scene_admission
probes count calls through generated bindings for each runtime observation.
All compare to unmodified crate modules. A separate run substitutes
a fallback at each entry and must change just that answer. The two const
controls omit the generated table result.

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
  cp_native_property enumerates requests. cp_native_mounted returns a
  property id or status in the low word and a publication bit above it.
  cp_native_error returns the required byte count on a short buffer.
  The FieldHints bridge reproduces even writes made before an error.
  Publish scene rows only on success. An absent reader leaves the row alone.
* The shared CpCommandTargets descriptor has two u32 fields. The
  adapter passes the trie rows directly. No aggregate size goes into
  that descriptor. Command storage starts with a zeroed four-u64 root
  and a key store.
  Each leaf holds a key handle and a node with a presence bit at 32.
  Each branch names the first differing byte, a bit mask and two child
  indices. Start at the root with a zeroed three-word split and call
  cp_command_targets_next with the byte at the requested offset or an
  empty view. At the leaf compare aligned chunks in order with
  cp_command_targets_compare. A difference returns 1 and specifies a
  split. Replay the walk with that split for insertion. Record status
  0 updates a duplicate, 1 installs the initial leaf, 2 appends the
  old row and the new leaf at the reserved indices, 3 rejects invalid
  transport. A miss returns zero. The bridge lends at most 64 KiB of
  a key at a time. Chunk boundaries may split a UTF-8 scalar.
* Give cp_presentation_build 75 u32 words per node. It resets the rows. Apply styles in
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
* Timing results compare NaNs by class. All other floating-point
  comparisons use exact bits, including the sign of zero. The generated
  comparison runs one million rounds at seed 0x607a8d44. It also tries
  every Unicode scalar and rejects malformed UTF-8 before parsing.

## Running

Use the pinned LASER and LASER_LEAN_CHECK, writable LASER_CACHE_DIR
and CARGO_TARGET_DIR, and RUST_TREE pointing at the unchanged Exact3
workspace. Supply K_PIN and EXACT3_PIN from the port environment. Use rustc 1.100.1, Cargo with the
offline dependencies, Python 3.9+, Node and the system time tool for the benchmark.

| Command | Work |
|---|---|
| `./check.sh build` | Release static library and bindings from K alone |
| `./check.sh replay` | Three-way replay of stored vectors with private tests |
| `./check.sh differential` | Regenerate and compare Rust answers, replay, verify with Lean, run wasm, targeted faults, math and release ABI comparisons, write evidence |
| `./check.sh` | All differential checks and both complete Cargo suites, write evidence even on failure |
| `./check.sh bench` | Warm up, alternate nine timed pairs and Rust controls, write baseline.json |
| `MUTATIONS=40 oracle/mutate.sh words` | Sample scan mutations in disposable copies |
| `MUTATIONS=12 oracle/mutate.sh targets readers scroll presentation nodes` | Sample twelve faults per file |
| `MUTATIONS=10 oracle/mutate.sh tables admit` | Sample ten faults per file |

Integration uses the unmodified workspace and a private source copy in
scratch. It replaces only the two implementations and adds the binding
include and library link. It compares binary and test names, outcomes
and the emitted census SHA-256. A failure on both sides still fails
the command. Logs survive in the reported build directory.

The Rust scaffolding includes 628 lines for vector harvesting, 598 for
generation, 268 for the main probe, 48 for no-std, 30 for dispatch, 75
for libm, 134 for the release ABI and 32 for benchmarking. The adapters
contain 298 lines for native tables, 284 for mounted calls, 90 for the
command store and 319 for presentation. The K replay helpers have 648
lines before generated calls. These counts do not contribute to
coverage. See research.md for limits.
