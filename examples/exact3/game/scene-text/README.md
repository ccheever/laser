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
| lex | st_lex and st_lex_page advance a scalar cursor, indentation, nesting, spans and an ordered fault arena. Token tags, position words, decoded string payloads and faults share each page. K commits a StLexCursor only after a complete page fits. | Loan whole UTF-8 windows, retry requests for more input or output and unpack rows with absolute byte spans. |
| parse, grammar | st_parse owns cursor, nesting stack, preorder tree, recovery and joining charges. st_grammar_fault and st_key_fix produce the text. st_span and st_alone decide value extent and single-value acceptance. st_is_key and st_is_ident expose the name grammar. | Supply token text and cumulative ends, reify the returned tree as typed Rust values. More than u32::MAX tokens or joined bytes gives an unavailable parse result. |
| near | st_near_init, st_has_seed, st_account and st_search own six state words, admission, distance, winner bytes and requests for candidates. st_some_of and st_offer_limit bound and format suggestions. | Loan storage, advance the lazy iterator on request and return a Rust String. |
| index | StKey carries byte ranges and numeric keys for st_order, st_bound and st_range. These operations rank the original rows and search the permutation. | Project strings, lend space and put the typed payloads at their returned positions. |
| value | st_bind assigns fields and default slots, reports duplicate and unknown keys and counts probes. st_digits, st_decimal, st_ticks, st_float and st_color return magnitudes, fraction status, IEEE bits and srgb8 channels. | Shape walk, field decoding, signed ranges, unit messages, reference and parameter holes, turns and final Checked bytes. |
| desc | st_envelope, st_structure, st_names and st_listed_path validate integrity, graph edges, depth, name ceilings and path charges. st_type renders types and st_fit directs compatibility descent. st_register deduplicates full paths and indexes endings in the same pool. Core content checks command extents. | Decoding, Description storage, component lookup and selecting a search mode. |
| edit | st_edit_next directs checking, file iteration, candidate construction and publication. st_canonical_path, st_trim, st_locate, st_splice, st_tuning, st_ambiguity and st_refusal implement the edit operations. | Lend files and candidate buffers, request qualified names from Desc, call scene::check and materialize the result or refusal. |
| scene | st_scene_keys owns ID buckets, spelling conflicts and first owners for parts, table rows and expanded paths. st_order ranks input files, faults and handles. st_cycles owns iterative DFS, cycle edges, postorder and visit charges. st_chain formats a bounded chain. st_expand and st_path_charge compute depth, expansion, widest child and storage limits. | Part payloads and component lookup, path materialization, references, tables, fault assembly and verdict ownership. |
| bake | st_table computes FNV IDs, ranks, inverse permutation, offsets and packed values. st_order ranks parts, tables and look rows. st_emitting and st_shape_size own transitive emission and wire-size memoization. st_bake_charge admits schema and row bytes. st_digest hashes a description and encoded look rows. | Resolving names, constructing shapes, expanding instances and holes, schema assembly, encoding and publishing the bundle. |
| describe, controls | st_display traverses StDisplay and StProperty slices with a K stack and emits the full shape object. st_default renders quoted and colour defaults. st_transparent, st_member and st_control select fields and render control objects. st_field_next schedules postorder visits and tracks source inheritance. st_hints, st_fragments and st_describe write metadata, lists and full rows. | Look up tools, decode defaults, select effective text, project the graph, hold pending strings and reparse field text on request. |
| development | st_dev_select, st_catalog, st_command_split, st_admit, st_topic and st_command_reply drive tool and variant lookup, catalog output, admission, topic and payload. Core content checks the declared bytes. | Project names, forms and tags. Service parse, field check and command validation requests. |
| inspect | st_scan owns row and side selection, lookup, failure and equality short circuit. st_visit directs nested visits. st_canonical, st_field_start, st_subpath and st_projection write tuning paths and JSON. st_same compares checked values including hole and field projections. | Project typed rows, service lookup requests, invoke value and member visitors and project checked data including failure state. |
| lib | st_work charges a shared StWork record. st_diagnostic, st_fault_text and st_report write faults, fixes and ordered reports. Numeric limits are in types.lsrk. | Public Fault, Work and Verdict, public check entry and field storage. |
| command | st_args admits options. st_directory drives directory iteration and UTF-8 file reads. st_publish, st_lease and st_files request lock, staging, callback, cleanup and publication steps. | Service std::fs calls, prepare assets, hold guards, perform filesystem calls and map errors. |
| resident | st_session drives header, request, write and flush transitions. st_header, st_payload, st_end_mark, st_inline, st_refresh and st_quote implement framing, inline descriptions, cache choice and escaping. st_verb routes operations, st_diagnostics emits diagnostic arrays, st_baked_fields encodes part bytes and digests, and st_response writes checked, baked and refused replies. st_change_next drives edit requests and charges actual calls. st_change renders read, rewrite, splice and edit results. | Own the description cache, issue calls to the mixed checker, select the bake operation and supply file and edit payloads. |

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
prints the new scratch directory under CARGO_TARGET_DIR on the first
line. All outputs stay there, including command logs, failures and negative
controls. Review new receipts before copying them to the checkout.
Node runs the Wasm path comparison. The binary size and artifact hash can
vary with the toolchain and host. Compare wasm_artifact.paths_sha256 across machines. It covers
the actual lengths and bytes returned for the committed inputs.
The Darwin compiler driver uses the SDK linker.

