# Shared store interface

Copy the provider unchanged beside the importing K file. Import each function and record by name. The four base providers have no crate-local imports. Their tests use the same import graph as a downstream caller. New layouts will have new names.

## Table row loans

The provider is [shared/loan.lsrk](shared/loan.lsrk). [The client](shared/loan_test.lsrk) exercises read and write lifetimes. The caller retains the table for the entire loan and excludes other writers. The record contains no host address.

| Public symbol | Contract |
|---|---|
| GsRowLoan | Five u32 fields in order. start is absolute, first is page relative, count is the length, width is the page size, ready indicates an already prepared writer. |
| gs_loan_contains | Check start against the exclusive logical end before looking up a leaf. |
| gs_loan_open | Compute the suffix ending at the earlier of the page end and logical end. Width must be 64 or 512. |
| gs_loan_find | Edit an unprepared loan against width / 64 presence words. Success confirms every row. On failure count is zero for absence or u32 maximum for a gap or malformed mask. |
| gs_loan_write | On a resolved loan return 1 to request private backing or 2 to reuse it. Zero rejects invalid fields. This call leaves state intact if the preparation later unwinds. |
| gs_loan_publish | After private backing is acquired, edit the unprepared loan and stamp every covered row from the first when track is true. A false result leaves the loan unprepared. With tracking off, the caller may supply an empty slice. |

A successful find is required before a typed view can be formed. Keep the address in the language that owns the borrow and use only the range returned by K. Never reuse a loan after its table has been released.

## Initialized byte slots

[shared/slot.lsrk](shared/slot.lsrk) operates on a caller-owned K byte arena. The first 64 bytes of each slot hold presence bits. The remaining bytes store fixed-width, initialized row values. This interface accepts empty values. Do not pass raw Rust objects containing padding, references or destructors. Retain the arena until the last user releases its slot. An offset stays valid across growth. Discard descriptors before clearing the arena.

| Public symbol | Contract |
|---|---|
| GsByteSlot | u32 fields id, base, rows, stride and end. The id comes from the slot owner. The extent includes the header, with end exclusive. |
| gs_slot_claim | Append a 64-row or 512-row page subject to a byte limit. A failed claim returns zero rows and rolls back every appended byte. |
| gs_slot_find | Check the extent and row, then read the presence bit. |
| gs_slot_write | Check the exact input width, copy the bytes and publish presence. Failed writes keep the previous value. |
| gs_slot_read | Copy a present row to an exact-width destination. No write on failure. |
| gs_slot_erase | Clear a present bit and return whether the row existed. |
| gs_slot_address | Check a row against a native page layout. Return its byte offset or u64 maximum. A zero-sized row can begin at the allocation end. |

The [slot client](shared/slot_test.lsrk) checks rollback, adjacent pages, corrupt descriptors and page limits. The integrated page address operation also uses this provider. Generic Rust pages retain native alignment and pointer provenance.

## Component registration

Import [shared/kind.lsrk](shared/kind.lsrk). Keep these imports in your group source. The crate join validates the public names and stages the two modules when used. The [standalone client](shared/kind_test.lsrk) checks the two lookup modes, transfer tags and installation failures. GsRegistration holds numeric ownership metadata. The host binds each installed descriptor to its matching concrete type and supplies the static name and typed operations.

| Public symbol | Contract |
|---|---|
| GsRegistration | Fields in order are id (u64), class and rows (u32), stride, alignment, offset and size (u64), then owned, drops and codec (u32). |
| gs_kind_empty | Create the unregistered value with zero rows. |
| gs_kind_install | Edit a descriptor using the three-word result from gs_page_layout. Require 64 or 512 rows, a saved or derived class, a matching codec flag, and an owned component if a destructor is needed. Failure leaves the prior descriptor intact. |
| gs_kind_find | Search the caller's K arena in declaration order for the first matching id. The saved flag selects only persistent components. The missing result is u32 maximum. |
| gs_kind_copy | A registered descriptor selects 1 for an allocation copy or 2 for an element-wise clone. Zero rejects an unregistered descriptor or invalid policy. |

## Interfaces for game/core

