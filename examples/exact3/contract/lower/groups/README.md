# Grouped lists and cells

This group follows [the lowering plan](../PLAN.md). Function names in the table omit
the cl_ prefix. Shared record names describe the logical values.
The wire carries their fields as tags, indices or borrowed rows. The mappings below cover this group. See
coverage.csv for the per-file rungs and evidence.json for the checks.

| Rust path and item | K name | Ownership |
|---|---|---|
| cells::sectioned, rows | cells_sectioned, cells | K walks region edges, decides vertical layout and opt outs from expanded attributes. |
| disabled_look::free_reads, styled | disabled_look_free_reads, disabled_look_styled | K owns the lexical scope walk and compares reads in the disabled and paint expressions. |
| row_look::ROW_LOOK, look, yielded | CL_ROW_LOOK, row_look, row_look_yielded | K selects surviving attributes. The new element reuses unchanged fields of the source generation. |
| grouped::declaration_arms | grouped_declaration_arms | K inserts unique owner pairs from both declaration streams. |
| grouped::STYLES, MARK, style | CL_GROUPED_STYLES, CL_GROUPED_MARK, grouped_check | K selects the style or first refusal with source occurrence. |
| grouped::row_separator, button_context, unsheet, split | grouped_row_separator, grouped_button_context, grouped_unsheet, grouped_split | K partitions in input order, discards control marks and removes prefixes. |
| grouped::covers_viewport, list_rows, grouped_choice, side_rows, Lowerer::class_with_sides | grouped_covers_viewport, grouped_list_rows, grouped_choice, grouped_side_rows, grouped_class_with_sides | K owns defaults, branch selection and shorthand expansion. Tags and styles own row and expression services. |
| grouped::ClassRows { rows, without_inherited, cx }, expand, own | ClClassRows projections for grouped_section and grouped_column | The external class and inheritance callbacks supply ordered rows. The bridge maps their Rust Option and Cow results to borrowed lists. K selects section rows, padding and layout refusals. |
| grouped::sections, symbol, accessory, row | grouped_sections, grouped_symbol, grouped_accessory, grouped_row | K validates section order, resolves icons and lays out cards and rows. |
| grouped::actions::ACTION_MARK, mark, said, action_cell, disclosure | CL_GROUPED_ACTION_MARK, grouped_mark, grouped_said, grouped_action_cell, grouped_disclosure | K chooses action, disclosure and link ink. |
| grouped::cell::lines, text_stack, standard, text_lines, one_line, stacks, column, over, Stray, stray_label | grouped_cell, grouped_text_stack, grouped_standard, grouped_text_lines, grouped_one_line, grouped_stacks, grouped_column, grouped_over, ClStray, grouped_stray_label | K owns traversal frames, label selection and column decisions. |
| grouped::inputs::Field, column_row, input_type, switch, field_kind, field_beside_label, text_field, hidden | ClField, grouped_column_row, grouped_input_type, grouped_switch, grouped_field_kind, grouped_field_beside_label, grouped_text_field, grouped_hidden | K chooses field and visibility, case folds ASCII. |
| grouped::lines::stack_of_lines, subtitle, stack_lines | grouped_stack_of_lines, grouped_subtitle, grouped_stack_lines | K chooses line margins, text defaults and subtitle structure. |
| grouped::messages::stray_message, label, text_label, folds, fold_label | grouped_stray_message, grouped_label, grouped_text_label, grouped_folds, grouped_fold_label | K chooses diagnostics, tests arm ownership and builds folded choices. |
| grouped::native::native_rows, margins_said, native_row | grouped_native_rows, grouped_margins_said, grouped_native_row | K selects native insets, widest expression and height. |
| grouped::shadow::part, mark, keeps, class_rows, is_shadow, moves_to_card, card, transition, check_animations | grouped_shadow_part, grouped_shadow_mark, grouped_shadow_keeps, grouped_shadow_class_rows, grouped_is_shadow, grouped_moves_to_card, grouped_card, grouped_transition, grouped_check_animations | K owns the split and animation policy. Keyframes lend declaration rows. |
| grouped::title::title_button, title_face | grouped_title_button, grouped_title_face | K selects title occurrence and defaults. |
| grouped::value::boxed, sized, grows | grouped_boxed, grouped_sized, grouped_grows | K decides growth, wrapper range and movement of sizing rows. |

The lowering job owns the input and output generations, including text,
source spans, expression IDs, instance IDs and attribute payloads. Synchronous
K calls borrow them. Indices are u32. CL_NONE denotes absence. The caller
reserves destination capacity and publishes only a successful prefix.
Temporary K storage expires at return. A trap abandons unpublished work.
The oracle and runtime adapter count as scaffolding.

## Boundary and joining

