# Store join contract

The lead owns this plan, the interface in [README](README.md), the shared declarations in [types.lsrk](types.lsrk), the driver, dependency copies and group `base`. The file map below uses paths relative to Exact3 game/store and the brief's physical line counts, including the trailing empty line. Each group has one writer. Each group writes only under `<group>/`, including its own check.sh, coverage.csv, oracle, evidence and NOTES.md. Use `## For the lead` in that NOTES.md to request shared changes. Read LEAD-NOTES.md after each merge. Existing root oracle sources and aggregate files remain with the lead. A group owns embedded tests in its sources. Leave test bodies in Rust. Publish independent vectors and mutations alongside each implementation. Only the lead merges the evidence.

Frozen types SHA-256 is `8a9160f1a510f9ceae8e9122d3e47420f81f94a370dc2a1fe5a4514c03180131`.

## Coverage handoff

Each group has its own coverage.csv. The root header has no duplicate claims. File paths in the K column are relative to the crate directory. The root checks the ledger union against the complete pinned Rust file inventory. A group check starts the combined command, which generates inputs once, builds K, executes Rust tests and calls each lead group's check with fresh measurements. The group checks its own paths, named replay families, native owners and bypass results before writing evidence. Independent incoming group scripts continue to run separately.

The lead took all eight groups in table order after the coordinator confirmed that no group lanes were free. A group with recorded blockers stays assigned to the lead. Prerequisite operations can be used as soon as their joined check passes. The coverage ledger records what is ready for use.

## Join and dependencies

Each row names a writer, its prerequisite interfaces, and the calls it supplies. Read the table top to bottom for a total source order. Independent groups can work against the declarations and their own fixtures before earlier implementations arrive. Use `gs_` functions, `Gs` types, `GS_` constants and `test_gs_` entries. The prefix and method suffixes are fixed in the README. Use the imports below on native and explicit Wasm targets. Join any remaining private types and vendor operations with the consumers that need them. Export scalars or bounded slices at the host boundary. The lead alone extends the frozen file for new shared types.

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

Run `python3 oracle/records.py "$LANE_ROOT/scratch/store-fields"` from the crate directory. Put your K consumer next to the resulting fields.lsrk and add one line such as `from "fields.lsrk" import GsSpan` per referenced type. The script publishes the 16 fixed-width declarations from types.lsrk verbatim apart from the pub qualifier. Do this in scratch so production fragments remain usable for both targets.

The combined driver accepts these same import lines in the production fragments. Use one import per line. The driver checks each name against the public integer declarations, rejects repeated and unused names in one file, and imports each type once on the combined root. Other import statements are left for the compiler. Each group can still stage its own fields.lsrk for its standalone check. Leave the generated provider out of the production list.

On compiler 2f0700f0 both native and Wasm consumers may pass and return a shared record. Both the caller and the defining module import its declaration from fields.lsrk. Use a contract-free public function with read-only inputs and no projections. The combined replay imports gs_present_work_default and gs_present_work_equal from a separate present_work.lsrk this way. The test checks each of the sixteen records as both a parameter and result across three files on all three test arms and Node.

The native adapter library keeps its exported function definitions in the root for generated Rust bindings. Both target checks and the adapter import the referenced declarations from fields.lsrk. Keep GsProgress and the 23 records containing other records local to their consumers. Keep calls with preconditions together, including the dense functions. Never drop a precondition to make an import pass.

## Ownership and publication

