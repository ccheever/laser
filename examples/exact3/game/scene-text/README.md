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
| Seed and each variant | StSeed in the design, currently projected into flags per call | Development invocation |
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

## Implemented boundary

The table above is the design, including proposed names. The callable ABI
today is the following subset. The remaining public types and entry points
still have Rust owners. Use [coverage.csv](coverage.csv) to distinguish a
runtime call from a full file replacement. Rung 3 on a partial file applies
only to the named operations.

| Module | K entries and state | Retained by the adapter or Rust |
|---|---|---|
| lex | st_lex advances a scalar cursor, indentation, nesting, spans and an ordered fault arena. Token tags, position words, decoded string payloads and faults share one result buffer. | Retry on a short window, project tags and UTF-8 ranges into the private Rust token type. |
| parse, grammar | st_parse owns cursor, nesting stack, preorder tree, recovery and joining charges. st_grammar_fault and st_key_fix produce the text. st_span and st_alone decide value extent and single-value acceptance. st_is_key and st_is_ident expose the name grammar. | Supply token text and cumulative ends, reify the returned tree as typed Rust values for subsequent Rust callers. |
| near | st_near_init, st_account and st_candidate manage the six state words and distance arena. st_some_of formats the list, st_offer_limit bounds it. | Near retains its seed, Cell and winning string reference between calls. Rust iterates caller-owned candidates. |
| value | st_digits, st_decimal, st_ticks and st_float return magnitudes, fraction status and IEEE bits. | Shape walk, field semantics, signed range and unit messages, reference and parameter holes, turns, colours and final Checked bytes. |
| desc | st_envelope, st_structure, st_names and st_listed_path validate integrity, graph edges, maximum depth, name ceilings and path charges. Core content checks command extents. | Decoding, Description storage, suffix directories and name resolution. |
| edit | st_canonical_path, st_trim, st_locate and st_splice decide path spelling, steps, insert locations, separators and candidate bytes. | File iteration, ambiguity checks, construction of Refusal and validation against the full scene. |
| scene | st_cycles owns iterative DFS, cycle edges, postorder and visit charges. st_chain formats a bounded chain. | Declaration, key and component lookup, expansion, references, tables, fault assembly and verdict ownership. |
| bake | st_emitting and st_shape_size own transitive emission and exact wire-size memoization. st_digest hashes a description and encoded look rows. | Resolving names, constructing shapes, expanding instances and holes, sorting schemas and tables, encoding and publishing the bundle. |
| describe, development, inspect | st_default renders quoted and colour defaults. st_command_split and st_command_reply frame commands. Core content validates the declared bytes. st_canonical and st_field_start project tuning values. | Member walk, variant lookup, context, equality, control descriptions and JSON assembly. |
| lib | st_diagnostic writes one complete diagnostic. Numeric limits are in types.lsrk. | Typed Fault, Work and Verdict, report assembly and the public check entry. |
| command, resident | st_args admits options. st_publish selects the next late publication request. st_session drives header, request, write and flush transitions. st_header, st_payload, st_end_mark, st_inline, st_refresh and st_quote implement framing, inline descriptions, cache choice and escaping. | The process boundary, handles, callback execution, storage, locking and staging details, requests to the checker, error policy inside host operations and reply assembly. |

A parser row is five u32 words. A value has a tag, first token, exclusive
token end, optional field token and exclusive subtree end. An absent token
uses u32::MAX. Part and entity rows have explicit close events. A fault
restores the last committed row boundary before replacing the failed
line. The tape is private to a call. Only pass tapes, token boundaries,
graph edges and state blocks produced by their corresponding owners.
The ABI is for trusted adapters. It is not a wire format for clients.

## Reproduction

Run from this directory with the port environment in scope. The reference
tree is the directory containing game, and both tool pins must refer to
the checked out versions. Cargo is offline and locked. The default run
generates a new directory under CARGO_TARGET_DIR and leaves its logs
there, including failures and negative controls. Node runs the Wasm path
comparison. The Darwin compiler driver uses the SDK linker.

* `./check.sh k` checks the vendor copies and builds Lean native and Wasm
  without the Rust tree.
* `./check.sh replay` tests all committed vectors in the three Laser arms.
* `./check.sh record` regenerates the vectors intentionally. Review changes.
* `./check.sh diff` checks regenerated Rust answers, generated families,
  replay, and targeted mutations without integrating.
* `./check.sh measurements` runs the two explicitly ignored release tests
  separately. A successful run writes oracle/measurements.json.
* `./check.sh` adds a fresh scratch integration of scene-text and Lantern
  Isle, records actual calls and negative controls, and writes evidence.json.
  It includes the separate measurement receipt when pins and K source match.
* `./check.sh bench` prints seven optimized Rust/K pairs for the path workload.

The 2,397 lines of differential and build scaffolding include check.sh,
the top-level Rust, Python, K and Node files under oracle. Integration
adds 1,032 lines in oracle/adapter and 146 lines of vendored core adapter
source. These counts exclude generated bindings, vectors, logs, provider
implementations and documents. None is credited as ported Rust.

## Development switches

Seed remains a Rust enum. Instead of exporting a discriminant that could
be mistaken for a capability, the adapter projects the following switches
only at the boundaries that consume them. Release builds disable them.

| Rust variants | Current owner |
|---|---|
| NulIgnored, WordsUnbounded | st_lex booleans |
| NamesUnchecked, SegmentsUnbounded, ValueNestingUnchecked, EntityNestingUnchecked | st_parse flag bits 0 through 3. SegmentsUnbounded is also a parameter to st_is_key. |
| SpanShort, InsertBare, FieldAnywhere | st_span and st_locate |
| NearPastTwo, NearUnbounded, RowsUnbounded | st_near_init flag bits 0 through 2 |
| DurationProduct, F32ThroughF64 | st_ticks and st_float |
| ChainCollected | st_cycles |
| AssetsBeforeSceneStage, DescriptionHeld | st_publish and st_refresh |
| FirstOnly, KeysPerLevel, ParentInPath, LinearKeyScan, IdsInScenesAlone, SceneIncludeRoot, IncludeDepthUnchecked, ExpansionUnchecked, CyclesByPath, PathsUnbounded, WidestScanned | Rust checker |
| CapacityAtField, DurationUnchecked, SignOnUnsigned, ColourOfFour, TurnThroughF64, TurnNotFinite, VariantTransparent, UnderscoreAnywhere, PathByFieldsAlone, SeqWithoutCount, SuggestionUnsigned, ParamTagOfPlace | Rust value checker |
| FirstListed, ListedByNode, EndingBeforePath, ListRebuilt, EndingsCopied, LongNamesRead | Rust description and name indexes |
| WrittenBeforeChecked, DirectoryEntryError, BundleUnlocked, DirectBundleWrite, StageBesideDestination, BroadStagingCleanup, EmptyParentAsIs | Rust host operations |
