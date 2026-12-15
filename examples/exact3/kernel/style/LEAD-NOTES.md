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
