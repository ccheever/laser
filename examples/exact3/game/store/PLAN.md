# Store join contract

The lead owns this plan, the interface in [README](README.md), the shared declarations in [types.lsrk](types.lsrk), the driver, dependency copies and group `base`. The file map below uses paths relative to Exact3 game/store and the brief's physical line counts, including the trailing empty line. Each group has one writer. Each group writes only under `<group>/`, including its own check.sh, coverage.csv, oracle, evidence and NOTES.md. Use `## For the lead` in that NOTES.md to request shared changes. Read LEAD-NOTES.md after each merge. Existing root oracle sources and aggregate files remain with the lead. A group owns embedded tests in its sources. Leave test bodies in Rust. Publish independent vectors and mutations alongside each implementation. Only the lead merges the evidence.

Frozen types SHA-256 is `8a9160f1a510f9ceae8e9122d3e47420f81f94a370dc2a1fe5a4514c03180131`.

## Coverage handoff

Each group has its own coverage.csv. The root header has no duplicate claims. File paths in the K column are relative to the crate directory. The root checks the ledger union against the complete pinned Rust file inventory. The lead stages the combined check in scratch, generates inputs once and invokes each group's `--joined` check against fresh measurements. Each check validates the ledger, named families, native owners and bypass results. The lead publishes those reports under `oracle/joined/`. A group's own `evidence.json`, coverage and notes stay with its writer.

The coordinator can assign holds, store, save, marks, query and paged. Base and index remain with the lead as published. All eight groups have a verified starting point. The earlier work and its ledger stay in each group directory. The current assignment is in [GROUPS.tsv](GROUPS.tsv). Prerequisite operations can be used as soon as their joined check passes. The coverage ledger records what is ready for use.

## Join and dependencies

For a build without Rust or tests, run `./check.sh build`. The [build driver](oracle/build.py) reads [GROUPS.tsv](GROUPS.tsv) in order and checks each prerequisite before joining the production sources. It includes both the bounded functions and the K owner definitions. The native64 and wasm32 builds use the same source with Lean. Use the default `./check.sh` for separate module import checks, owner bindings and replay.

Each row names a writer, its prerequisite interfaces, and the calls it supplies. Read the table top to bottom for a total source order. Independent groups can work against the declarations and their own fixtures before earlier implementations arrive. Use `gs_` functions, `Gs` types, `GS_` constants and `test_gs_` entries. The prefix and method suffixes are fixed in the README. Use the imports below on native and explicit Wasm targets. Join any remaining private types and vendor operations with the consumers that need them. Export scalars or bounded slices at the host boundary. The lead adds new shared types to the extension section of [fields.lsrk](shared/groups/fields.lsrk). The original types.lsrk stays frozen.

| Writer | Uses | Interface and state |
|---|---|---|
| base | game/data | Entity codecs, component lookup, work, statistics and reduction transitions. Pack an entity as index high and generation low for comparisons. `gs_best` consumes an ordering and returns GsBest, including the winning item selection bit. The former page group now lives in `base/page/`. `gs_page_alloc/retain/release/copy` and `gs_table_slot/clone/drop` operate on a kind's pool, GsHandle and GsTable. Validate kind, generation, row and reference count. |
| index | base, game/data | `gs_sparse_*`, `gs_staging_*`, `gs_prepared_map_*`, `gs_indexed_*`. Typed key/value slots and GsSpan batches, epoch-qualified staging and a single publish. |
| holds | base | `gs_shape_matches/disjoint`, `gs_holds_acquire/release/writer` on GsShape, GsHold and a presence view. Return a stable slot or GsConflict. Guard transitions return effects for the column owner. `gs_through` selects the refusal. |
| store | base, holds | `gs_column_*` and `gs_store_*` own GsStore, allocator, generations and GsColumn. Supply page preparation, row lookup, marks on first write, poison and fallback checks. |
| save | store, game/data | `gs_store_capture/install/restore`, allocator and column codecs, staging. Use GsCapture, GsReplaced, GsStaged and GsDirtyPages. Report consumed bytes and the first decode error. |
| marks | store | `gs_column_marked_words`, page and row cursors, derive and watch operations. Yield GsCursor, GsRun and GsWrote. Read side metadata under holds. |
| query | store, marks, base | `gs_query_*`, `gs_iter_next` and `gs_store_for_each_with` consume GsPlan and GsTerm. Yield guard or run loans and feed reduction transitions in visit order. |
| paged | base, game/data | `gs_paged_vec_*`, page cursors and GsPagedDifference. Expose retained roots by handle, canonical data by byte window. |

The [launcher table](GROUPS.tsv) gives the file assignments from the Exact3 root. Each assignment includes its group ledger, test entry point and evidence file. The interfaces in this plan are design targets. Use the ledgers for implemented operations. The lead runs each group's check from its directory, in table order. Place production K in top-level .lsrk files in your group and keep test sources and generated joins separate. An optional `JOIN.txt` lists the group's production files in order, one relative path per line, for nested files or nonalphabetical order. Keep owner entry modules separate from portable transitions. Never copy shared declarations. Flag required changes to the join in NOTES.md.

## Native record imports

For a persistent owner, stage field declarations as before and join the imported operations into its root with `with_operations` and `joined_fragment` in [records.py](oracle/records.py). The [witness client](oracle/shared.py) exercises this path. Ordinary clients import the same public functions directly. Compiler 3214567e still [restricts owner dependencies](BLOCKERS.md#owner-imports-on-3214567e) to public records and imports.

Use [shared/groups/fields.lsrk](shared/groups/fields.lsrk) or run `python3 oracle/records.py "$LANE_ROOT/scratch/store-fields"` to stage it. It includes 17 additional owner records after the 39 frozen numeric records. Import each type by name from fields.lsrk, including nested types used directly. Compiler 3214567e accepts all 39 frozen numeric records and the 17 extensions. GsProgress contains GsStatus and stays private. Every supported record crosses a three-module graph with different values for its nested fields. All three native test arms and Node check the returned fields.

The root keeps generated ABI entry points and imports the providers from [shared](shared). Copy the provider and its client side by side for a standalone test. The join first checks for duplicate definitions and emits a self-contained program for individual mutations. Native and Wasm replays use the sibling files themselves. A provider may use edit parameters and checked scalar preconditions. Borrowed arena storage stays in the caller. Published names and layouts stay fixed. See [EXPORTS.md](EXPORTS.md) for contracts and [SEAMS.tsv](SEAMS.tsv) for the initial waiting sets.

The [callback provider](shared/groups/callbacks.lsrk) follows the same rule as operations.lsrk. Import each required name directly from its file. Keep fields.lsrk beside both. The root checks both clients in a single joined source and again with imports, then checks each standalone client on native, Pilot and Wasm. The [contracts](EXPORTS.md#remaining-store-callbacks) describe where typed Rust dispatch remains. Each group has import directions in [LEAD-NOTES.md](LEAD-NOTES.md).
