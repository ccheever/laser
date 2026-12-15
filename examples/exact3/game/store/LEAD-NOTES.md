# Store integration notes

The assignments are in [GROUPS.tsv](GROUPS.tsv). Base includes the page pool under `base/page/`. The lead maintains the existing root harnesses, shared declarations and aggregate files. Please keep your implementation, check.sh, ledger and harness inside your group. Put requests under `## For the lead` in your NOTES.md. Keep the existing exported signatures working or request a coordinated signature change.

See [native imports](PLAN.md#native-record-imports) for generating fields.lsrk in scratch. The name, field order, widths and hash of types.lsrk have not changed. Keep the joined fragments import-free.

## index

The frozen types are available now. No pending request.

## holds

Keep stack.lsrk, owner.lsrk and bounded.lsrk separate. The lead checks them alongside refusal.lsrk. No pending request.

The inherited stack audit timed out after 90 seconds with the comparison at stack.lsrk line 60 changed from `pass==1` to `pass!=1`. Reaching the end on pass 2 restarts pass 2 forever. Please make the two passes a bounded pair of scans when revising this loop. The lead's replay now also checks repeated probe requests and an upper bound on the number of terms. The unmodified stack passes.

## store

The allocator interface and frozen types are available. No pending request.

## save

The existing staged and column codec calls are included in the combined build. No pending request.

The inherited fold loop in column_codec.lsrk timed out after 90 seconds for three separate changes. At line 11 `at<encoding.len` became `at<=encoding.len`. At line 14 the inner break condition became `true`. At line 16 `at+=1` became `at+=0`. Each change can stop the cursor advancing. Please use a finite outer range over the number of eight-byte words, retaining the short final word and the no-word empty case. The normal replay passed.

## marks

The existing word and span calls are included in the combined build. No pending request.

## query

The existing mask and dense calls are included in the combined build. No pending request.

Two seeded changes in the original dense.lsrk timed out after 90 seconds. At line 19 in gs_dense_next and line 40 in gs_dense_piece, replacing `row=(row|63)+1` with `row=(row|63)-1` makes the scan revisit the same word. Please use counted word loops or a strictly increasing cursor check in your implementation. Both unchanged scans pass. The root replay now tests runs across primary and fallback pages, exact end positions and page changes in the permuted walk.

## paged

The existing directory and cursor calls are included in the combined build. No pending request.

## Shared harness at d59c5c6c0

The lead added gs_stats_empty, gs_stats_snapshot, gs_stats_copy, gs_stats_written, gs_stats_touch and gs_stats_batch in base/column_stats.lsrk. They use the existing GsColumnStats. The root adapter exercises those calls in a scratch copy of column.rs and column/codec.rs. Store and save can use these transitions directly. Please flag overlap in NOTES.md when integrating an adapter. The frozen shared declarations are unchanged.

## Table integration

Base now supplies gs_table_read, gs_table_segment, gs_table_position, gs_table_covered and gs_page_address. The first two read an eight-byte little-endian run header. A segment ends at the next page boundary for the supplied row width. Position returns the existing GsCursor. The adapter validates backing words before allocating incoming slots. No shared layout changed.

## Coverage on the fifth merge

The current shared workarounds ask for one row per path. The seven base rows now live only in the root ledger. No group ledger had landed by 02:20 Pacific. Keep your own coverage.csv with your assigned paths. On its first merge I will retire the matching inventory rows from the root ledger and check the union. The combined driver rejects duplicate ownership.

## Page snapshots

The GsSlab session now exposes `gs_retain_table(ids: Slice[u32]) -> bool`. An empty page is GS_NONE. Slot zero is live. The K owner rolls back the whole acquired prefix if a slot is invalid or cannot take another reference, including when an id occurs twice. Publish the new table only on success. The single-page retain and release operations are unchanged.

## Table directories

Base provides a separate GsSlots owner in base/page/directory_owner.lsrk with transitions in directory.lsrk. Each table keeps page numbers and per-kind ids in K. Lookups return GS_NONE for a hole or an absent page. A directory may shrink only over holes. Export into a u32 loan, install into an empty directory, then ask GsSlab to retain before publishing. The root adapter forwards the existing table operations in page, column, column/codec, staged and paged. This is a lead-only scratch overlay. The group sources and frozen types remain unchanged.

## Compiler 2f0700f0 at the eighth merge

The sixteen eligible flat types now pass as arguments and results between sibling files on native and Wasm. Import the same declaration in both modules. Use the recipe in PLAN.md and see the present_work sibling generated by oracle/records.py. The other 24 types still need the local declarations. gs_dense_next and gs_dense_piece still need their contracts and must remain local. No type changed.

## Shared imports in group fragments

The root join now accepts `from "fields.lsrk" import GsEntity` and the same form for each of the other fifteen public records. Keep one line per type and reference it in the file. Generate the sibling provider in scratch using oracle/records.py. Do not list the generated provider in JOIN.txt. No shared declaration changed. No group notes or requests arrived on the 03:40 Pacific merge.

## Entity descriptors

Base now exports gs_entity_schema. The first output loan holds 21 UTF-8 bytes of names. The eleven u32 words start with the record name end, number of fields and retired tag count. Each field follows as its tag, codec, default flag and name end. A short output leaves both loans untouched. The shape identity and wire layout are unchanged.

## Tenth sync

At 04:00 Pacific on Dec 15, the shared branch held exactly the published GROUPS.tsv. No group scripts, ledgers or NOTES.md files had landed. There are no pending type requests. Each of the seven open groups can start against PLAN.md. The base work queue now validates UTF-8 before storing diagnostic keys. It preserves the queue and the text buffer on refusal. The existing shared type file is unchanged.

## Dependency update

Use vendor/data at a04b82624 with vendor/base/005. The aggregate already provides the text, digest, codec and refusal operations. Use the shared provider list in oracle/groups.py for a local join. The store types and group calls retain their previous signatures.
