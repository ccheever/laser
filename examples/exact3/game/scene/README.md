# exact-game-scene in Laser K

## Implemented scope

K checks and decodes canonical bundle bytes, emits typed cells, chooses
literal ranges and hole requests, checks structure and order, and maintains
both generation-aware key maps. It selects conflicting keys and nearest
labels and renders development messages. The raw bundle, table sidecars and resolved row ranges are separate
loans. The caller owns and discards scratch on refusal. K publishes a new
index header after the remove and insert phases.

The adapter retains Rust registration, supplied content, schema evolution,
typed decoding, world staging and commit, and installation of retained
strings. K receives World marks and changed rows. Rust owns the revision
token and buffer allocations. The example digests receive resolved rows.
The reflection pointer example and the full spawned-world hash remain in
Rust.

## Checks

Set `LASER`, `LASER_LEAN_CHECK`, `LASER_CACHE_DIR` and `CARGO_TARGET_DIR`.
Keep both writable directories outside the checkout. Use the platform's
C compiler and archiver or set `CC` and `AR`. The host supplies any SDK.
Run `./check.sh k` for the native and Wasm builds plus native replay
against the committed [vectors](oracle/vectors.txt), with no Rust tree.

For `./check.sh` also set `RUST_TREE` to the Exact3 root above `game/`
and select its pinned Rust toolchain. Set `K_PIN` to the compiler's full
Git hash. The check records that value, the binary hash, the output of
`rustc --version` and the Rust checkout revision. For a Rust source
archive set `EXACT3_PIN` to the reference's full Git hash.
Cargo runs offline and locked. The check compares regenerated vectors,
runs Lean on both targets, executes optimized native, ASan/UBSan, Pilot
and Wasm, rejects targeted mutations, and runs the original Rust suites
against stock and a separate adapter copy. The gate compares test names, outcomes,
counts and failure diagnostics against an untouched build on this host.
The only permitted stock failures are named in [controls](oracle/controls.py).
A new failure, changed diagnostic, missing test or failed build fails the
gate. The JSON retains both Cargo codes and the comparison result.

The first output line names a fresh directory under `CARGO_TARGET_DIR`.
The full run writes `evidence.json` there. Run `./check.sh bench` for
six alternating timing pairs and `bench.csv`. Review those files before
refreshing the [evidence](evidence.json) and [samples](oracle/bench.csv)
in this directory. Neither command updates the checkout.

The check verifies [sample hashes](oracle/samples.json) against the
compiler, source, vendor and replay inputs. Historical samples retain
their original pins. The evidence distinguishes them from samples with
the current input digest. Sweep only a changed implementation or vector.

For a new sweep use `kmutate FILE.lsrk --root . --max 40 --jobs 2`
with the affected groups as the fast command and
`--run 'python3 -B oracle/mutate.py'` for the complete vector replay.
Run it in this directory. The normal checkout checks the input hashes
separately, outside the faulted copy.

The [audit response](AUDIT-RESPONSE.md) maps the findings to their tests.
The original integration counts exclude supplemental tests. A separate
build returns early from one generated binding at a time and requires a
passing test to fail with the injected error. Evidence lists the witness
for each entry.

The seeded check compares a million bundles, a million KeyTexts records
and a million paths. K validates the sidecar and returns label spans.
Rust materializes the retained strings, supplies the bundle digest and
publishes the result in a OnceLock. The large-content test reuses the
exact fixture constructor from `tests/content_ceiling.rs`.

The harness and replay contain 1721 lines, the adapter contains
329 lines and the launcher adds 15 lines. Counts use `wc -l` for Rust,
K, Python and JavaScript under `oracle/` and `oracle/adapter/`. They
exclude generated bindings, vectors, TSV files and other build output.

## Interface plan

The table covers the Rust surface, including planned names. Consult the
[ledger](coverage.csv) for the implemented subset. A planned name alone
does not imply a callable function. Shared core declarations are vendored
unchanged. New numeric rows have one public definition and explicit imports.
The harness expands them once into the ordered native and Wasm joins,
which also contain private vendor types.