* `./check.sh k` checks the vendor copies and builds Lean native and Wasm
  without the Rust tree.
* `./check.sh samples` checks archived sweep tables and compares their
  input hashes with the checkout. Changed inputs mark a run historical.
  Historical counts never supply the directed mutation result.
* `./check.sh replay` tests all committed vectors in the three Laser arms.
* `./check.sh record` regenerates and replays the vectors under scratch vectors/.
* `./check.sh diff` checks regenerated Rust answers, generated families,
  replay, and targeted mutations without integrating.
* `./check.sh measurements` runs the two explicitly ignored release tests
  separately. A successful run writes measurements.json in scratch.
* `./check.sh` adds a fresh scratch integration of scene-text and Lantern
  Isle, tests blocked calls and replaced answers, and runs both release
  measurements. It writes evidence.json and measurements.json in the
  scratch directory.
* `./check.sh bench` prints seven optimized Rust/K pairs for the path workload.

The directed mutation check shares unchanged K declarations in one
native build. Each change has a private copy of the affected functions
and their callers through the relevant tests. The driver runs the
original before the changed version, stops on the first wrong result
and identifies the witness. A build error or trap fails this check.
A matching oracle/seeded.json reuses the measured results. The key
covers the compiler pin, joined source, vendors, K tests, top-level
Python scripts and vectors. The full check rebuilds the Rust probes and
consumers independently. Remove the receipt in a disposable copy to force a fresh run.
The scratch differential.json saves the results before integration.

For a changed module, run this from the crate directory. Substitute the
module stem in the file name and in both commands.

```sh
kmutate controls.lsrk --root . \
  --fast 'python3 -B oracle/mutate.py controls' \
  --run 'python3 -B oracle/mutate.py controls --arms' \
  --seed 8 --jobs 1 --max 40 --timeout 360
```

The driver joins the changed file with the declarations needed by its
callers, runs boundary probes and replays their committed answers through
a native ABI harness. Surviving changes run the same probes and vectors
on optimized native, sanitized native and Pilot. A compiler rejection, runtime error or mismatch
all produce a nonzero exit. A runner exceeding twelve seconds is
inconclusive. See [mutation-survivors.tsv](mutation-survivors.tsv) for
equivalent changes across samples.

The numeric grammar rejects named NaNs and infinities by class before
conversion. Decimal conversion cannot produce a NaN. Compare accepted
values bit for bit, including signed zeros. Conversion overflow has its
own refusal. The quaternion computation in Rust is outside this claim.

