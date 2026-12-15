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