Vendor the listed K sources unchanged into one directory. Each module is tested alone with its imports and as part of the cumulative [client program](shared/core/evidence.json). Run `./check.sh providers` to test that graph on optimized native, ASan/UBSan, Pilot and freestanding Wasm. A normal `./check.sh` also runs it. A published interface is available to the consumer. The consumer owns its integration and evidence. Arena rows are scoped to their K owner and the current Wasm invocation.

The [restore and read scenario](oracle/clients.lsrk) exercises these six interfaces together. It starts with a retained directory and an initialized value arena, then stages a saved u32, restores it, looks up the published version, intersects a restore mark with membership and fetches the value. Finally it reads a presentation snapshot and releases the baseline. The graph also checks compatibility with the existing K store operations in index/prepared, save/capture, save/staged, save/column_codec, query/dense, marks/words, base/work and base/present_work.

| Interface requested by game/core | Vendor file | Waiting lines |
|---|---|---:|
| `PreparedMap<K,V>` | [shared/core/banks.lsrk](shared/core/banks.lsrk) | 4,197 |
| `Capture / Column` | [shared/core/versions.lsrk](shared/core/versions.lsrk) | 3,489 |
| `Staged / Kind` | [shared/core/detached.lsrk](shared/core/detached.lsrk) | 3,359 |
| `Fetch / Query / Holds` | [shared/core/fetch.lsrk](shared/core/fetch.lsrk) | 2,799 |
| `Marks / ChangedPages` | [shared/core/effective.lsrk](shared/core/effective.lsrk) | 2,222 |
| `Work / PresentWork` | [shared/core/meter.lsrk](shared/core/meter.lsrk) | 2,162 |

## PreparedMap for game/core

Vendor [shared/core/banks.lsrk](shared/core/banks.lsrk) beside the consumer. The [client](shared/core/banks_test.lsrk) shows both banks, the batch arena and the key pool. Use this implementation for concrete projected keys and values in place of the host maps behind index/prepared.lsrk. Do not also drive gs_prepared on this state.

| Export | Use |
|---|---|
| GsMapKey | Sort by tag (u32), first and second (u64), canonical byte tail (start and length are u32), then member (u64). Use declaration order as the dependency tag and its payload as first and second. The scope index goes in member. For instances, first and second hold the scope tuple, then the canonical key bytes, then the component id. |
| GsMapValue, GsMapEdit | A value carries a u64 slot and version. A row holds key, value and remove (0 for put, 1 for erase). Unit values use zeroes. Keep referenced payloads and immutable key bytes live through settlement of both banks. Never use a hash as the only identity. |
| GsPreparedBanks, gs_banks_new, gs_banks_blank | Create an empty state, a fresh Arena[GsMapEdit] and a separate edit arena. The blank constructor zeroes all row fields. Never reuse one bank's cells with another state. |
| gs_banks_reserve | Reserve triples of committed, spare and journal rows, subject to a caller limit. Existing offsets survive growth. |
| gs_banks_batch, gs_banks_find | Edit an epoch in submission order. Invalid edits or capacity failure discard the editing epoch. The planned flag selects the spare only for the matching open epoch. Find returns an arena offset or u32 maximum. |
| gs_banks_commit, gs_banks_abort, gs_banks_settle | Commit swaps bank roles without allocating. Abort leaves committed rows visible. Settle replays the journal or rebuilds after an abandoned edit or journal overflow. The state includes peak occupancy and cumulative replay work. |

Both banks stay allocated. Enumerate committed rows at 3 × i + active for i below held. The spare uses 1 minus active and staged. Re-read offsets after each edit. A sorted array shifts rows on insertion. This is a concrete K implementation for ordered scalar projections and immutable byte keys. Other comparators and ownership of values stored by handle remain with their defining modules.

## Capture and Column for game/core

Vendor [shared/core/versions.lsrk](shared/core/versions.lsrk). The [client](shared/core/versions_test.lsrk) uses typed row and page arenas, a u32 link arena and two retained directories. Use the existing gs_capture_match on the registry and fallbacks before assigning a shared schema identity. The final two columns are generation and live state.

