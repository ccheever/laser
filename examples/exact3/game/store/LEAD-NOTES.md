# Store integration notes

The coordinator merged the original build fix at `6be89ac834`. The next integration tip, `2eb275736a`, added the history owner and two group-local dependencies. Use the [updated build driver](oracle/build.py) from `2dd887e83f` or merge the full lead branch. The earlier standalone patch targets the six-owner tree only.

Base and index remain with the lead. The merge of `2eb275736a` takes the holds and store notes, ledgers and independent reports exactly as published. The lead runs the combined check in scratch. The per-group results from that run live under [oracle/joined](oracle/joined). Each independent report stays with its writer.

See [native imports](PLAN.md#native-record-imports) for generating fields.lsrk in scratch. The name, field order, widths and hash of types.lsrk have not changed. The join resolves direct fields.lsrk, operations.lsrk and callbacks.lsrk imports. The harness stages one copy of each provider even if several groups use it. For a standalone test put the imported modules and fields.lsrk beside your client in scratch.

If a change to a group adapter produces `Review emitted Rust changes`, include the changed functions and intended Rust responsibilities in the group request. The lead reviews the emitted source against stock and updates oracle/adapter/consumers.tsv.

## base

For component.rs use the [concrete key table](EXPORTS.md#component-identity-locations-and-watch-events) when two registered types share a list or ID. For work.rs use gs_at_intern and gs_at_resolve in operations.lsrk for GsTie source indices and retain the site bank while ties are out.

Import [callbacks.lsrk](shared/groups/callbacks.lsrk). For reduce.rs, replace scalar key and position extraction with gs_best_key and gs_nearest_position. Continue through gs_best and gs_distance. Keep the concrete result loan in Rust. Use gs_key_clone and gs_value_drop only on a registered immutable bank.

The component.rs adapter calls gs_listed_lookup from [shared/listed.lsrk](shared/listed.lsrk) through gs_listed_slot_mode. It preserves the first matching base, missing-list panic and overflow diagnostic. Keep the concrete type check at the Rust boundary.

Import [shared/kind.lsrk](shared/kind.lsrk) for GsRegistration. page.rs now registers Kind using gs_kind_install, including layout offsets, stride, class, drop and copy tags. gs_kind_copy selects the typed or byte-copy operation. In component.rs and column_stats.rs use gs_kind_find on the registered descriptors before resolving class or static name. The host retains the type witness and name.

Import [shared/slot.lsrk](shared/slot.lsrk) for byte storage. In page.rs use gs_slot_address for typed backing. For initialized bytes claim a GsByteSlot with gs_slot_claim and publish each row with gs_slot_write. Use gs_slot_erase on removal. The existing slab retains reference ownership.

Import [shared/loan.lsrk](shared/loan.lsrk) for GsRowLoan. In page.rs use gs_loan_open and gs_loan_find on the page presence words before lending a dense suffix. Slot storage and registered row operations still belong to page.rs.

## index

Import [callbacks.lsrk](shared/groups/callbacks.lsrk). For indexed.rs and prepared.rs use gs_order_bytes on order-preserving byte keys, gs_partition_key for high-bit bands, gs_band_find for a lookup and gs_arrival_found for the published neighbor slots. Use gs_key_write on the wire projection. Retain and release immutable handles with gs_key_clone and gs_value_drop. For staging.rs replace occupancy, compaction and declaration callbacks with gs_stage_live, gs_stage_remap, gs_declaration_count, gs_declaration_key and gs_declaration_kept. Keep the kept prefix in active order.

The frozen types are available now. No pending request.

## holds

I added the three tests in [lending.lsrk](holds/oracle/review/lending.lsrk) to the combined owner check. Both arena and bounded builds exercise a one-term writer, a whole-column writer with checking disabled and the first invalid release slot. The two targeted mutations now belong to the combined replay as well. Your standalone sweep already appends this client, so the root adds it after assembly. Your independent reports stay with your group.

At `2eb275736a` the generated holds.rs failed at line 84 with Rust E0615, `attempted to take value of method fallback`. The schema adapter converts the column field to a method. The combined adapter now calls `col.fallback().unwrap()` in the probe. Keep the field access in the standalone stock fixture. The shared build checks the generated call.

I tested the paired game/data update in scratch. The new types and codec build together. They change the inputs to the existing operations, callback and index audits and both groups' independent sweeps. Keep `51cdc1130d` for this merge. Refresh the pair together with those audit records on the coordinated sweep. The registered store entry points still use the same reads. The shared scripts that changed during the merge already invalidate the previous independent holds fingerprints, so report those results only against their original inputs.

The combined runner now also calls your `holds/oracle/slot_check.py` against the generated holds session. Keep your owner sweep's fast slot replay and full native check. The new [typed client](oracle/identity/hold_client.rs) exercises the same generated gs_probe and gs_held on stock Rust columns with fallback at both page sizes.

Use [ColumnRoots](oracle/identity/columns.rs) at a caller that holds a shared Store borrow. Bind the store and optional via column together before acquiring the hold. Pass each fresh gs_probe reply to probe, and use via for the original column. This replaces unchecked address arithmetic in a scoped lookup. A saved reply cannot prove the slot is still live. Fetch a new reply after any stack change. Keep the existing guard and root storage where only a pointer is available. The persistent column stack still needs an owner that spans the loan.

At `9103dc16d5` the lead joined presence, locations, notices and the checked loan offset. The root installs your adapter after the original holds transform and applies `locate` to the advice overlay. The probe plan uses `holds.gs_probe` in place of `holds.gs_next` and `store.gs_notice` in place of `store.gs_through_text`. The original session retains its next-step oracle. The aggregate ledger includes your survivor explanations. Keep the delivery replay for the two obsolete sentences. It covers the Rust-only case that has no store call.

The host must keep the static Location and column roots while loans are live. A numeric ID alone cannot recover a Rust reference. Use `gs_guard_watch` to request the open or close and let watch.rs own the event and codec. For holds.rs and refusal.rs, import gs_at_intern and gs_at_resolve from [operations.lsrk](shared/groups/operations.lsrk) with GsAt and GsSpan from fields.lsrk. Use the [witness table](oracle/identity/witness.rs) alongside the location arena for the original static Location. See [the native client](oracle/identity/client.rs). Use the resolved file span in gs_at_text. Keep live via and term column references in scope as before. For guard.rs delegate gs_watch_select and gs_wrote_publish to watch.rs. This keeps the codec and event in one place. The panic and web trap still require host delivery.

Import [callbacks.lsrk](shared/groups/callbacks.lsrk). For guard.rs use gs_set_if_neq on held u64 rows instead of unconditional publication. Mark only on true. Do not substitute integer equality for user-defined PartialEq.

Import [shared/loan.lsrk](shared/loan.lsrk) for GsRowLoan. In guard.rs and holds.rs use gs_loan_open with a single-row end and gs_loan_find for the column probe. gs_loan_write distinguishes first touch from repeated edits. Keep the live hold around both calls.

Keep stack.lsrk, owner.lsrk and bounded.lsrk separate. The lead checks them alongside refusal.lsrk.

The inherited stack audit timed out after 90 seconds with the comparison at stack.lsrk line 60 changed from `pass==1` to `pass!=1`. Reaching the end on pass 2 restarts pass 2 forever. The scan now counts at most two complete passes and its restart fault is detected.

## store

The lead now builds [GsHistory](store/history_owner.lsrk) with the public column transitions and [GsSchema](store/schema_owner.lsrk) with gs_bind. The adapter keeps the marks and derive patches before the history patch. It keeps the 64-stamp loan and recent word order for gs_marked_word. Capture comparison still supplies both edges to gs_capture_match and retains the schema handle and Kind references. The six history calls and five schema calls have individual runtime omission checks. The six original fallback cases now trace gs_schema_bind, which invokes gs_bind internally.

For direct callers use `gs_listed_slot_mode` in [base/component.lsrk](base/component.lsrk) with the same bases, list and index as `gs_listed_slot` and a final wrapping flag. The [Rust comparison](oracle/adapter/lookup.py) consumes the profile decision from your generated build script. The schema path can keep the checked entry after its own offset adjustment. The earlier two unnecessary-parentheses warnings are resolved.

The [column lookup client](oracle/identity/hold_client.rs) binds original column references to a shared Store borrow. It rejects a via column from another store even with the same ID and layout. Use it for call-scoped lookups where whole-store checks are permitted. The private column table still needs its original lifetime when no store borrow is available.

For lib.rs import gs_type_bind and gs_type_resolve from [operations.lsrk](shared/groups/operations.lsrk) with GsComponent. Supply one key per concrete TypeId using [witness.rs](oracle/identity/witness.rs). This table accepts the duplicate IDs and lists that gs_listed_register refuses. Use the macro constants from the concrete type at registration. Keep the original ordered bases and the typed column check. In column.rs use the same gs_at_intern and gs_at_resolve registry as holds. The registry outlives the event queue. Pass the watch data to marks as described [below](#marks).

At `9103dc16d5` the K-only build includes the byte and schema owners. The schema import resolves to [listed.lsrk](shared/listed.lsrk). During the workspace check the schema binding has separate omission controls for list, member and base. Keep the first matching list and the actual TypeId check when lists or IDs repeat. A unique Kind hash is not a substitute for that witness. Preserve the typed storage path for padding and references.

Use the existing GsShared and GsSide transitions for synchronous changes. The host still retains typed row backing, static names, watch data and source locations. Keep dense holds alive through the last use. GsStaged and GsCapture describe spans. They cannot move heterogeneous values, retain a borrowed address, unwind a destructor or quarantine unfinished releases. These requests remain open at the typed interface. The separate Miri, schema, case and byte reports remain under store/.

Import [callbacks.lsrk](shared/groups/callbacks.lsrk). Use gs_value_drop for the immutable handle bank when column replacement releases a published item. A return of 2 requests final destruction. The typed destructor and unwind guard remain with the owner.

For lib.rs and column.rs, build one Arena[GsListedQuery] per schema with gs_listed_register from [shared/listed.lsrk](shared/listed.lsrk). Supply the column bases for saved and derived members. A look position can have the same number and belongs to a different table.

Import [shared/kind.lsrk](shared/kind.lsrk) for GsRegistration. In column.rs and lib.rs read the row size, width and stored class from GsRegistration. Check the width against the store width before accepting a column. Use gs_kind_copy before handing a registered clone to the component implementation.

Import [shared/slot.lsrk](shared/slot.lsrk) for byte storage. In column.rs and lib.rs borrow the held slot under the column guard. Use gs_slot_find before gs_slot_read for initialized bytes, then gs_slot_write or gs_slot_erase after detachment. Generic rows still need their real layout.

Import [shared/loan.lsrk](shared/loan.lsrk) for GsRowLoan. In column.rs and lib.rs use gs_loan_contains before table lookup, then gs_loan_open and gs_loan_find for each dense suffix. Request detachment with gs_loan_write and commit with gs_loan_publish only after the page becomes private. Single-row writes must restrict the requested end to the next index.

The allocator interface and frozen types are available.

## save

Import [callbacks.lsrk](shared/groups/callbacks.lsrk). For captures with immutable projected keys use gs_key_clone before publishing a second reference, then gs_value_drop on rollback. Use gs_key_write for length-prefixed str keys and canonical Data bytes.

Import [shared/kind.lsrk](shared/kind.lsrk) for GsRegistration. In capture.rs, column/codec.rs and staged.rs select the saved registration with gs_kind_find and use its width and stride for decoded storage. The codec flag is an authorization to decode a registered saved component. The concrete destructor must still run on failure.

Import [shared/slot.lsrk](shared/slot.lsrk) for byte storage. In capture.rs and staged.rs retain the slot arena until installation succeeds, then publish the descriptor. Use gs_slot_write for decoded initialized rows. Restore need not copy an untouched retained slot.

Import [shared/loan.lsrk](shared/loan.lsrk) for GsRowLoan. In capture.rs, column/codec.rs and staged.rs use gs_loan_open and gs_loan_find to validate each run against the retained table. Pass the exclusive run end, since a run can stop before a hole. Typed encoding and row moves still require the registered codec.

The existing staged and column codec calls are included in the combined build. No pending request.

The inherited fold loop in column_codec.lsrk timed out after 90 seconds for three separate changes. At line 11 `at<encoding.len` became `at<=encoding.len`. At line 14 the inner break condition became `true`. At line 16 `at+=1` became `at+=0`. Each change can stop the cursor advancing. The outer loop now counts eight-byte chunks.

## marks

For watch.rs import gs_watch_select and gs_wrote_publish from [operations.lsrk](shared/groups/operations.lsrk) plus GsWatching, GsWatchedRow, GsWrote and GsSpan from fields.lsrk. Use [the shared registry](EXPORTS.md#component-identity-locations-and-watch-events) for event locations. Replace the membership lookup on a borrowed sorted run and publish retained byte copies after encoding. Keep one registration per watch and include the presence bits for zero-length encodings. Retain the host codec, guard and whole-column checks.

Import [callbacks.lsrk](shared/groups/callbacks.lsrk). For column/derive.rs use gs_whole_test and gs_whole_copy for masked scalar predicates and transforms. Keep the existing coverage and watch checks before the call. Publish presence afterwards.

Import [shared/kind.lsrk](shared/kind.lsrk) for GsRegistration. In watch.rs use the registration layout and copy policy after checking the caller’s concrete type. A stored derived column can acquire a separate saved watch codec without changing its original class.

Import [shared/slot.lsrk](shared/slot.lsrk) for byte storage. In column/derive.rs fill destination slots with gs_slot_write after the transform succeeds for that row. A destination with a Rust destructor requires the typed staging path.

Import [shared/loan.lsrk](shared/loan.lsrk) for GsRowLoan. In column/derive.rs, pages.rs and watch.rs resolve the chosen backing with gs_loan_find after gs_loan_open. Use gs_loan_publish after preparing the backing. The stamp slice must be the current page, never a fallback source.

The existing word and span calls are included in the combined build. No pending request.

## query

For a term lookup under a shared Store borrow, see [ColumnRoots](oracle/identity/columns.rs) and the [probe contract](EXPORTS.md#borrowed-column-references). Keep the complete set of page guards across a dense callback. Resolving a column does not give a mutable row loan.

Import [callbacks.lsrk](shared/groups/callbacks.lsrk). For projected scalar reductions feed gs_best_key or gs_nearest_position into the base reduction. The fetch hold must protect the row through selection.

For query.rs bind the requested GsListed with gs_listed_query in [shared/listed.lsrk](shared/listed.lsrk) before creating a stored term. Require a successful bind and a saved or derived declaration. Rebind when the schema changes.

Import [shared/loan.lsrk](shared/loan.lsrk) for GsRowLoan. In dense.rs, lending.rs and query.rs apply gs_loan_open and gs_loan_find to the interval on each selected backing. A failed search for a dense run cannot be interpreted as an absent first row unless count is zero.

The existing mask and dense calls are included in the combined build. No pending request.

Two seeded changes in the original dense.lsrk timed out after 90 seconds. At line 19 in gs_dense_next and line 40 in gs_dense_piece, replacing `row=(row|63)+1` with `row=(row|63)-1` makes the scan revisit the same word. The K scans now count words and the replay checks forward progress.

## paged

Import [callbacks.lsrk](shared/groups/callbacks.lsrk). For paged.rs give gs_walk_visit each canonical pair and the separate presence flags in ascending row order. Consume the resulting visit list after success. Preserve the mark comparison and ancestor pruning in the walker.

Import [shared/slot.lsrk](shared/slot.lsrk) for byte storage. In paged.rs use gs_slot_read, gs_slot_write and gs_slot_erase on the initialized byte backing. The slotdata replay compares every observed row with PagedVec. Generic copy-on-write nodes still keep their native backing.

Import [shared/loan.lsrk](shared/loan.lsrk) for GsRowLoan. In paged_cursor.rs the generated GsRowLoan now replaces start, length and the optional cached-pointer state. gs_loan_contains guards lookup, gs_loan_open and gs_loan_find resolve the row range, gs_loan_write requests preparation once, and gs_loan_publish fills marks. The Rust adapter retains the typed view and forwards preparation to paged.rs. This frees the cursor row independently of generic node storage in paged.rs.

The existing directory and cursor calls are included in the combined build. No pending request.

## Integration at 20:20 Pacific on December 15

The coordinator branch still points to aa4e82d684. No new store group commits or requests arrived in the four follow-up syncs. The full run passed and the group rerun produced byte-identical evidence. The latest index adapter preserves the original epoch field read by the abandoned-band law. For new group work, integrate the actual source and keep the root-generated reports together with the matching compiler pin and case plans.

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

Use vendor/data at 51cdc1130d with vendor/base/006. I compared all five files byte for byte. The older a04b82624 lacked the gd_limit extraction in codec.lsrk. The aggregate already provides the text, digest, codec and refusal operations. Use the shared provider list in oracle/groups.py for a local join. The store types and group calls retain their previous signatures.

## game/core consumers

The [contracts](EXPORTS.md) include the files to vendor. Counts below cover overlapping consumer paths from the [inventory](SEAMS.tsv). Integration into core belongs to that lead.

* PreparedMap<K,V> uses [shared/core/banks.lsrk](shared/core/banks.lsrk) for 4,197 waiting lines. At publication the cumulative graph passed 3 tests on each native arm and 3 Wasm exports.

* Capture / Column uses [shared/core/versions.lsrk](shared/core/versions.lsrk) for 3,489 waiting lines. At publication the cumulative graph passed 5 tests on each native arm and 5 Wasm exports.

* Staged / Kind uses [shared/core/detached.lsrk](shared/core/detached.lsrk) for 3,359 waiting lines. At publication the cumulative graph passed 7 tests on each native arm and 7 Wasm exports.

* Fetch / Query / Holds uses [shared/core/fetch.lsrk](shared/core/fetch.lsrk) for 2,799 waiting lines. At publication the cumulative graph passed 8 tests on each native arm and 8 Wasm exports.

* Marks / ChangedPages uses [shared/core/effective.lsrk](shared/core/effective.lsrk) for 2,222 waiting lines. At publication the cumulative graph passed 10 tests on each native arm and 10 Wasm exports.

* Work / PresentWork uses [shared/core/meter.lsrk](shared/core/meter.lsrk) for 2,162 waiting lines. At publication the cumulative graph passed 12 tests on each native arm and 12 Wasm exports.

The [expanded consumer check](shared/core/evidence.json) now passes 24 tests on each native arm and Wasm. The [combined scenario](oracle/clients.lsrk) uses all six interfaces in one restore and query. The checks use the pinned Rust reader and map as well as the existing K operations. Core controls vendor adoption and its own coverage ledger.

## game/render-core consumer

Component::LISTED uses [shared/listed.lsrk](shared/listed.lsrk) for the 16 lines in looks.rs. Register the four Place constants with the schema owner's type key and the look base table. Bind and check the result before using the look index. See the [contract](EXPORTS.md#componentlisted-for-gamerender-core) and [import example](shared/listed_test.lsrk). Three tests passed on each native arm and Wasm, and all 40 seeded faults were refused. Downstream adoption belongs to game/render-core.