The full check validates the inventory against the source bytes and
requires runtime traces for the replay counts. It also blocks each
observed binding in turn and requires a test failure. A second control
changes the answer after a successful call and requires a named test to
fail. For example, the acceptance suite must fail when the lexer returns
K's valid stream for empty input. See [the audit response](AUDIT-RESPONSE-6.md)
for the original dropped-answer reproduction. A separate temporary consumer checks exact table bytes, nonzero work and the declared field shape. It runs after the unchanged suites and contributes no cases to their counts. Its successful run must fail independently for a changed st_table, st_work or st_display result.
The checked-in required.txt and the binding calls in adapter source
both set requirements for the trace. A temporary module in the scratch
crate exercises st_is_ident, st_default, st_quote and st_lex_page before and
after installing the adapter. It also checks a nested control with inherited
and written values. The quoting test distinguishes null from an empty
string and exercises escaping across output retries. The module is
absent during stock tests.
See [round three](AUDIT-RESPONSE.md) for the dependency refresh and parser bound.
See [round two](AUDIT-RESPONSE-7.md) for the large lexer
vectors, edit generator, private controls and release timing policy.
The optional 49-line large-file comparison under oracle/limits takes
the scratch directory printed by a successful K build. Run
`python3 -B oracle/limits/over4g.py "$BUILD"` with RUST_TREE set.
This separate comparison needs about 8 GiB of resident memory.

A separate recursive Rust model checks the K traversal on a million
trees. Use the directory printed by `./check.sh k` for BUILD.

```sh
ST_ABI="$BUILD/abi/st.rs" rustc --edition=2021 -O oracle/limits/traversal.rs -Lnative="$BUILD" -lstatic=st -o "$BUILD/traversal"
"$BUILD/traversal"
```

The 5,921 lines of differential and build scaffolding include check.sh,
the top-level Rust, Python, K and Node files under oracle. The optional
checks under limits and samples add 119 and 38 lines respectively. Integration
adds 3,069 lines in oracle/adapter including the required binding
list and 162 lines of vendored core adapter source. These counts exclude
generated bindings, vectors, logs, provider implementations and documents. None is credited as ported Rust.

## Development switches

Seed remains a Rust enum. Instead of exporting a discriminant that could
be mistaken for a capability, the adapter projects the following switches
only at the boundaries that consume them. Release builds disable them.

| Rust variants | Current owner |
|---|---|
| NulIgnored, WordsUnbounded | st_lex booleans |
| NamesUnchecked, SegmentsUnbounded, ValueNestingUnchecked, EntityNestingUnchecked | st_parse flag bits 0 through 3. SegmentsUnbounded is also a parameter to st_is_key. |
| SpanShort, InsertBare, FieldAnywhere | st_span, st_locate and st_splice |
| NearPastTwo, NearUnbounded, RowsUnbounded | st_near_init flag bits 0 through 2 |
| DurationProduct, F32ThroughF64, ColourOfFour | st_ticks, st_float and st_color |
| ChainCollected, IncludeDepthUnchecked, ExpansionUnchecked, PathsUnbounded | st_cycles, st_expand and st_path_charge |
| AssetsBeforeSceneStage, DescriptionHeld | st_publish and st_refresh |
| LinearKeyScan, IdsInScenesAlone | st_scene_keys flag bits 0 and 1, with Rust still providing the domain and IDs for other lookups |
| FirstOnly, KeysPerLevel, ParentInPath, SceneIncludeRoot, CyclesByPath, WidestScanned | Rust checker |
| CapacityAtField, DurationUnchecked, SignOnUnsigned, TurnThroughF64, TurnNotFinite, VariantTransparent, UnderscoreAnywhere, PathByFieldsAlone, SeqWithoutCount, SuggestionUnsigned, ParamTagOfPlace | Rust value checker |
| FirstListed, ListedByNode, EndingBeforePath, ListRebuilt, EndingsCopied, LongNamesRead | Rust description and name indexes |
| BundleUnlocked, DirectBundleWrite, StageBesideDestination, BroadStagingCleanup, EmptyParentAsIs | st_lease and st_files, with Rust also choosing the parent path |
| WrittenBeforeChecked, DirectoryEntryError | Rust host operations |