* GsColumnValue stores presence, generation, two 64-bit payload words and a range of immutable bytes. gs_column_zero creates an absent value. Preserve the backing byte pool for every retained version. GsColumnPage stores a registered kind, column and page numbers, version, row extent and reference count.
* gs_column_allocate reserves a disjoint 64 or 512 row extent and returns an arena id, or u32 maximum on failure. gs_column_write requires a single owner and advances its version. gs_column_run returns a GsColumnRun with the next contiguous local span. Resume at first plus count. Zero count ends the page. gs_version_equal compares live page identities and versions.
* Initialize GsCaptureState with gs_capture_empty. Each allocated page contributes its first reference to a directory. Append ids in strictly increasing (column, page) order, set first and count, copy len, free and retired, then set held to one. gs_capture_pin duplicates a directory and rolls back its prefix on refusal. A zero held field means failure.
* Pass a separately pinned candidate to gs_capture_restore. It preflights the schema, widths and both directories. It swaps the allocator and columns, advances the live revision, preserves its cumulative copies and returns the number of changed component page slots. A u64 maximum refuses before mutation. The displaced directory moves to candidate. Use gs_capture_release exactly once after the rest of the restore has installed, or to discard a detached candidate.

The owner maintains unique extents, kind bindings, immutable directories and the lifetimes of referenced storage. Zero references retire a page. The arena retains its space until the owner releases it. A raw Rust allocation with arbitrary alignment or drop glue cannot be substituted for these value records.

## Staged and Kind for game/core

Vendor [shared/core/detached.lsrk](shared/core/detached.lsrk), [shared/core/versions.lsrk](shared/core/versions.lsrk) and [shared/kind.lsrk](shared/kind.lsrk) side by side. The [client](shared/core/detached_test.lsrk) stages the registered kind for an existing upcoming entity plan. The caller binds each registration to the codec that produced the save.

* gs_stage_begin creates a GsDetached batch for one owner and entity count. Supply an empty Arena[GsStagedRow] and keep it private until rollback or installation.
* gs_stage_scalar decodes one exact little-endian value. Tags 0 through 5 are unit, u8, bool, u32, u64 and an entity index and generation pair. Invalid input or trailing bytes yield an absent GsColumnValue. For compound codecs pass the typed result from game/data and its final cursor. An absent result or a cursor short of or past the input refuses staging.
* gs_stage_put checks the saved registration, owner, ordinal, row and uniqueness before inserting in entity and column order. Supply the actual page at the given id. Populate the generation from the upcoming entity plan. Page coordinates come from the plan, independently of the ordinal.
* gs_stage_install checks all versions, ownership and destination holes before publishing any values. Rejection keeps the journal open. Success installs rows, advances each touched page version once and clears the journal. gs_stage_rollback discards the journal without modifying the page arenas. Release any external handles the journal held when rolling back.

The provider handles fixed projections and already decoded compound values. It does not define a game/data codec or a caller's destructor.

## Fetch, Query and Holds for game/core

Vendor [shared/core/fetch.lsrk](shared/core/fetch.lsrk) with [shared/core/versions.lsrk](shared/core/versions.lsrk). The [client](shared/core/fetch_test.lsrk) binds the selected page of each upstream query term, including fallback choices. Run once per page in the order planned by the query. Split runs where the selected backing changes.

* Build GsFetchTerm values with gs_fetch_term using the id and version of each selected page. Use one Arena[GsFetchTerm] as the live hold stack per store. gs_fetch_empty returns a closed GsFetchScope.
* gs_fetch_open reports data columns followed by filters into the observer loan, before acquisition. This follows Cursor::start even on a hold conflict. Invoke the registered observer on those ids in order. A read-only scope refuses writers. Writers also require private backing. Failure leaves the stack unchanged.
* gs_fetch_run consumes the upstream membership mask and returns the next ascending GsFetchRun. Resume at start plus count. gs_fetch_find revalidates the live backing and returns a value arena index, or u32 maximum. Term and row are page-local. Keep the scope unique and never reuse a closed token or an arena offset after page replacement.
* gs_fetch_close releases a scope in stack order. For a read visitor that can unwind, use gs_fetch_collect. It copies the selected typed values in row then term order, releases before calling out, and rolls back the result on failure. For a live mutable host visitor, attach gs_fetch_close to the host's scope guard before invoking user code. Never expose mutable references across a reallocation or allow a writer outside this hold stack.