Use sources.txt in the parent join. The group shares the frozen types
and calls the tags, styles and assets implementations. The 41 color, motion,
number and schema dependencies under vendor match the parent. The nine
additional libm files match base snapshot 007.
The integration-facing entry cl_groups_query takes an operation number,
one borrowed occurrence tree and a private byte destination. The separate
cl_grouped_accessory export accepts just a symbol. The op numbers in
dispatch.lsrk are local to this adapter.

Each occurrence has an exclusive end, the start of its children, a tag
and UTF-8 bytes. Both offsets are absolute little-endian u32. Child lists
have their own occurrences. A caller must supply the operation's checked
syntax shape. K checks byte boundaries and UTF-8. It skips subtrees by
end and preserves source order by visiting the body. K owns work stacks,
choice tables, lookups, text and edit decisions. Publication uses the
returned prefix. CL_NONE on a byte-producing operation discards the
candidate and requests more space. Scalar operations can use CL_NONE
for absence. CL_NONE-1 rejects a malformed projection. CL_NONE-2
reports an internal storage refusal on the affected operations. Neither
is retried. The adapter bounds byte replies and checks allocations.
A failed ABI contract aborts the infallible Rust call before publication.

Rust keeps the surrounding AST, executable class providers, expression
handles, source spans, materialization of Rust enum values and the
unported caller's swipe routing. The row and section adapters decode
edits in order and request the named providers. They keep no cache of
Rust answers. Callback errors end the walk at the failing call.

## Reproduction

Set LASER, LASER_LEAN_CHECK, K_PIN, EXACT3_PIN, RUSTUP_TOOLCHAIN
and RUST_TREE as specified by PORTING.md. Supply CARGO_TARGET_DIR and
LASER_CACHE_DIR to reuse build outputs. The defaults use a temporary
directory when the caller supplies only the shared environment.
Run ./check.sh. The report is CARGO_TARGET_DIR/lower_groups/evidence.json.
The group check preserves existing checkout files. The lead stages a
private copy without evidence.json and receives a new file there too.

The driver stages a private lower crate and lockfile. Cargo uses the
pinned Rust checkout with --locked --offline. The reference harvest
instruments method boundaries. The integrated build replaces production
bodies and omits the extra fixture modules. The generated bindings record
successful calls. The check requires hits in both unmodified suites
and every dispatch operation across those suites and the fixtures.
Operation zero in binding_traces denotes the separate accessory export.
The comparison build perturbs 33 installed answers and restores ten
original bodies after their K calls. A separate test build inside the
integration stage pairs every installed operation with its original
Rust function. It changes each native reply in turn and checks the
materialized result. For each operation a second compiled variant
discards that result and returns Rust's. The gate requires the exact
discard diagnostic for each variant. See oracle/entries.py and the
installed_entries field in evidence.json.
oracle/installed.sha256 pins the reviewed production replacements in the
isolated lower crate. Review generated changes before updating these hashes.

* oracle/cases.tsv holds direct projections with Rust answers. The last
  field is a dash for an empty output. oracle/vectors.txt holds the
  independent accessory answers.
* oracle/plans.tsv holds K edit programs from the comparison fixtures.
  These are regression snapshots. The independent oracle compares
  ordered hashes of the complete materialized syntax or diagnostic
  against Rust before accepting those programs.
* oracle/generated.rs uses the pinned crate directly. It compares
  generated accessory names, nested wire inputs, symbol aliases with and
  without an icon context, both
  transition projections and animation refusals with K. A separate
  recursive reader validates byte boundaries and UTF-8. The syntax
  producer remains responsible for the shape of each typed operation.
  These comparisons have no floating-point result. The adapter passes
  bit payloads unchanged. No comparison relies on a NaN payload.
* Unset RUST_TREE and run ./check.sh k for a K-only build, Lean,
  three-arm replay and Wasm. ./check.sh bench measures paired accessory
  calls and combined process peak RSS.
* ./check.sh refresh produces candidate cases.tsv and plans.tsv in the
  build directory. ./check.sh harvest produces candidate vectors.txt.
  Compare candidate files before replacing any saved answers.
* ./check.sh mutate runs the seeded kmutate sample. Specific filenames
  can follow mutate. ./check.sh regressions retests the original misses.
  ./check.sh bypass skips each generated binding and then checks the
  corpus comparator with a missing reply for every operation.
  ./check.sh live replays the extra fixtures with the built library.
  Run the Cargo phases serially within a target.
* The default check validates the saved mutation sample against source,
  reruns six regression mutations and seeds 86 fresh result faults.
  ./check.sh all additionally repeats the per-file sample in scratch.
  oracle/mutation-inputs.json indexes the historical sample rows by the
  commit recording them, the complete contract/lower tree and compiler
  pin. These hashes document the archived inputs. The default run does
  not count a saved sample as a new mutation run.

The 2,232 top-level K lines exclude vendor and scaffolding. The adapter
directory holds 1,452 lines including its installer and comparison cases.
Other oracle sources total 1,947 lines, excluding stored vectors.
Generated bindings and the borrowed parent adapter fragments are build
inputs outside these counts.
