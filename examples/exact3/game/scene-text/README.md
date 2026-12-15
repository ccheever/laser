# Scene text

The port targets the native authoring tool in Exact3's game workspace.
The table defines the intended interface. [Coverage](coverage.csv) distinguishes
implemented calls from planned ones. The Rust package remains the reference.

## Interface and ownership

K borrows UTF-8 byte windows for one call. A range is a pair of u32 offsets
into its owner's bytes. Counts of work and byte charges are u64. An ordinary
refusal carries its position, text and spent work. A trap discards the whole
unpublished job. The caller releases returned buffers. Local arenas die on
return. The host supplies argument and file bytes and performs requested I/O.

| Rust public surface, including reexports | K counterpart | State owner |
|---|---|---|
| VALUE_NESTING, ENTITY_NESTING, INCLUDE_DEPTH, EXPANSION, WORD, TYPE_SEGMENTS, TYPE_PATH, KEY_SEGMENTS, REFERENCE_KEYS, PATHS_HELD, ROWS_HELD, NEAR_PER_BYTE | ST_ prefix on the same names | Immutable limits |
| Pos (line, col), Fault (id, message, at, expected, nearest, fix), Diagnostic (file, pos, fault), Display | StPos, StFault, StDiagnostic, st_diagnostic | Per-file diagnostic arena |
| Seed and each variant | StSeed, one discriminant per variant in declaration order, zero for absent | Development invocation |
| Work (tokens, values, probes, nodes, near, joined), Handle (file, pos, path, kind) | StWork, StHandle | One check, including the nearest-name and row budgets |
| Verdict (digest, diagnostics, parts, work, assets), report, check, check_seeded | StVerdict, st_report, st_check with seed | Checker publishes ordered diagnostics and parts together |
| Desc (description, digest), read, read_counted, read_seeded | StDesc, st_read with read counter and seed | Description owns node and suffix indexes |
| Desc::node, hz, short, type_name, members, fills | st_node, st_hz, st_short, st_type_name, st_members, st_fills | Borrow description |
| PartKind (Scene, Prefab, Table, Looks), CheckedPart (kind, name, entities, paths, rows, uses, node) | StPartKind, StCheckedPart | Verdict owns parts in creation order |
| CheckedEntity (key, parent, components), CheckedUse (key, part, parent, before, record) | StCheckedEntity, StCheckedUse | Part owns creation order, parent and inclusion edges |
| Checked (bytes, holes, offsets, fields), Field (tag, bytes, holes), Hole (Ref, Param) | StChecked, StField, StHole | Value checker charges bytes before append and refunds refused rows |
| Unwritable (Path, Value, Missing, LeftOut, Grows, Variant, Step, Refused), Refusal (path, why, refusals), code, Display | StUnwritable, StRefusal, st_code, st_refusal | Edit job owns refusal and failed candidate |
| Rewritten (file, text, span, was), canonical_path, value_at, rewrite | StRewritten, st_canonical_path, st_value_at, st_rewrite | Edit job publishes checked replacement only |
| BakeWork (instances, shape_nodes), bake, bake_counted, bake_within, bake_schema_within | StBakeWork, st_bake with schema and expansion credits | Bake owns shape memo, expanded rows and counters |
| bake_seeded, bake_uncharged, bake_empty_expanded_counted, bake_variants_scanned_counted, bake_schema_unchecked | st_bake with development options | Same job, explicit seed |
| shape, look_part, look_rust | st_shape, st_look_part, st_look_rust | Shape builder and separate look publication |
| BakedLooks (description, checksum, rows), digest, LookBytes (row, key, bytes, spelling) | StBakedLooks, st_digest, StLookBytes | Look part owns canonical rows |
| command, command_seeded, command_between, command_seeded_between | st_command with seed and between request | Command owns staging and cleanup, host performs operations |
| resident, resident_seeded | st_resident with seed | Session owns description cache and ordered request frames |

Use `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR,
RUST_TREE, EXACT3_PIN and K_PIN in the port environment. Use `./check.sh bench`
for paired canonical path measurements including result allocation.
