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

Run `./check.sh` with `LASER`, `LASER_LEAN_CHECK`, `LASER_CACHE_DIR`,
`CARGO_TARGET_DIR` and `RUST_TREE` set. The Rust tree is the root above
`game/`. A sourced lane supplies a default tree and pin files. Outside the lane,
set K_PIN and EXACT3_PIN to the full tool and reference revisions. Cargo runs locked
and offline. The harness joins production K in the order listed in
`modules`, verifies both targets with Lean, compares regenerated vectors
with [the recorded answers](oracle/vectors.txt), runs three K execution
arms and Wasm, and rejects seeded edits. The Rust suite runs both on
stock and on a separate adapter copy. A failing test leaves a nonzero
exit and is retained in [evidence](evidence.json).

Run `./check.sh bench` for six alternating pairs with checksums and peak
process RSS. The [samples](oracle/bench.csv) time only the named workload
in [research](research.md). All build products stay under the target
directory. The harness and replay contain 752 lines and the adapter
contains 210 lines. These are physical lines of Rust, K, Python and
JavaScript under the two oracle directories, excluding vectors, mutation
data and generated bindings. The shell launcher adds 21 lines.

## Interface plan

The table covers the Rust surface, including planned names. Consult the
[ledger](coverage.csv) for the implemented subset. A planned name alone
does not imply a callable function. Shared core declarations are vendored
unchanged. The production modules avoid imports so private types can cross
the joined source and the same file can build for Wasm.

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
| lib | Scenes.assemble | gs_fill | Host appends requested literal ranges and calls fill on the same writer. |
| keys | Index refresh | gs_index, gs_rebuild, gs_refresh, gs_key | Two six-word AVL columns, both borrowed for a refresh. |
| spawn | duplicate detection and creation order | gs_conflict, gs_spawn_count, gs_ordinal | Sort scratch separately from publication order. |
| resolve | sorted, node_of_rows, table validation | gs_header, gs_sorted, gs_node_rows, gs_table_order | K validates before writing the row map. |
| tables | nearest | gs_nearest, gs_distance | Return a sidecar ordinal. |
| refusal | typed fragments | gs_receipt, gs_sentence | Caller retains the encoded bytes and development text. |
| examples | digests, scene_bundle_digest, scene_resolved_digest | gs_content_digest, gs_resolved_digest | World simulation and keyed_spawn remain in Rust. |
| examples | Told, told | no counterpart | Host metadata pointer. |
