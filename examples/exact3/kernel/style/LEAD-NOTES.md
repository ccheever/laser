# Style integration

Every writer may start against the declarations in types.lsrk and the
interfaces in PLAN.md. Use the group directory from GROUPS.tsv. The lead
will record compiler failures, requests and decisions here under the
directory name. The lead supplies the pixel parser and the final join.

## Integration

The schema digest includes style/build.rs, build/codec.rs,
src/style/calc/{wire,parse}.rs, src/style/relative.rs,
src/style/relative/wire.rs, src/style/grid.rs, src/style/grid/parse.rs
and src/wire/codec.rs. Editing a hashed input in an overlay broke
wire_codec_bytes_and_schema_digest_move_as_one_snapshot. Keep those
inputs unchanged for exact-schema. Compile the adapters from separate
paths in the disposable style workspace. Keep the original tests
and digest literal. The lead build adapter uses k_build.rs and k_build/.

## Shared errors

KsError.domain is 1 for style-domain errors, 2 for decode errors and 3
for value errors. Tags are zero-based declaration ordinals within each
domain. The row holds a StyleId, PropId, OpCode or directory index.
Use detail for an EnvRefusal or outer motion error ordinal. Keep counts
and the first and second numeric arguments in needed and available.
A nested property, easing or spring ordinal goes in needed. Borrow any
static message separately for the lifetime of the call. The lead owns
ks_decode_error_from_style_domain_error and ks_error_format.

## Patch and transfer interface

The lead supplies ks_style_props_apply_patch, ks_style_props_clear,
ks_style_props_clear_authored, ks_style_props_cleared_mask and
ks_style_props_copy_rows. See the README for the four-word masks
and commit order. The rows and wire writers can use these directly
in the combined build. Keep relative-row transport and payload
operations separate from the decision about which IDs to copy.

For changed_mask, supply the outcomes of relative and typed comparisons
only for the pending IDs K returns. See diff.lsrk for the phases.
For shared scalar word tables use ks_rows_bind, ks_rows_set and
ks_rows_at from blocks.lsrk. The slot index belongs to one table and
never transfers to a different table. Release a hold by binding to
0xffffffff. Retain the typed payload before publishing a reference.

## Environment calls

See environment/NOTES.md for the wire layout and caller retry protocol.
The calc owner can pass decoded identifiers to ks_env_named, including
the real number of supplied indices. Keep the link bit separate. Preserve
the binary64 result of ks_env_resolve_wide until adding the pixel offset.

## Shapes and paths

See shapes/NOTES.md for the two shape tables, segment layout and
required caller storage. The shared build now includes svg_parse_d.
A second SVG consumer should add any missing roots to the provider
selection. Avoid a second copy of this parser in the joined source.

## Provider selection

shapes/oracle/provider.py selects the color and SVG providers
together. Add roots and whole vendor paths in the consuming
group's oracle/inputs.py. For other consumers add the group name
to the provider's input list. Keep the import in the focused
runner too. The resulting combined source must have only one
declaration per name.

## Group tests

Use oracle/reference.inc for Rust helpers shared between the
fixed example and a generated comparison. oracle/generated.py
can define generated(cargo, ex, stage, env). Put the comparison
in a temporary example inside ex, call the original Rust and
the candidate bindings with env and remove that example before
the original tests. Keep all candidate logic in the K sources.

## Shared Comparison expressions

[SEAMS.tsv](SEAMS.tsv) uses full file sizes. Its rows overlap.
[NEEDS](NEEDS.md) identifies dependencies supplied by other crates.
[EXPORTS](EXPORTS.md) defines stable imports. The entries below
address the comparison dependency only. Authored text, concurrent
interning and lifetime management across threads still require the
corresponding owners.

### environment

Import KsComparisonPool and KsComparisonView from shared/records.lsrk.
Import ks_comparison_new, ks_comparison_insert, ks_comparison_find
and ks_comparison_inputs from shared/comparison.lsrk. In
style/cells.rs use the resolved snapshot with ks_calc_value on the
two percentage bases instead of separate Comparison::value calls.
In style/env.rs use the dependency flags for root_font_readers.

### calc

Use the same two records from shared/records.lsrk and insert, find,
remove and inputs with the ks_comparison_ prefix from
shared/comparison.lsrk. Project each resolved preorder tree once.
This replaces per-query boxing in style/calc/mod.rs and lookup
in style/calc/substitute.rs. Feed accepted trees from
style/calc/parse.rs and style/calc/wire.rs to insert after canonical
validation. Keep fallback text separately until substitution.

### grid

Use the records in shared/records.lsrk with ks_comparison_insert,
ks_comparison_find and ks_comparison_inputs in shared/comparison.lsrk.
In style/grid/parse.rs publish accepted calculation requests by key.
In style/grid.rs take the rem flag from the stored tree for reads_rem.
The track array owns the keys through its last read.