K cannot catch a foreign panic. The detached read path needs no foreign cleanup. Projection into caller-defined references and the guard for a live foreign callback belong to the host.

## Marks and ChangedPages for game/core

Vendor [shared/core/effective.lsrk](shared/core/effective.lsrk). The [client](shared/core/effective_test.lsrk) shows how to combine a sparse member list and two source columns. GsMarkWindow holds the two recent masks, start and prior cutoffs, restore floor and presence. Use gs_window_empty and fill the fields from the side for this word.

* Call gs_visits_new once per scan. gs_marks_page charges GsMarkVisits.pages once per side examined when the column has newer marks, twice with ExcessMarkScan. For a qualifying side, call gs_marks_probe for each 64-row stamp loan. ProbeEveryMark forces the full scan. A newer restore floor returns the whole word without charging any row probes. The remaining cases charge the actual sparse or dense reads, following marks/words.lsrk.
* gs_marks_sparse advances a one-word cursor over sorted absolute ids, counting each consumed id once. Use consecutive aligned word bases. gs_marks_merge unions primary and fallback changes and their current presence. Supply the current presence of both sides even when one side had no changes. GsEffectiveWord.changed includes removals, present holds the effective live subset and selected intersects with the membership word.
* gs_marks_next consumes the selected bits in order. Set present_only for the live subset. The sentinel is 64. Each returned row increments hits. Add the word base to get the absolute index. Use the scan's page and row totals once in gs_meter_pass when metering a presentation.

## Work and PresentWork for game/core

Vendor [shared/core/meter.lsrk](shared/core/meter.lsrk). Its GsPresentWork is the public form of the frozen types.lsrk record used by base/present_work.lsrk. Import that name from only one module. The [client](shared/core/meter_test.lsrk) checks all 54 counter slots, all 77 fault tags, overflow and two stores in one arena.

* gs_meter_open allocates a GsWorkBank in a caller-owned Arena[u64]. Counted 0 is an unmetered release, 1 enables development counters and 2 refuses a reservation. Each bank has its own mask, seed and range. Keep it with its store.
* gs_meter_add and gs_meter_get take the Count tag from types.lsrk for slots 0 through 38, including pages copied, bytes copied and pages allocated at 18, 19 and 20. Slots 39 through 53 follow GsPresentWork field order. gs_meter_present returns the snapshot used by the presentation driver.
* gs_meter_pass adds one scan's actual page and row probes to Count and PresentWork together, then the presentation's visited, copied, allocated, lookups and replayed deltas. Pass the search delta from the consumer's index and the replay delta from GsPreparedBanks. Charge each event once. Temporary list entries and candidate slots have different units from page copies and allocations. Overflow refuses the entire pass.
* gs_meter_reset clears presentation counters or all counters. It preserves fault and permutation controls. gs_meter_fault, gs_meter_inject and gs_meter_permute implement the two-limb mask and ordering seed from base/work.lsrk. Privileged injection belongs only to the unsafe test boundary. Unmetered banks report zero and reject fault injection.

## Component::LISTED for game/render-core

Vendor [shared/listed.lsrk](shared/listed.lsrk) alone for the 16 lines in `game/render-core/src/looks.rs`. The [importing client](shared/listed_test.lsrk) registers Place alongside a stored column and exercises both queries. The [Rust oracle](oracle/listed.rs) reads the constants from the actual macro expansion, checks the marker and verifies the entry in the published look list.