* A session holds K arenas for lists, stores, kinds, page slots, initialized payloads and metadata. GsSpan is first plus count in a specified arena. GS_NONE means missing where an index is optional. Numeric slots never authorize a stale access. Index and generation must both match. Distinct stores have distinct identities. Only captures open another store on the same kinds. The caller owns each short input or output loan.
* The page pool allocates a blank mask and reserves reclamation capacity before use. GsSlots owns a table directory of slab ids. Each table holds one reference per resident page. Use gs_retain_table to acquire a whole set before publication. Pass GS_NONE in each empty slot. A refusal leaves every count unchanged. Set a bit after successful initialization, clear it before moving or dropping. A copy clones only present rows unless the kind allows bytes. Publish a replacement only after a complete copy. Retire the old page under its column until the final hold ends. Decrement before destruction. Recycle at zero only after clearing. No payload addresses survive an operation.
* Store owns allocation order, first free search, retirement at maximum generation, revisions, epoch, read-only state and poison. Spawn publishes the generation before life and bundle writes. Despawn removes every row before recycling the index. Derived fallback is a single layout-compatible edge, reads hold both sides and writes affect only the target. A reentrant or unwound component operation leaves the store poisoned even if caught. Keep poisoned allocations pinned and refuse further operations except diagnostics and work.
* A query acquires all terms, filters and fallback holds or rolls back in reverse. Refinement releases prior holds. The hold stack trims only dead suffixes. Even faulted checks must exclude overlapping whole-column mutable run loans. A run copies any shared backing before lending and publishes marks for entered runs on exit, including unwind. Guards mark on first mutation. The store owns watch bytes and drained ties transfer to the reader.
* Save validates into private tables. Install retains every incoming table before swapping allocator and columns together. Replaced releases the old tables only after the simulation publishes its state. Staged owns decoded rows by ordinal and accepts only the same store and next batch. Spawn the whole batch before moving rows in ordinal and slot order. Cancellation drops only remaining initialized rows.
* A paged root owns its directory references and serial. Copy only the edited path and shared leaf. Compare canonical rows even when hashes match. Sparse owns inactive pages. Staging owns free and retired slots independently. Index edits prepare a spare, commit one epoch, and settle or abandon it without exposing provisional slots.
* Work owns charges for attempted steps, counter snapshots and mode. Each group checks capacity before changing published state and returns ordinary refusal as a status with completed work, remaining credit and published length. Cancel unpublished reservations on refusal. Discard the job on an unexpected trap, whose charge is unknown. Keep u32 indices and u64 totals. See LLP 0041#parallel-handoff and LLP 0041.004#one-decision-before-verification.

## File map

### base

- `src/column_stats.rs` (src, 68)
- `src/component.rs` (src, 116)
- `src/present_work.rs` (src, 100)
- `src/reduce.rs` (src, 102)
- `src/work.rs` (src, 475)
- `src/page.rs` (src, 647)
- `tests/tools.rs` (test, 589)

### index

- `src/indexed.rs` (src, 382)
- `src/indexed/bands.rs` (src, 132)
- `src/indexed/bands_test.rs` (test, 159)
- `src/prepared.rs` (src, 422)
- `src/prepared_arrival_tests.rs` (test, 209)
- `src/sparse.rs` (src, 117)
- `src/staging.rs` (src, 170)

### holds

- `src/guard.rs` (src, 159)
- `src/holds.rs` (src, 232)
- `src/refusal.rs` (src, 122)
- `tests/fallback.rs` (test, 609)
- `tests/lent.rs` (test, 665)
- `tests/shapes/judge.rs` (test, 325)
- `tests/shapes/main.rs` (test, 413)
- `tests/shapes/table.rs` (test, 310)
- `tests/shapes/world.rs` (test, 400)

### store

- `src/column.rs` (src, 868)
- `src/lib.rs` (src, 905)
- `tests/fallback_contract.rs` (test, 366)
- `tests/lifecycle.rs` (test, 56)
- `tests/poison.rs` (test, 637)
- `tests/sound.rs` (test, 741)
- `tests/store.rs` (test, 931)

### save

- `examples/limits.rs` (example, 28)
- `src/capture.rs` (src, 295)
- `src/column/codec.rs` (src, 255)
- `src/staged.rs` (src, 228)
- `tests/common/limits.rs` (test, 188)
- `tests/common/public_limits.rs` (test, 128)
- `tests/hash.rs` (test, 114)
- `tests/limits.rs` (test, 33)
- `tests/span_encode.rs` (test, 82)
- `tests/staged.rs` (test, 392)

### marks

- `src/column/derive.rs` (src, 194)
- `src/column/marks.rs` (src, 186)
- `src/marks.rs` (src, 210)
- `src/pages.rs` (src, 275)
- `src/watch.rs` (src, 245)
- `tests/alloc.rs` (test, 93)
- `tests/derive.rs` (test, 358)

### query

- `src/dense.rs` (src, 350)
- `src/lending.rs` (src, 88)
- `src/query.rs` (src, 1018)
- `tests/common/padded.rs` (test, 35)
- `tests/dense.rs` (test, 620)
- `tests/shells.rs` (test, 133)

### paged

- `examples/paged_bars.rs` (example, 69)
- `src/paged.rs` (src, 631)
- `src/paged_cursor.rs` (src, 82)
- `src/paged_difference.rs` (src, 119)
- `tests/paged.rs` (test, 245)
- `tests/paged_comparison.rs` (test, 285)
- `tests/paged_cursor.rs` (test, 104)
- `tests/paged_sound.rs` (test, 75)
