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