* Construct `GsListed(schema, type_key, list, id, index, class)`. The first four fields are u64 and the last two are u32. The schema owner assigns a fresh nonzero key to each schema and a distinct nonzero type key to each concrete type within it. When using the frozen GsComponent record, widen its nonzero u32 schema key without changing its value. Keep those assignments stable until all queries expire. The type key stands for concrete type identity, independently of the name hash. Use the same schema and type keys at registration and query time.
* For Place, pass `rc_place_list()`, `rc_place_id()`, `rc_place_index()` and `rc_place_class()` in that order. They must equal `0xffc28d752b99bd39`, `0x13b3f5afa0862d1c`, 0 and 2. The render crate owns the value, the pose and its equality.
* Start one empty `Arena[GsListedQuery]` per schema. Call `gs_listed_register(edit rows:, member:, bases:)` for each declaration before publication. The borrowed u64 pairs hold list and base. Use column bases for saved (0) and derived (1) members, look bases for looks (2). The two spaces may share numeric positions. A false result leaves the registration unpublished. Discard an incomplete schema.
* Call `gs_listed_query(edit rows:, schema:, member:, edit bound:)` against that registry. Success returns true and writes a `GsListedQuery` holding the registered `member` and its u32 `slot`. Failure preserves the previous output. Use it only on success. Rebind against the active schema before using a cached declaration. A look slot indexes the look space only.
* `gs_listed_lookup(bases:, list:, index:)` implements the base search used by the store ABI. It returns the first matching base plus index, 4294967296 for absence and 4294967297 for malformed pairs or overflow. This arithmetic alone conveys no type authority.

The owner builds the registry from trusted declarations and keeps it immutable after publication. Plain numeric records do not seal a Rust trait implementation. Rust callers retain their TypeId comparison and registration lifetime.

### Direct store lookup

The [store entry points](base/component.lsrk) use the same widened list and base pairs. Keep `gs_listed_slot` for checked addition. For direct Rust callers use `gs_listed_slot_mode(bases:, list:, index:, wrapping:)` with the effective overflow setting. Only a valid base may wrap. In both modes an absent list returns 4294967296 and malformed pairs return 4294967297. The [comparison](oracle/adapter/lookup.py) checks both settings independently of debug assertions.

## Store group imports

Group writers can copy [shared/groups/fields.lsrk](shared/groups/fields.lsrk) beside a local entry. Import the required records by name, including directly constructed nested records. The root check imports that same file. It checks the 39 frozen numeric layouts against types.lsrk and exercises all 56 public layouts through a second module. New owner fields belong in the extension section of the public file. Do not duplicate them in a group. GsProgress still embeds a private sum.

The first two rows use [shared/lifecycle.lsrk](shared/lifecycle.lsrk). The remaining rows use [shared/groups/fields.lsrk](shared/groups/fields.lsrk). A published layout supplies the shared representation. Group ledgers identify implemented operations and remaining host ownership. Spans have a zero-based first offset and a count. An absent optional index is 4294967295. Handles require validation in the owning bank before use.