| Rust module | Rust surface | K counterpart | Owner and lifetime |
|---|---|---|---|
| bundle | FORMAT, Bundle(format,hz,schemas,parts,tables), Schema(id,shape), Part(id,prefab,params,nodes,paths,rows,holes) | GS_FORMAT, GsBundle, GsSchema, GsPart | Bundle owns canonical bytes and all child spans. |
| bundle | Node(key,parent,first,count), KeyPath(node,path), Row(column,bytes), Hole(row,path,source), Source(Node,Root,Param), Table(row,keys,at,order,rows), Data codecs | GsNode, GsPath, GsRow, GsHole, GsSource, GsTable, gs_bundle | Private views into the checked bundle. |
| lib | Key, register, list, HELD, Scenes.new, bundle, Data encode/decode/skip/shape, Named.NAME, SavedField.INLINE | GsKey, gs_register, GD_CONTENT_BYTES, gs_new, gs_bundle | Scenes retains one bundle plus separately disposable resolved data. |
| lib | Scenes.part, literal, assemble, row | gs_search, gs_literal, gs_assemble, gs_row | Borrow literals unless converted. Caller owns the destination. |
| lib | Work(read,written,walked,validated,decoded,compared), Seed, Scenes.work | GsWork, GsSeed, gs_work | Development state belongs to the resolved instance. |
| keys | Key.words, of, Keys.keyed, key, len, is_empty | gs_words, gs_refresh, gs_keyed, gs_key, gs_len, gs_empty | World capability owns both maps and revision. Rebuild after invalidation. |
| keys | SpawnWork(entities,rows,assembled,encoded,converted,hashed,visited,inserts,rebuilds), SpawnSeed, work, inject | GsSpawnWork, GsSpawnSeed, gs_spawn_work, gs_inject | Index owns counters and fault bits. |
| resolve | resolve, resolve_seeded, resolve_current | gs_resolve, gs_seeded, gs_current | Resolve owns scratch conversions and validation batches. Publish only after all checks. |
| spawn | SceneId.named, PrefabId.named, Params, NoParams | gs_named, GsParams, GS_NO_PARAMS | Borrow UTF-8 names and encoded parameter records. |
| spawn | SceneWorld.spawn_scene, spawn_prefab, Spawned(root,entities), SpawnRefused, Display | gs_spawn, gs_prefab, GsSpawned, GsRefusal, gs_message | World stages a batch. Commit once or discard it all. |
| tables | Scenes.tables, name_keys, name_keys_unchecked, key_texts | GsTables, gs_names, gs_key_texts | Resolved instance owns the once-installed sidecar and mismatch flag. |
| tables | KeyId, TableRow, Tables.get, require, each | GsKeyId, GsTableRow, gs_get, gs_require, gs_each | Reader borrows ordered rows. Typed decoder owns each result. |

## Additional implemented entries

| Rust module | Rust surface | K counterpart | Owner and lifetime |
|---|---|---|---|
| bundle | Bundle Data projection | gs_decode, gs_encode | Caller lends two words per input byte at most. |
| bundle and lib | Scenes.decode, table row extent | gs_content_fits, gs_bundle, gs_table_bytes | Read offsets from the borrowed wire buffer, including the 256 MiB ceiling fixture. |
| tables | name_keys and name_keys_unchecked | gs_names, gs_label | K validates the sidecar and yields UTF-8 spans. Rust copies the strings into the resource. |
| lib | Scenes.assemble | gs_fill | Host appends requested literal ranges and calls fill on the same writer. |
| keys | Index refresh | gs_index, gs_rebuild, gs_refresh, gs_key | Two six-word AVL columns, both borrowed for a refresh. |
| spawn | duplicate detection and creation order | gs_conflict, gs_spawn_count, gs_ordinal | Sort scratch separately from publication order. |
| resolve | sorted, node_of_rows, part, table validation | gs_header, gs_sorted, gs_layout, gs_node_rows, gs_table_order | K validates before publishing the row map and orders hole paths within each row. |
| tables | nearest | gs_nearest, gs_distance | Return a sidecar ordinal. |
| refusal | typed fragments | gs_receipt, gs_sentence | Caller retains the encoded bytes and development text. |
| examples | digests, scene_bundle_digest, scene_resolved_digest | gs_content_digest, gs_resolved_digest | World simulation and keyed_spawn remain in Rust. |
| examples | Told, told | no counterpart | Host metadata pointer. |
