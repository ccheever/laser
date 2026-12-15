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