| Rust interface | Lines waiting | K imports | Owner contract |
|---|---:|---|---|
| `page::RowKind.copy_page` | 3,574 | `gs_copy_page, gs_copy_initialized` | Select the next source row outside the published prefix. Commit its mask after the clone returns. Use byte copying only for fully initialized allocations. |
| `page::RowKind.drop_row` | 2,943 | `gs_drop_row` | Pass one live word of a detached last-reference page. Commit the returned mask before calling the destructor. Quarantine on unwind. |
| `column::Shared` | 2,937 | `GsShared` | One record per store. Use the work handle for counters, changing and component for the poison cause, and wrote for the unconsumed watch range. |
| `holds::Shape` | 2,902 | `GsShape, GsTerm` | Terms are ordered. Excluded and fell use bit i for term i. The shape owns no column pointers. |
| `work::Inner` | 2,879 | `GsInner, GsMode` | Bind a counter bank, fault masks and optional seed to ties, their key bytes and source locations. See the Work provider for counter operations. |
| `holds::Conflict` | 2,240 | `GsConflict, GsHold` | Map the first conflicting live hold to the location, mutability, query and whole flags and optional via column. |
| `capture::Capture` | 2,068 | `GsCapture, GsAllocator` | Keep tables, fallback and base ranges together with the retained allocator. Use versions.lsrk for pin and release. |
| `column::Side` | 2,063 | `GsSide, GsRecent` | Use a marks bank, a recent index into two eight-word generations with their cutoffs, and private epoch and hash fields. |
| `watch::Watching` | 1,816 | `GsWatching, GsWatchedRow` | Keep watches ordered by index. Repeated watches have distinct rows. Presence distinguishes a missing prior value from a zero-byte value. |
| `Store.bases` | 1,316 | `GsBase` | One ordered range per schema. Use gs_listed_lookup in listed.lsrk on widened pairs. |
| `watch::Wrote` | 1,272 | `GsWrote` | Use owner-relative byte spans and an At index. Reserve first = 4294967295 for a missing byte value. |
| `holds::At` | 1,233 | `GsAt` | File is a UTF-8 span in the location bank. Line and column are one-based. Use its index in holds, ties and watch events. |
| `column_stats::ColumnCounters` | 1,191 | `GsColumnCounters` | Retain four development counts independently of published snapshots. |
| `capture::Replaced` | 1,163 | `GsReplaced` | Keep replaced tables live through installation. Release in column order using the owning store’s poison state. |
| `staged::Staged` | 1,133 | `GsStaged` | Keep the store identity and the by-index fault from batch creation. Use detached.lsrk for journal operations. |
| `indexed::Indexed.values` | 936 | `GsIndexed, GsIndexedValue` | Value handles and generations live in a bank separate from the ordered bands. |
| `prepared::PreparedMap` | 936 | `GsPreparedMap` | Keep published and spare handles alive through settlement. See banks.lsrk for the ordered bank operations. |
| `paged::Node` | 750 | `GsNode` | Retain child, mark and optional table handles. Cache a hash only while hashed is set. |
| `paged::PagedMut` | 631 | `GsPagedMut` | Bind the vector handle, index and serial. Validate the serial before preparing a private writable page. |
| `column::Marked` | 590 | `GsMarked` | The iterator owns its word scratch span, current word, remaining bits and page base. |
| `work::Tie` | 577 | `GsTie, GsEntity` | The location and key address banks owned by the work queue. |
| `indexed::Bands` | 514 | `GsBands, GsBand` | Each listed band retains a prepared map. Track edited band ids independently of sorted pages. |
| `marks::MergePages` | 485 | `GsMergePages` | Primary and fallback spans each retain their own cursor. |
| `marks::MergeMarked` | 404 | `GsMergeMarked` | Keep both iterators and cached lookahead indices. Ready bits select the valid cached indices. |
| `column_stats::ColumnStats` | 323 | `GsColumnStats` | The name is a span into the registered names bank. Store snapshots use u32 counts for page and row positions. |
| `staging::Staging` | 170 | `GsStaging` | Indexed spans name live, free, retired and declaration order storage. |
| `paged_difference::PagedDifference.field` | 119 | `GsPagedDifference` | Field offsets count u32 tags. The a and b offsets count bytes. |
| `sparse::Page` | 117 | `GsSparsePage, GsSparse` | Use 512 rows, eight presence words and a live count. Return empty pages to the inactive range. |

For clone and drop, iterate word numbers 0 through (rows / 64) − 1. A GsRowStep state of 1 carries an absolute row and the next mask. State 0 ends that word. State 2 refuses an invalid width, word number or copied prefix. No published bit precedes a successful clone. See [the client](shared/lifecycle_test.lsrk). The owner calls the registered type-specific operation. A panicking callback must not resume this iteration.

## Component identity, locations and watch events

Import the names below from [operations.lsrk](shared/groups/operations.lsrk) and the records from [fields.lsrk](shared/groups/fields.lsrk). The [client](shared/groups/operations_test.lsrk) exercises them with repeated IDs and repeated watches. The [native owner client](oracle/identity/session.lsrk) and [Rust witness table](oracle/identity/witness.rs) show how to keep original Rust values on the typed side of the boundary.

* **Component identity.** Create empty parallel arenas of u64 keys and GsComponent values for one schema. Assign a stable nonzero key to each concrete TypeId. Give gs_type_bind the macro's ID, LIST, INDEX and CLASS, the nonzero schema number and the maximum number of bindings. A repeat must agree in every field. A separate type may have the same ID and LIST. Resolve with gs_type_resolve using both key and schema. Failure preserves the previous output. Keep gs_listed_lookup for first-base selection and check the actual column type before borrowing it. Keep the schema and its witnesses alive through every capture and query.
* **Source locations.** gs_at_intern accepts an append-only GsAt arena, a file byte arena, the UTF-8 file spelling, one-based line and column, and the byte limit. The same triple receives the same index. A refusal returns 4294967295 without extending either arena. gs_at_resolve checks the index before it writes its result. Retain the original static Location in the parallel host table for callers that return a Rust reference. Keep the table and both arenas live through the last hold, tie or taken event.
* **Watch selection.** gs_watch_select searches only the sorted range in GsWatching.rows. It returns the absolute slot of the last matching registration or 4294967295. Preserve duplicate rows. Skip a poisoned close before checking the column unless WatchReadsPoison is active. A close needs a prior value. WatchEveryRow falls back to the first registration. Charge membership at the caller and repeat the search for WatchExtraWork. The typed column still owns the codec and the open guard.
* **Events.** After encoding, call gs_wrote_publish with the number of registered sites and a valid site index. Use the frozen How values 0 through 4. Pass had and has separately from the byte slices. A missing image requires zero bytes and uses first = 4294967295. A present image may encode to zero bytes. The limit applies to the entire byte bank. Refusal of either copy or event insertion restores the prior byte prefix. Take events together with their byte bank and retain the independent site registry.