### lengths

Use the records in shared/records.lsrk with ks_comparison_find and
ks_comparison_insert in shared/comparison.lsrk. Replace the borrowed
FontMath tree in style/relative.rs with its key. After the typed
row guard and wire validation in style/relative/wire.rs, install
the decoded tree under the same identity before committing the row.

### rows

Use the records in shared/records.lsrk with ks_comparison_find and
ks_comparison_inputs in shared/comparison.lsrk. Read a resolved
Dimension::Compare in style.rs by key and pass the selected preorder
pairs to ks_calc_value. style/css.rs can feed the same span to the
expression printer when available. Preserve the authored source for
a text entry.

### svg

In svg/shape.rs substitute the dimension first, then use the
shared/records.lsrk view and ks_comparison_find from
shared/comparison.lsrk for the numeric radius query. Keep an
undefined result distinct from a zero radius.

### wire

Use the records in shared/records.lsrk with ks_comparison_insert
and ks_comparison_find in shared/comparison.lsrk. In wire/codec.rs
install validated trees after decoding and select them before
encoding. In row_json.rs borrow the selected range for the CSS
writer. Neither lookup bypasses canonical validation.

## ColorValue

For each group below import KsPackedColor, KsColorTable,
ks_color_pack, ks_color_table, ks_color_set, ks_color_get,
ks_color_find and ks_color_valid from shared/color.lsrk. Use the
[layout and lifetime rules](EXPORTS.md#authored-colors). Packing
preserves IDs and motion lanes without resolving them.

### gradients

Use ks_color_pack and ks_color_set on the selected source and the
solid average in gradient/placed.rs. ks_grad_publish in
gradients/publish.lsrk supplies the returned stop list and requests
resolution when needed. In gradient.rs replace the per-stop Rust
color vector with the same table, retaining the color registry and
the interpolation method through the last lookup.

### colors

In style/profiled.rs and style/wide.rs return the packed ID when
interning. In style/wide/marks.rs and style/wide/reclaim.rs read
tags 4 and 6 through ks_color_get before tracing and remap IDs with
ks_color_set. Keep mark and retirement state in the registry.

### roles

In style/roles.rs and style/roles/session.rs replace stored
ColorValue overrides, fallback pairs and reported values with
table indices. Resolve the role or platform tag on lookup and
replace entries with ks_color_set on session updates.

### effects

In style/border.rs, style/shadow.rs, style/stroke.rs and
style/symbols.rs store the packed color beside each accepted
layer. Use ks_color_get for projection and ks_color_find when
sharing a color table. Preserve the absence bit separately.

### svg

In svg/filter.rs and svg/mod.rs retain paint and effect colors
through ks_color_set. Select with ks_color_get before the filter
or paint resolver runs. An absent paint is distinct from RGBA zero.

### rows

In style.rs use ks_color_pack for ColorValue and ks_color_get for
row reads. Dispatch appearance and override queries by the returned
tag, leaving registry access to the corresponding owner.

### tree

In style_tree.rs capture packed local and inherited colors with
ks_color_set, then read the live prefix for cascade comparisons.
Retain the registry snapshot through the final reader of the tree.

### wire

In wire/codec.rs decode into ks_color_pack and ks_color_set after
validating the wire discriminant. In row_json.rs and wire/codec.rs
read through ks_color_get and dispatch to the appropriate writer.
A packed ID is local to its registry and cannot be sent as a color.

## Contract consumers

[The request ledger](shared/consumers.tsv) preserves the coordinator's
listed dependencies, even if a consumer subsequently advances its own
coverage. The SEAMS.tsv waiting totals include those paths. The local
coverage ledgers continue to count only kernel/style. Consumer files
can need several operations and must be counted once in the total.
Column remains a schema type. The kernel owns scale::evaluate and
the mapping from column order to the schema. The two shadow entries
share the same 209-line consumer.

## StyleValue

For contract/lower, rows, calc, environment, grid, lengths, effects
and tree use the value entry in shared/vendor.py. Import
ks_style_value_store, ks_style_value_read and ks_style_value_find in
place of Rust StyleValue arrays for the waiting rows in SEAMS.tsv.
Use ks_style_validate on the substituted input before publishing
the typed link and ks_style_css to emit its spelling. Keep the
existing grammar for a requested codec. See EXPORTS.md for statuses.

### tree and contract/cli

Use the tree entry in shared/vendor.py. Stage operations using
ks_style_op_set and ks_style_tree_apply, then expose roots with
ks_style_tree_root in bake/mod.rs and bake/tree.rs. Keep the
existing ks_tree_apply per-operation behavior in style_tree.rs.
The caller requesting atomic batches publishes only on success.

### lengths and contract/lower

Import ks_scale_column, ks_scale_lookup, ks_scale_evaluate and
ks_scale_all from the scale entry of shared/vendor.py. Use these
for the column loop and first failure in collection.rs and scale.rs.
In style/scale.rs call the evaluator after applying custom overrides.
Keep custom substitution and environment-dependent units separate.

### properties_text and contract/cli

The mono entry from shared/vendor.py exposes the measurement body
from mono_text.rs. In bake/layout.rs import ks_monospace_measure
and call with offers 2, 1, then 0 for a known width or 1 otherwise.
The layout host retains the original paragraph and text runs.

### lengths and contract/cli theme scopes

Use the theme entry in shared/vendor.py. In style/theme.rs and
bake/tree.rs, store the ks_theme_bind result through child emission
and call ks_theme_restore on success and on failure. Keep both
table IDs live in the emitter. The emitter owns the context.

### effects, colors and contract/lower

Use the shadows entry in shared/vendor.py. In scale.rs pass each
column's substituted text to ks_shadow_link and report the first
failure with ks_shadow_reason. In style/shadow.rs store the typed
rows through their final CSS read. In style/wide/marks.rs use
ks_shadow_find to address the retained color spans.

## StyleProps

Use [the property snapshot](EXPORTS.md#styleprops-snapshots) in
shared/props.lsrk. Keep a whole snapshot per immutable view of
KsStyleProps. The shared fields and masks use StyleId bit order.

### rows and storage

Read the declaration ordinal, handle and raw bits via ks_props_find.
Set the written flag separately when projecting a patch or explicit
unset. Never substitute the written mask for the set mask. The finite
scan reserves a pending row per masked ID, requests its value from the
source and stops at the first refusal. All releases follow that scan.

### environment, lengths, grid and calc

A relative source outlives the projected dimension. Preserve the
relative, environment and comparison owners alongside the snapshot.
Use ks_props_clone for a temporary basis and keep mutations local.
The grid handle retains the typed list including empty or repeated
tracks. No borrowed reference should survive replacement of its owner.

### colors, roles and svg

Store payload handles to the existing authored color tables. Include
unmasked defaults when walking color-bearing rows for a sweep.
Keep the underlying registry entries marked until every snapshot
using those entries has been released.

### properties_text, wire and tree

Use an independent clone while composing inherited or effective rows.
An emitter may drop its child clone without touching the parent.
Wire readers can distinguish explicit unset with flags equal to 2.
A shared snapshot supplies references to composite values. It leaves
serialization, reference counting and typed patch application with
their existing owners.

## Dimension

Use [the dimension table](EXPORTS.md#dimensions) to retain a typed
value. Its tag is the enum ordinal in types.lsrk. The packed wire
tag and environment response codes have different meanings.

### environment, calc and lengths

Borrow an immutable projection while resolving a basis or checking
a container. Keep the comparison map for the same snapshot. A u32
index into that map need not equal the u64 comparison identity.
Reacquire the pool view if another insertion compacted the buffer.

### rows and wire

Keep both raw words on Calc and the proportion as authored on
Percent. A hold of a Compare row also holds the backing tree.
Translate wire tags explicitly. A failed constructor leaves the
previous contents in place.

### svg

Use Points and Percent on authored Length conversion. For viewport
reads the same projection also carries raw Calc bits. Resolution
of an environment or comparison value borrows its existing owner.

## Scoped color resolution

### lengths, roles, rows and contract/lower

Use [the resolve entry](EXPORTS.md#theme-role-or-color-conversion-for-contractlower)
to create and populate a table before binding. ks_theme_color takes
the current emitter context by edit and restores its parent. Pass
the StyleId when the value must be admitted by a property. Preserve
the returned name bit and value span even on failure. Paint readers
may use the borrowed platform, wide or profiled text to prepare a
registry entry. A resolved token does not trigger a second lookup.
For the canonical spelling of a role key use ks_theme_role_named.

## Computed direction and font size

### tree, properties_text and contract/cli

Use [the computed entry](EXPORTS.md#stylenoderefcomputed_row-for-contractcli)
with the same slots the staged graph published. Materialize the
four-word projection when the receiving view's resolved local style
and start candidates are ready. Lend the pair once for both reads.
A wire ID needs ks_style_node_ref_find first. A caller with the
one-based slot can use ks_style_node_ref_lend. The two-u32 call in
the CLI reproducer requires argument labels. The named call
`ks_style_node_ref_computed_row(node:,property:)` passed compilation.
Keep the header and the returned direction together for layout.

## Group handoff

The current assignments are in GROUPS.tsv. Retain the existing
coverage, focused checks, Rust examples and mutation cases in each
directory. For storage see the root ledger and PLAN.md. No other group
has to wait on its dependencies to start.

Environment, rows, effects, lengths, calc, svg and tree can import
KsEnv and KsRect from shared/types.lsrk with the operations from
shared/environment.lsrk. Use ks_environment_new for defaults and
ks_environment_grid to publish a held span. Do not reuse that range
while a computed node, calculation or viewport still reads from it.

## Importing group types

The [group type index](EXPORTS.md#group-type-index) covers the
style-owned data in the waiting ledger. Use each record from the
file linked there. The layout client checks all fields across imports.
The soft dependencies in GROUPS.tsv do not restrict independent builds.

Storage and rows use KsRows for each separate retained block.
Calc, grid, environment and lengths share KsRelativeEntry, KsEnvTerm
and KsCalcNode. Colors and roles have separate tables for reported
colors, wide slots and their holders. Keep thread identity at scope
boundaries. Properties and text share KsPropList with tree. Keep
KsDecorationSpan for named UTF-16 ranges and KsSpan for byte ranges.
Shapes, timelines, svg, effects and gradients retain their own lists
and their referenced records through serialization. Wire borrows all
of these tables while its cursors run. Provider types remain in NEEDS.md.

## Decisions at aa4e82d684 on compiler 3214567e

I reviewed the available group notes. No request changes the frozen
layout. The 142-record client and both joined library targets passed.
These decisions apply to the combined build and to sibling imports.

| Group | Decision |
|---|---|
| storage | Use the root ledger, keep the digest inputs unchanged and use the shared relative operations for copy, equality and resolved transfers. |
| environment | Use KsEnv, KsRect and the separate pool and view in shared/records.lsrk. The joined run at 463ab86fdb covered the cells request. |
| calc | Keep the preorder u64 pairs, operand counts and absent flag. The Comparison owner retains the same node order. |
| shapes | Select svg_parse_d and the segment provider once with shapes/oracle/provider.py. |
| timelines | Keep the five-word interface and retain the lent text for as long as the result is live. |
| colors | Keep both five-word halves with all channel bits. Reuse the common num, color and SVG definitions. |
| roles | Use the existing immutable schema ROM and color rows. Keep the two light and dark pairs distinct. |
| grid | Retain eight-word placements and decode identifiers before token classification. Allocate scratch as described in grid/NOTES.md. |
| svg | Use the shapes provider and the additional declarations from svg/oracle/inputs.py. Preserve borrowed fragment text. |
| gradients | Keep gradients/oracle/inputs.py alongside the shapes provider for interpolation, lines and scalar math. |
| effects | Select sc_rotation and base_read_decimal from the unchanged vendors once. Retain the environment and SVG prerequisites. |
| properties_text | Keep the schema font and text selection. Supply the current column at each metric query. The property map keeps its value handles. |
| lengths | Reuse the metric and ramp ROM. Import the relative module for ks_relative_copy, ks_relative_equal, ks_style_props_pixels and ks_style_props_set_resolved. Replace the retained-row loop and resolved copy decisions. |
| wire | Keep the codec and relative wire digest inputs untouched. Use the existing motion declarations, ks_len_read and ks_len_encode. |
| rows | Keep the ordering after wire. Use the row_json projection and the schema provider's sc_next and sc_has. Alter only forwarded.rs inside the disposable build. |
| tree | Keep all graph prefixes together. Use the relative module to publish resolved values without replacing the authored unit. |

The [relative protocol](EXPORTS.md#relative-rows-and-stylepropsset_resolved)
applies to storage, lengths and tree. Use the original unit ordinals in
KsRelativeEntry. The length parser's compact wire order is separate.

## Public parser helpers

### lengths

Select `grammar_ops` with `variables` for `ks_theme_scan`,
`ks_theme_insert` and `ks_theme_admits`. The internal `ks_len_*`
functions are private in a generated K import.

### gradients

Select `grammar_ops` with `gradient_ramp` for `ks_gradient_header`,
`ks_gradient_read_stop` and `ks_gradient_finish`. The corresponding
`ks_grad_*` declarations are private. EXPORTS.md shows the buffers.

## Named callback imports

From the style directory run `python3 -B shared/vendor.py out/api.lsrk MODULE ...`
once with your module names. Import the listed functions from that single file.
Use the same arena and payload owners as the group type index in EXPORTS.md.
Published means a group can replace the indicated callback in its K path.
The group's coverage ledger records which Rust calls still need an adapter.

### calc

- From `calculation` import `ks_calc_parse_dimension` for `calc::parse_dimension`, `ks_calc_substitution` for `calc::substitution`, `ks_calc_environment_lookup` for `calc::environment_lookup`, `ks_calc_canonical_reparse` for `calc::canonical_reparse`.
- From `byte_keys` import `ks_intern_weak_upgrade` for `intern::Weak_upgrade`, `ks_intern_equal` for `intern::Eq`, `ks_intern_hash` for `intern::Hash`.

### colors

- From `projection` import `ks_style_props_row_projection` for `StyleProps::row_projection`.
- From `paint` import `ks_color_fallback` for `ColorValue::fallback`, `ks_wire_parse_color` for `wire::parse_color`.
- From `wide_values` import `ks_wide_lookup` for `wide::Lookup`, `ks_wide_available` for `wide::available`, `ks_wide_settle` for `wide::Settle`.
- From `borders` import `ks_border_color_publication` for `border::color_publication`.

### effects

- From `paint` import `ks_color_parse_light_dark` for `ColorValue::parse_light_dark`, `ks_color_reference_css` for `ColorValue::reference_css`, `ks_color_wire_text` for `ColorValue::wire_text`, `ks_color_resolve` for `ColorValue::resolve`, `ks_color_fallback` for `ColorValue::fallback`.
- From `borders` import `ks_border_color_publication` for `border::color_publication`.
- From `effect_link` import `ks_effects_grammar_link` for `effects::grammar_link`, `ks_effects_picker` for `effects::picker`.
- From `entry_parsers` import `ks_shadow_parsers` for `shadow::Parsers`, `ks_space_parsers` for `space::Parsers`, `ks_backdrop_parse` for `backdrop::Parse`, `ks_symbols_linked` for `symbols::LINKED`, `ks_stroke_parse` for `stroke::Parse`.

### environment

- From `projection` import `ks_style_props_row_projection` for `StyleProps::row_projection`.
- From `insets` import `ks_env_hooks` for `Env::Hooks`, `ks_env_region_substitution` for `Env::region_substitution`, `ks_env_root_font_readers` for `Env::root_font_readers`.
- From `calculation` import `ks_calc_substitution` for `calc::substitution`, `ks_calc_environment_lookup` for `calc::environment_lookup`.

### gradients

- From `paint` import `ks_color_parse_light_dark` for `ColorValue::parse_light_dark`, `ks_color_reference_css` for `ColorValue::reference_css`, `ks_color_wire_text` for `ColorValue::wire_text`, `ks_color_resolve` for `ColorValue::resolve`.
- From `role_sheet` import `ks_roles_theme_css` for `roles::theme_css`.
- From `wide_values` import `ks_wide_lookup` for `wide::Lookup`.
- From `gradient_ramp` import `ks_gradient_resolved_with` for `gradient::resolved_with`, `ks_gradient_linked` for `gradient::LINKED`, `ks_gradient_interpolated_with` for `gradient::interpolated_with`.

### grid

- From `projection` import `ks_style_props_row_projection` for `StyleProps::row_projection`.
- From `calculation` import `ks_calc_parse_dimension` for `calc::parse_dimension`, `ks_calc_expression_lookup` for `calc::expression_lookup`, `ks_calc_canonical_reparse` for `calc::canonical_reparse`.
- From `grid_wire` import `ks_grid_check_decode` for `grid::check_decode`, `ks_grid_check_encode` for `grid::check_encode`, `ks_grid_parsers` for `grid::Parsers`.
- From `validation` import `ks_rows_nested_finite` for `RowValue::nested_finite`.
- From `insets` import `ks_env_root_font_readers` for `Env::root_font_readers`.

### lengths

- From `paint` import `ks_color_parse_light_dark` for `ColorValue::parse_light_dark`.
- From `resolve` import `ks_theme_color` for `theme::resolved`.
- From `projection` import `ks_style_props_row_projection` for `StyleProps::row_projection`.
- From `calculation` import `ks_calc_parse_dimension` for `calc::parse_dimension`, `ks_calc_expression_lookup` for `calc::expression_lookup`.
- From `relative` import `ks_style_props_set_resolved` for `StyleProps::set_resolved`.
- From `insets` import `ks_relative_unit_px` for `relative::unit_px`, `ks_metrics_override` for `metrics::override`.
- From `scale` import `ks_scale_evaluate` for `scale::evaluate`.
- From `variables` import `ks_scale_substitute` for `scale::substitute`, `ks_theme_measurement` for `theme::measurement`, `ks_theme_recorded` for `theme::recorded`.
- From `box_controls` import `ks_control_metric_lookup` for `control::metric_lookup`.
- From `family` import `ks_typeface_stack_lookup` for `typeface::stack_lookup`.

### properties_text

- From `projection` import `ks_style_props_row_projection` for `StyleProps::row_projection`.
- From `box_controls` import `ks_control_metric_lookup` for `control::metric_lookup`.
- From `font_rows` import `ks_mono_from_style_rows` for `mono_text::FromStyleRows`.

### roles

- From `paint` import `ks_color_parse_light_dark` for `ColorValue::parse_light_dark`, `ks_color_reference_css` for `ColorValue::reference_css`, `ks_color_wire_text` for `ColorValue::wire_text`, `ks_color_resolve` for `ColorValue::resolve`, `ks_color_fallback` for `ColorValue::fallback`, `ks_wire_parse_color` for `wire::parse_color`.
- From `role_sheet` import `ks_roles_theme_css` for `roles::theme_css`, `ks_roles_unbound` for `roles::unbound`.
- From `insets` import `ks_metrics_override` for `metrics::override`.

### rows

- From `paint` import `ks_color_parse_light_dark` for `ColorValue::parse_light_dark`, `ks_color_resolve` for `ColorValue::resolve`, `ks_color_fallback` for `ColorValue::fallback`.
- From `resolve` import `ks_theme_color` for `theme::resolved`.
- From `projection` import `ks_style_props_row_projection` for `StyleProps::row_projection`.
- From `grid_wire` import `ks_grid_check_decode` for `grid::check_decode`, `ks_grid_check_encode` for `grid::check_encode`, `ks_grid_parsers` for `grid::Parsers`.
- From `insets` import `ks_env_hooks` for `Env::Hooks`, `ks_env_region_substitution` for `Env::region_substitution`.
- From `calculation` import `ks_calc_substitution` for `calc::substitution`.
- From `validation` import `ks_rows_nested_finite` for `RowValue::nested_finite`.

### shapes

- From `effect_link` import `ks_effects_grammar_link` for `effects::grammar_link`, `ks_effects_picker` for `effects::picker`.
- From `entry_parsers` import `ks_corner_linked` for `corner::LINKED`.

### storage

- From `projection` import `ks_style_props_row_projection` for `StyleProps::row_projection`.
- From `relative` import `ks_style_props_set_resolved` for `StyleProps::set_resolved`.
- From `build_files` import `ks_build_file_requests` for `build::file_requests`.
- From `dispatch` import `ks_diagnostic_arguments` for `fmt::Arguments`, `ks_diagnostic_stderr` for `stderr::lock_and_write`.
- From `equivalence` import `ks_style_props_typed_equality` for `StyleProps::typed_equality`.

### svg

- From `paint` import `ks_color_parse_light_dark` for `ColorValue::parse_light_dark`, `ks_color_reference_css` for `ColorValue::reference_css`, `ks_color_wire_text` for `ColorValue::wire_text`, `ks_color_resolve` for `ColorValue::resolve`, `ks_color_fallback` for `ColorValue::fallback`.
- From `validation` import `ks_rows_nested_finite` for `RowValue::nested_finite`.
- From `insets` import `ks_env_region_substitution` for `Env::region_substitution`.
- From `effect_link` import `ks_effects_grammar_link` for `effects::grammar_link`, `ks_effects_picker` for `effects::picker`.
- From `geometry` import `ks_svg_resolve_property` for `svg::resolve_property`, `ks_svg_dash_scale` for `svg::dash_scale`.

### timelines

- From `animation` import `ks_timeline_grammar` for `timeline::Grammar`.
- From `arc_ranges` import `ks_range_resolver` for `AnimationRange::resolver`, `ks_range_opposite_zero` for `RangeName::opposite_zero`.

### tree

- From `projection` import `ks_style_props_row_projection` for `StyleProps::row_projection`.
- From `relative` import `ks_style_props_set_resolved` for `StyleProps::set_resolved`.
- From `insets` import `ks_relative_unit_px` for `relative::unit_px`.
- From `computed` import `ks_style_node_ref_computed_row` for `StyleNodeRef::computed_row`.
- From `tree` import `ks_style_control_start` for `StyleTree::control_start`.

### wire

- From `projection` import `ks_style_props_row_projection` for `StyleProps::row_projection`.
- From `paint` import `ks_color_reference_css` for `ColorValue::reference_css`, `ks_color_wire_text` for `ColorValue::wire_text`, `ks_wire_parse_color` for `wire::parse_color`.
- From `grid_wire` import `ks_grid_check_decode` for `grid::check_decode`, `ks_grid_check_encode` for `grid::check_encode`.
- From `calculation` import `ks_calc_expression_lookup` for `calc::expression_lookup`.
- From `insets` import `ks_env_hooks` for `Env::Hooks`.
- From `validation` import `ks_wire_motion_validation` for `wire::motion_validation`.
- From `wire_mask` import `ks_wire_patch_reserved_bits` for `wire::patch_reserved_bits`.

## Decisions at 9103dc16d5 on compiler 3214567e

The joined production build passed for native and wasm32 with Lean in
48 seconds after removing four completed paths from the waiting lists.
All 16 group directories have landed. The storage writer keeps its
directory. The lead released the overlapping claim in 28fd386599.

### calc

`KS_JOINED_CHECK=1 ./check.sh` from calc in a clean archive completed
its K control, then failed with `AssertionError` at
`oracle/receipts.py:39` on `controls.json`, “mutation inputs changed”.
Both receipts name compiler SHA-256 186e554daaeb9cffe1b709dc592352acc1be75ccd4596d87d33afccf681a7d35.
The executable here hashes to 831042dc085cfce907e04baa807a417e388d91a514e6abae69d55e71b9a39abe.
The pin agrees. The core and action bodies and generated tests agree.
The inputs differ for oracle/writers.py, shared/records.lsrk, the paint,
projection, relative and tree entry points and tests, and motion vendor files.
Please provide a local replay of affected controls on mismatched inputs.
Keep the pin and the full vendor digest. Hash the shared declarations
actually selected in each focused replay so unrelated new clients can land.

Use the preorder pairs and local immutable pool as proposed. Keep the
source text alive through the row conversion. A text key is the original
byte span. A CSS reprint cannot substitute for it. Keep the generic Arc,
Weak, hash, equality and final-drop carriers in the host until K can ask
the host for each completion. Hold the lock until publication or retirement
has checked the identity. A borrowed K snapshot does not give Rust a
stable Node reference. Keep the slice limit explicit and refuse oversized
sources before truncation. A windowed token reader needs a separate
u64 cursor, token origin and end-of-source bit. The frozen layout stands.

### environment

`python3 -B environment/oracle/sweep_state.py` fails at line 40 under
Python 3.9.6. For env.lsrk the observed Counter has 40 refused entries.
The expected Counter also has an explicit SURVIVED key of zero.
Python 3.9 considers them unequal. Use `counts == +Counter(...)` to
omit zero counts on the expected side, or compare both counts and reject
any unexpected keys. The same issue affects units, snapshot, names,
session, readers and resolve. Verify the full manifest after the fix.

Removed cells.rs and recounted env.rs at 936 lines. Keep the strict
grid publisher and the detached input for inconsistent grids. Retain
the 0xffffffff term sentinel and initialized, strict and warned states.
Use calc's borrowed projection. For the grid walk take both comparisons
and successive repetitions while the owning snapshot is pinned.

### storage

The aggregate now uses storage/coverage.csv for those twelve paths.
The generator fixture keeps its existing name. Use the checked space
requests and refuse an oversized image before allocation. A segmented
image also needs cross-segment span reads. No narrowing is permitted.
Use the target-specific basis fixture and both zero tie policies.
The shared parser still needs offset, field, expected kind and reason
across unknown-value skips. Keep the stock error carrier on failure.

Use the projection import above and the relative selector for
ks_style_props_set_resolved. Keep a source loan through each read.
Select `hold_rows` for K-owned blocks of child handles. Use
`ks_typed_rows_set` to detach and retain the new children and
`ks_typed_rows_bind` to share a block or retire its last hold.
Use separate tables for ordinary, cold, rare and animation rows.
See [child holds](EXPORTS.md#shared-blocks-of-typed-child-handles).
Include `block_pool` and `byte_keys` for field storage. Create the
new stream with `ks_row_payload_create`, install its index and release
the temporary child hold. `ks_row_payload_retire` releases the nested
comparison IDs after the last child hold drops. See the [storage
contract](EXPORTS.md#child-field-storage) for pending spans and lock scope.
For with_rows pin the host Arc, detach the edited block, acquire all
replacement children and stage kept colors and relative handles before
changing either mask. Roll back the staged holds on failure. Keep
unaffected rare and cold holds. Direct DerefMut edits must be synchronized
before another projection. Use `equivalence` for the 20 inherited children. Pass typed
field loans to `ks_inherited_typed_delta` for the compact mask.
See [typed row equality](EXPORTS.md#typed-row-equality) for the layouts.
Keep strong holds on the actual payload owners and any FontMath
comparisons throughout the loan. The group adapter still owns those
references. Keep the schema facade for the owner requests in NEEDS.md.

## Style field access

### colors, environment, grid, lengths, properties_text, rows, storage and tree

Select `field_ids` for the vendored schema's StyleId and StyleMask
queries. `ks_style_field_id` replaces host bit validation and codec
lookup. `ks_style_field_mask`, `ks_style_field_has`,
`ks_style_field_edit` and `ks_style_field_next` cover masks and traversal.
Use `ks_style_field_select` for changes by physical storage block.
See [field IDs and masks](EXPORTS.md#style-field-ids-and-masks).
These operations borrow the existing provider. The schema crate
still owns the public types and the Rust reexports.

## Retaining relative comparisons

### storage, lengths and rows

Select `font_math`, `block_pool`, `hold_rows` and `byte_keys` for
the sorted relative allocation. `ks_relative_payload_create`
consumes the storage merge and pins every selected FontMath ID
before publishing. `ks_relative_payload_row` returns the unit and
raw factor and `ks_relative_payload_identity` returns the comparison
identity from the retained table. Use storage's unit codes here.
The relative equality selector expects Rust declaration order.
See the [mapping](EXPORTS.md#retained-relative-rows) before moving
a unit between the two. The integrated Rust adapter still lends
its host Comparison objects. Do not pass an identity from a
different interner into the K owner.

## Inherited rows in the combined overlay

### storage

In the disposable joined build the storage template now calls
`typed_child::different` for every child instead of comparing the
source fields in Rust. The [field projection](oracle/adapter/typed_child.rs)
writes the active scalar words and borrows comparison IDs through
the call to `ks_style_props_typed_equality`. Keep the existing
`ks_storage_delta` for inline values. The 80 paired projections in
`shared/oracle/equivalence.rs` must still match both changed masks.
When the group adapter consumes the same loan protocol, remove the
temporary template replacement from the root join.

## Rust overlay at 38c6a9cebf

### environment

The clean stock tests passed. The integrated cargo test for
exact-kernel-style failed with E0061 in src/style/env.rs:659 and
src/style/cells.rs:70. At environment/oracle/env.rs:219 replace
`super::calc::bridge::flattened(n, None)` with
`super::calc::bridge::flattened(n)`. At environment/oracle/cells.rs:51
the old `flattened(node, Some(env))` requires sampled environment
leaves. Use the same call to `cell_tree(node, env)` as in the
[combined adapter](oracle/adapter/cell_tree.rs) once calc exports
it. Dropping the environment argument there would retain zero
payloads for defined insets. Until the writers update their adapters,
the root join binds the old call sites in the scratch crate.

### calc

The flattened function in calc/oracle/bridge.rs:115 accepts only a
node, which is correct for a dependency scan. Please export
`pub(crate) fn cell_tree(n: &Node, env: &Env) -> Vec<u64>` beside
it for the cell reader. The [root adapter](oracle/adapter/cell_tree.rs)
borrows fields selected by ks_calc_dependencies and passes them to
ks_calc_resolve. Preserve the missing-operand marker on status 2.
Let the environment writer know when both functions are available.

## Handoff at 2eb275736a

### contract/cli

Vendor `computed` through shared/vendor.py for the published
[StyleNodeRef operation](EXPORTS.md#stylenoderefcomputed_row-for-contractcli).
The two parameters of `ks_style_node_ref_computed_row` and the four
projection words per slot remain unchanged. The CLI request accounts
for 632 lines and the local tree accounts for 1,052. All 96 CLI cases
matched, including loans from different ancestors. Each of the two
altered providers failed all 96.

### shapes

Accepted the completed clip, shape and corner rows. Their six private
dependencies now have no waiting users and are marked adopted. Keep
the current shared SVG segment provider and the published layouts.
The other waiting lists exclude the completed paths. The cells row
was removed in the preceding integration.

### storage

The twelve rows live at the root and the storage header remains
empty. The combined ledger is aggregate.csv. The root now installs
`bind_resolved` after the relative adapter. It keeps the sampled
cell-tree operation for the older environment call because unsampled
insets would lose their values. The generator and runtime validation
claims are separate. The parent inventory references the storage
writer's 20 refused basis faults, with no second sweep.

Use `hold_rows` and `block_pool` for acquiring, detaching, rolling back
and releasing child blocks. Use `font_math` for the sorted allocation
and comparison identities, `projection` for row loans, `equivalence`
for typed comparisons and `field_ids` for schema queries. Keep the
host Arc alive across the whole exclusive callback. Commit the
detached result after the last mutable borrow ends and discard it on
refusal. A live DerefMut cannot be mirrored by a previous K snapshot.
The typed Rust reexports and schema input beyond one slice remain open.

### environment

Keep the strict publisher and detached inconsistent grids. The two
new projection records are private to the projection. KsEnv remains
unchanged. The single remaining path is env.rs at 936 lines.

### calc

Keep the preorder words and stable borrows. Use the original byte
range for unresolved text. The codec request from validation still
requires the receiving row converter for a generated setter, including
relative entries and the held comparison. Keep the dynamic conversion
in the adapter until that reply is available. A user-defined hash,
equality, weak upgrade and last-drop observation must be completed
by the host with the registration pinned. The lookup and retirement
decisions stay in K. The shared parser still requires one source
slice. Preserve the over-limit refusal before narrowing.

## Clean group checks at 6ab7165a73

### environment

The joined check still stops in environment/oracle/sweep_state.py:40
under Python 3.9.6. At line 58, `observed=manifest()` raises
`AssertionError` on the Counter comparison. Compare explicit refused
and survivor counts, including their zero values, and reject unknown
keys. Then verify the receipts against the updated num provider.
Please keep the checks on saved trials and the joined replay.

### calc

The host digest adjustment is present. The joined command still stops
at calc/oracle/receipts.py:92 calling verify_inputs at line 47 on
controls.json with `AssertionError: mutation inputs changed`.
The differing inputs are oracle/writers.py, shared/records.lsrk,
32 linked source files, 32 shared oracle files, four motion files
and three num files. Compare the complete focused K unit including
each fault, its client and the scripts used to reject it. Preserve the
original digests for historical trials. Refresh the affected checks
on changed programs before publishing a new receipt. The compiler
pin alone cannot validate the changed inputs. See the full names
in the calc output of the combined evidence.
