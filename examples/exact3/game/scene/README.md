# exact-game-scene in Laser K

The table specifies the intended interface and ownership. Record fields travel with their record. See [coverage](coverage.csv) for implemented subsets. Unported operations and storage remain with the Rust reference. The frozen core declarations are copied verbatim in vendor/game/core.

Run `./check.sh` for evidence or `./check.sh bench` for paired timings from a sourced lane environment. Scaffolding initially contains zero lines.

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