## Borrowed column references

The [host lookup](oracle/identity/columns.rs) keeps the original store borrow and column slice together. Bind it with an optional via reference while the store allows table access. The reference must belong to this table. Two stores can have matching column IDs and layouts. Only the original table gives the right reference.

Use the reply from the current `GsHolds.gs_probe` call immediately. The low word carries the continuation, including the fallback request. The high word selects the primary column. The host checks that index and resolves a requested fallback through the same store's binding. A terminal result, a retired slot's refusal, a missing fallback and an out-of-range column yield no reference. Discard old replies when a slot is released or reused. Neither the reply nor the lookup replaces a row guard.

The [native client](oracle/identity/hold_client.rs) uses the original Rust table with the generated K holds session. The [lifetime control](oracle/identity/escape.rs) must fail with E0515 when it tries to return a reference outside the lookup's borrow. The scoped lookup requires a live Store reference and permission for the whole-store checks in columns and fallback.

## Typed group operations

Import [fields.lsrk](shared/groups/fields.lsrk) and [operations.lsrk](shared/groups/operations.lsrk) side by side for the group operations below. Keep these imports in your group source. The crate join validates the public names and stages the two modules when used. The [standalone client](shared/groups/operations_test.lsrk) shows six imported nested run records lent for one call. For an operation linked to a core provider, use its vendor set above. Each owner retains its storage and any live holds while the consumer uses a returned offset. The group that holds a Rust reference still projects that reference and calls any foreign visitor.

| Rust operation | Lines waiting | K operation and source | Contract |
|---|---:|---|---|
| `page::Codec.encode` | 1,897 | [gs_codec_encode](shared/groups/operations.lsrk) | Encode unit, u8, bool, u32, u64 or Entity using the registered scalar tag. A refusal leaves the destination unchanged. |
| `page::Codec.decode` | 1,801 | [gs_stage_scalar](shared/core/detached.lsrk) | Decode a complete isolated value. Reject a malformed flag, trailing bytes or a truncated value. The enclosing reader retains its own cursor. |
| `page::Codec.shape` | 1,642 | [gs_codec_shape](shared/groups/operations.lsrk) | Resolve the descriptor by schema and id from the codec bank. Shape is its owner’s descriptor key. |
| `query::Fetch.item` | 1,558 | [gs_fetch_find](shared/core/fetch.lsrk) | Find the live value offset under a term hold. Revalidate page, kind, version, presence and write authority. |
| `dense::Dense.slices` | 1,368 | [gs_dense_slices](shared/groups/operations.lsrk) | After resolving the dense plan, supply one through six page handles and matching hold slots. A successful call fills the same number of GsRun records. |
| `query::Query.for_each_entity` | 1,208 | [gs_visit_entity](shared/groups/operations.lsrk) | Pass one page of selected membership bits and its generations. Resume at the returned index minus the page base plus one. |
| `Bundle.insert` | 1,133 | [gs_bundle_insert](shared/groups/operations.lsrk) | Use in declaration order on the selected live entity’s private column bank. A stale identity refuses the edit. Release the displaced value handle through its owner. |
| `query::ReadObserver.column` | 1,018 | [gs_fetch_open](shared/core/fetch.lsrk) | Supply observer scratch before acquisition. The observed ids are ordered by data terms then filters. |
| `prepared::PreparedMap.assign` | 936 | [gs_banks_batch](shared/core/banks.lsrk) | Apply the ordered projected assignments under the caller’s epoch. Settle or abort before reusing storage. |
| `Page.for_each_run` | 625 | [gs_page_visit](shared/groups/operations.lsrk) | Return 1 for primary, 2 for fallback, 0 for end and 3 for invalid bounds. Pass zero fallback words when absent. Resume at first plus count. |

## Remaining store callbacks

Import each operation from [callbacks.lsrk](shared/groups/callbacks.lsrk) with [fields.lsrk](shared/groups/fields.lsrk) beside it. The [client](shared/groups/callbacks_test.lsrk) shows legal calls. These are concrete operations on registered projections, immutable handles and row loans. Arbitrary Rust trait implementations still need the typed host boundary. Publication alone does not promote a file in the coverage ledger.

| Rust callback | Waiting lines | K operation | Contract |
|---|---:|---|---|
| `K::Ord.cmp` | 1,106 | `gs_order_bytes` | Compare two order-preserving byte projections. Return 0, 1 or 2 for less, equal or greater. Use a distinct wire projection for Data. |
| `T::Drop.drop` | 1,091 | `gs_value_drop` | Check generation and decrement references in the immutable value bank. Return 0 on refusal, 1 for a remaining owner or 2 to schedule destruction. Finish destruction before slot reuse. |
| `K::Clone.clone` | 1,053 | `gs_key_clone` | Acquire an immutable key handle. Reject stale generations, dead slots and reference-count overflow before the increment. A mutable key needs a typed clone. |
| `paged::Walk.visit` | 750 | `gs_walk_visit` | Append the physical index when presence differs or two present canonical values differ. The caller supplies rows in walk order. Retry on allocation failure. |
| `indexed::Key.write` | 514 | `gs_key_write` | Write the canonical bytes directly for a Data key. For an already validated str, prefix the UTF-8 with its four-byte length. On insufficient space return 2^32 and keep the output unchanged. |
| `indexed::Bands.key` | 514 | `gs_partition_key` | Choose the high bits of an unsigned projected key. Use a shift of 64 for one band. The projection must preserve key order. |
| `indexed::Indexed.find` | 382 | `gs_band_find` | Search sorted unsigned keys in a published band. GsProjection carries the lower-bound rank and an equality bit. The insertion point after the last key is valid. |
| `indexed::Indexed.found` | 382 | `gs_arrival_found` | Publish destination slot, hit flag, predecessor slot and lower-bound slot in four words. Supply the reserved slot for a miss. The absent neighbor is u32::MAX. |
| `Column.derive_whole.test` | 194 | `gs_whole_test` | After the presence and watch gates, test every registered u64 row against the supplied mask and expected pattern. |
| `Column.derive_whole.copy` | 194 | `gs_whole_copy` | Check the complete predicate and destination space before copying selected bits. Publish the new presence only after success. |
| `staging::Staging.live` | 170 | `gs_stage_live` | Test the live bitmap at an old slot. Occupancy is separate from declaration count. |
| `staging::Staging.remap` | 170 | `gs_stage_remap` | Emit old slots in new slot order. Require all live bits and sufficient space before writing. An old slot can be valid even with zero declarations. |
| `staging::Staging.count` | 170 | `gs_declaration_count` | Read the length of a checked declaration span. Return 2^32 on a bad extent. An empty suffix is valid. |
| `staging::Staging.key` | 170 | `gs_declaration_key` | Resolve a declaration offset to its u64 key with a separate presence bit, including a key of u64::MAX. |
| `staging::Staging.kept` | 170 | `gs_declaration_kept` | Use an absolute declaration bitmap. Return 1 to keep, 0 to sort or 2 for an invalid offset or missing word. |
| `guard::Mut.set_if_neq` | 159 | `gs_set_if_neq` | Compare the scalar in a held row before writing and report whether it changed. Mark only on change. |
| `Query.best.key` | 102 | `gs_best_key` | Project a registered u64 field in an interleaved row before calling gs_best. Keep the item under its loan. |
| `Query.nearest.position` | 102 | `gs_nearest_position` | Validate the requested f32 axes and copy the entire point before gs_distance. Checked mode rejects infinities and NaN without a partial write. |
