# Frozen snapback4 hot-loop selection

[observed] Frozen at Laser commit `7c6ee126` on 2026-11-09 Pacific, before any
speedup/derivation attempt. Pinned product: `ecba83f39e2f8539ffa08d73949e8e953760f3e7`.
The exact 30 source spans are [profiles/loops.json](profiles/loops.json), SHA-256
`e313e40446d1bde483fde1e7120b8c24b3526a504ede0a79235bbd7eb7be91d4`.

[observed] Selection follows profiles, not function names: inspect measured
stacks, expand inline closures to their source traversals, audit literal loops
and iterator expressions, retain source-attributed candidates above about 1%
inclusive workload CPU, then cap at the 30 largest by **maximum inclusive share
in any workload**. The retained cutoff is 4.13%, because more than 30 candidates
exceeded 1%. Discovery spans are retained separately; unlocated symbols and
functions with no source loop are not silently assigned to an invented loop.
The list includes short administrative loops and nested loops. It is not a list
of 30 independent kernels or 30 opportunities to parallelize.

[observed] Time below is **self / inclusive percent of all sampled workload CPU**.
Self means a first-party leaf inside the lexical span; helper time is inclusive,
even if the helper is also first-party. Every workload at or above 1% inclusive
is printed; full microsecond counters, smaller shares and `first_party_under_us`
are in [loop-metrics.json](profiles/loop-metrics.json). The summaries in
[profiles](profiles/README.md) separately rank functions by self and inclusive
CPU and separate first-party code, dependencies, allocator, fixtures and system.
Nested rows overlap: never sum them. A sampled `0.000` self share is not zero cost.

[observed] File/line references below are relative to the pinned product root.
Trip counts come from fixture sizes and source bounds, not dynamic trip counters.
State/write descriptions are source observations; typical counts and complexity
are source-based inferences. All ladder classifications are **[inferred]** under
LLP 0006.043 §3.3 (including its fixed-width state/loop-free-step/bounded-emission
restriction). No certificate, work-efficiency gate (§3.8), proof or derivation was
attempted. Logical substructure is not credited with its enclosing loop's time.


## 1. Interpreter statement dispatch (`statement-dispatch`)

- Source: `snapback4/crates/snapback4-core/src/engine/runner.rs:440` (span 440–667).
- Time: expiry-memory **0.000 / 5.05%**; query **0.000 / 99.95%**.
- Trip count/type: One `Stmt::Return` per isolated unread query; a program-dependent small statement count elsewhere. Element: `&Stmt`.
- Carried state: Runner environment, component/presence state, meter and control-flow outcome; nested statements can access storage.
- Writes/work: Runner locals, dependency/coverage records, return `Value`; nested operations may write the transaction. Work follows executed statements and their nested operations, not source bytes.
- Ladder: not bulk-shaped: general control flow, environment mutation and arbitrary nested operations; here a trip-count-one dispatch loop encloses a large read.

## 2. Page through local aggregate sources (`aggregate-pages`)

- Source: `snapback4/crates/snapback4-core/src/engine/live_aggregate.rs:109` (span 109–151).
- Time: expiry-memory **0.000 / 8.09%**; query **0.013 / 99.82%**.
- Trip count/type: Query: 7,200 source rows in 32-row batches, normally 225 full batches plus an empty terminal batch. Element: a scanned page.
- Carried state: Bounds/cursor, `i128 total`, `any`, meter and Runner authorization/expiry observations.
- Writes/work: Local result accumulator, cursor and read/meter metadata; allocates decoded page vectors. Work follows candidates examined, page fetches, field decoding and keyed lookups.
- Ladder: not bulk-shaped: paginated store calls and growing decoded page objects; the numeric count alone is a smaller monoid-shaped part, not the measured whole loop.

## 3. Authoritative import rows (`seed-rows`)

- Source: `snapback4/crates/snapback4-core/src/engine/mod.rs:1268` (span 1268–1273).
- Time: born-grants **0.000 / 76.42%**; born-rows **0.034 / 77.19%**; expiry-memory **0.000 / 51.15%**.
- Trip count/type: 5,000/20,000 public rows, 1,250/5,000 memberships, or 100/10,000 receipts per fresh import. Element: `(String, Value)`.
- Carried state: Shared transaction, Runner, created/born-row maps, aggregate state, event collection and count.
- Writes/work: SQLite rows/indexes and Runner bookkeeping; partition log appended after the loop. Work follows rows, indexes, constraints and dependent aggregates, plus serialized bytes.
- Ladder: not bulk-shaped: iterations observe and mutate the same transaction and growing identity/event maps.

## 4. Rebuild restored memory indexes: rows (`rebuild-rows`)

- Source: `snapback4/crates/snapback4-device/src/memory.rs:289` (span 289–304).
- Time: diet **0.032 / 53.00%**; expiry-memory **0.019 / 5.19%**.
- Trip count/type: Diet: 100,000 message rows per open; expiry fixture: up to 10,000 receipts plus maintained rows. Element: `((String,String), Image)`.
- Carried state: Growing index directory and sorted page indexes; transient decoded `Value`, id tails and cap counters.
- Writes/work: `state.entries`, with complete encoded index keys and shared row ids. Work follows rows × indexes/components and payload decoding bytes, with ordered insertion cost.
- Ladder: not bulk-shaped: decoding and insertion into growing ordered indexes; current carried state is a collection, not a fixed-width summary.

## 5. Publish staged snapshot pages (`publish-pages`)

- Source: `snapback4/crates/snapback4-device/src/device.rs:891` (span 891–909).
- Time: apply **0.000 / 50.90%**; diet **0.000 / 2.73%**; expiry-memory **0.000 / 9.03%**.
- Trip count/type: Apply: 4,000 staged rows fetched in pages of 500, normally eight full pages and a terminal empty page. Element: staged page.
- Carried state: `after` string cursor, shared transaction, delivery candidates and media/history state.
- Writes/work: Published memory rows, index-loading buffers and device metadata through nested row installation. Work follows staged rows/pages and row payload bytes.
- Ladder: not bulk-shaped: cursor-driven storage traversal plus transactional publication and changing delivery state.

## 6. Install rows from a staged page (`publish-rows`)

- Source: `snapback4/crates/snapback4-device/src/device.rs:893` (span 893–905).
- Time: apply **0.000 / 49.70%**; diet **0.000 / 2.65%**; expiry-memory **0.000 / 8.87%**.
- Trip count/type: Up to 500 `(key, table_name, data)` records per page; 4,000 total per isolated apply.
- Carried state: Last staged key, shared transaction, delivery-candidate set and media records.
- Writes/work: Row images, pending indexes and per-row delivery/media metadata. Work follows rows, JSON bytes and indexes.
- Ladder: not bulk-shaped: row installation mutates several keyed stores and growing publication state.

## 7. Recount candidate rows (`aggregate-rows`)

- Source: `snapback4/crates/snapback4-core/src/engine/live_aggregate.rs:114` (span 114–147).
- Time: expiry-memory **0.000 / 3.89%**; query **0.013 / 49.02%**.
- Trip count/type: Up to 32 `(Value, Vec<u8>)` candidates per batch, 7,200 candidates per isolated query. Expiry fixture also exercises a metered cut.
- Carried state: Cursor bounds, `i128 total`, `any`, meter, beyond-horizon state and next-expiry/read observations.
- Writes/work: Accumulator, bounds and Runner accounting; materializes each candidate. Work follows examined rows, their fields and rule/group predicates.
- Ladder: not bulk-shaped as measured: decoding cursors, metering, authorization and mutable observation state surround the scalar sum; no separate pure reduction was timed.

## 8. Memory range iterator: fetch and decode (`range-rows`)

- Source: `snapback4/crates/snapback4-device/src/memory.rs:574` (span 574–579).
- Time: expiry-memory **0.019 / 2.03%**; query **0.033 / 44.87%**.
- Trip count/type: Usually 32 selected entries per query scan; `take(limit).filter_map(pick).collect()`. Element: `(&Key, &Rc<str>)`.
- Carried state: Ordered range iterator and growing output vector; reads the row-image tree by table/id.
- Writes/work: A vector of decoded `(Value, key bytes)` records; no durable writes. Work follows entries, tree lookups and row/key byte lengths.
- Ladder: not bulk-shaped: pointer-based range traversal, per-row tree probes and recursive decoding, rather than a loop-free step over flat elements.

## 9. Rebuild restored indexes: index definitions (`rebuild-indexes`)

- Source: `snapback4/crates/snapback4-device/src/memory.rs:299` (span 299–303).
- Time: diet **0.032 / 38.95%**; expiry-memory **0.019 / 4.27%**.
- Trip count/type: Diet: two message indexes per restored row. Element: `(&String, &Index)`; other schemas use their own index count.
- Carried state: Shared growing `state.entries`; decoded row and shared encoded id tails.
- Writes/work: One or more ordered index entries per index. Work follows indexes × components/key bytes; word indexes can emit multiple keys.
- Ladder: not bulk-shaped: nested variable key construction and mutation of growing index collections.

## 10. Rebuild restored indexes: generated keys (`rebuild-keys`)

- Source: `snapback4/crates/snapback4-device/src/memory.rs:300` (span 300–302).
- Time: diet **0.016 / 38.91%**; expiry-memory **0.019 / 4.27%**.
- Trip count/type: Diet plain indexes: one `Vec<u8>` key per index per row (200,000 total entries per 100,000-row restore).
- Carried state: Mutable destination index directory/pages and shared row-id/tail handles.
- Writes/work: Packed keys and ids inserted into the relevant memory index. Work follows generated keys, comparisons and page movement, not just input bytes.
- Ladder: not bulk-shaped: ordered index insertion carries and modifies an expanding data structure.

## 11. Visit aggregate maintainers after a write (`maintain-views`)

- Source: `snapback4/crates/snapback4-core/src/engine/maintains.rs:84` (span 84–94).
- Time: expiry-memory **0.000 / 26.17%**.
- Trip count/type: Expiry fixture declares four receipt views; up to four matching `&Maintain` definitions per receipt change.
- Carried state: Runner write/meter state and prepaid flags; each view can observe already-written rows.
- Writes/work: Maintained view rows/indexes and their event/accounting state through `maintain_one`. Work follows affected views and each view's reads/writes.
- Ladder: not bulk-shaped: effectful aggregate maintenance across a shared transaction, including variable nested work.

## 12. Apply per-group aggregate deltas (`apply-view-deltas`)

- Source: `snapback4/crates/snapback4-core/src/engine/maintains.rs:120` (span 120–130).
- Time: expiry-memory **0.038 / 24.24%**.
- Trip count/type: Usually one `(Vec<Value>, i128)` change on insertion or deletion; at most two distinct old/new groups on a move.
- Carried state: Runner transaction, retiring-aggregate map when present, and aggregate error/meter state.
- Writes/work: Target aggregate row/indexes, or retirement map entry. Work follows changed groups and storage operations, not a long sequence of numeric additions.
- Ladder: not bulk-shaped: a short effectful loop calling aggregate row updates; the `i128` value does not make the storage update a reduction.

## 13. Maintain tables depending on membership (`membership-dependents`)

- Source: `snapback4/crates/snapback4-core/src/partition.rs:276` (span 276–379).
- Time: born-grants **0.025 / 23.66%**.
- Trip count/type: Born-grants schema: one dependent content table (`messages`) per membership. Element: `(content_name, Sync)`.
- Carried state: Old/new membership, born-grant/born-row maps, event list, meter and shared transaction.
- Writes/work: Join/scope events, grant bookkeeping and dependent partition state. Work follows audience dependencies and predecessor probes; output depends on prior writes.
- Ladder: not bulk-shaped: cross-record authority transitions with shared keyed state and nested storage probes.

## 14. Load persisted device changes (`restore-rows`)

- Source: `snapback4/crates/snapback4-device/src/memory.rs:144` (span 144–201).
- Time: diet **0.097 / 21.45%**; expiry-memory **0.000 / 4.06%**.
- Trip count/type: Diet: 100,005 `Change` records per restore (100,000 rows plus five metadata changes).
- Carried state: Mutable rows/meta/outbox/base/staged maps; later changes can overwrite or delete earlier identities.
- Writes/work: Canonical row strings and other persisted memory-store maps. Work follows change count, JSON bytes, and ordered map insertion/removal.
- Ladder: not bulk-shaped: ordered replay into growing maps, including deletes and duplicate-key overwrite semantics.

## 15. Validate and stage acquisition events (`stage-events`)

- Source: `snapback4/crates/snapback4-device/src/device/snapshot.rs:72` (span 72–127).
- Time: apply **0.007 / 16.23%**; expiry-memory **0.000 / 1.97%**.
- Trip count/type: Apply: positions `0..=4000`, processing 4,000 event records plus the terminal position. No acquisition markers in that diet request.
- Carried state: Boundary editor, acquisition-marker iterator, expiry clock and staged transaction state.
- Writes/work: Canonical staged row wrappers, staged deletes and boundary metadata. Work follows events/markers, wire payload bytes and keyed storage operations.
- Ladder: not bulk-shaped: mutable acquisition boundaries and identity validation coupled to staged storage writes.

## 16. Fill missing optional/default columns (`materialize-columns`)

- Source: `snapback4/crates/snapback4-core/src/schema.rs:1453` (span 1453–1463).
- Time: apply **0.016 / 4.88%**; diet **0.032 / 11.34%**; query **0.035 / 8.84%**.
- Trip count/type: Typically seven message columns or eight receipt columns per row; message input supplies five fields. Element: `(&String, &ColumnType)`.
- Carried state: Mutable `ObjectFields` map and shared schema/default maps.
- Writes/work: Inserts null, zero or a cloned literal into the row map when missing. Work follows schema columns and lookup/clone cost, not row byte count alone.
- Ladder: not bulk-shaped in the current representation: growing mutable dictionary with copy-on-write access; independent default decisions are only a possible subproblem.

## 17. Serialize and append coalesced events (`event-log-write`)

- Source: `snapback4/crates/snapback4-core/src/partition.rs:704` (span 704–707).
- Time: born-grants **0.000 / 7.61%**; born-rows **0.023 / 9.32%**; expiry-memory **0.019 / 1.17%**.
- Trip count/type: Public-row imports: 5,000 or 20,000 surviving row events per commit; grant events depend on the membership transitions. Element: filtered `&Event`.
- Carried state: Event ordinal, coalescing lookup map from the previous pass, and SQLite transaction.
- Writes/work: Canonical JSON payload and `_log` rows in ordinal order. Work follows retained events, payload bytes and database insertion cost.
- Ladder: not bulk-shaped: serialization of variable payloads plus ordered transactional log effects.

## 18. Update delivered-history membership from events (`history-events`)

- Source: `snapback4/crates/snapback4-device/src/device/history.rs:47` (span 47–65).
- Time: apply **0.040 / 8.93%**.
- Trip count/type: Apply: 4,000 `Event` records; only tables with delivered-history leave policy enter the detailed branch.
- Carried state: Membership/group map, joined-group sets and accumulated rejoined-id sets.
- Writes/work: History membership state and delivered-id sets, later encoded to device metadata. Work follows events, row-field decoding and keyed membership operations.
- Ladder: not bulk-shaped: growing per-group/id sets and authority-sensitive event ordering.

## 19. Check that a row contains every schema column (`check-complete-image`)

- Source: `snapback4/crates/snapback4-core/src/schema.rs:1468` (span 1468–1468).
- Time: apply **0.013 / 1.45%**; diet **0.049 / 3.75%**; expiry-memory **0.023 / 4.90%**; query **0.087 / 8.83%**.
- Trip count/type: Up to seven message or eight receipt column names; short-circuits at the first missing field. Element: `&String` column name with one immutable row.
- Carried state: Boolean all-so-far and iterator position; row and schema are read-only.
- Writes/work: No row writes in this expression: one Boolean result choosing borrowed versus materialized image. Work follows columns and BTree field-lookup/string-comparison cost.
- Ladder: small monoid (logical shape only): AND of independent membership predicates. The keyed lookups remain irregular; this is not a certificate, a flat Boolean input, or an 8.83% speedup opportunity proved.

## 20. Convert wire row fields into typed values (`decode-wire-fields`)

- Source: `snapback4/crates/snapback4-core/src/wire.rs:103` (span 103–106).
- Time: apply **0.149 / 8.54%**.
- Trip count/type: Apply: five supplied message fields per JSON row; schema-dependent counts elsewhere. Element: `(name, serde_json::Value)`.
- Carried state: Growing output BTreeMap and first-error state; recursive column conversion for general values.
- Writes/work: Typed field map and cloned strings/ids. Work follows fields, string bytes and any nested values.
- Ladder: not bulk-shaped as implemented: keyed output construction and variable recursive work/output per general JSON field.

## 21. Probe predecessor membership in pages (`membership-probe-pages`)

- Source: `snapback4/crates/snapback4-core/src/partition.rs:389` (span 389–400).
- Time: born-grants **0.028 / 8.52%**.
- Trip count/type: 32-row batches; born-grants inputs normally have one batch containing the newly inserted membership and no wanted predecessor. Element: scanned page.
- Carried state: Bounds cursor and shared Runner/store; early success Boolean.
- Writes/work: Local decoded pages and cursor only. Work follows rows probed, database search and row decoding.
- Ladder: not bulk-shaped: data-dependent database traversal and early predicate success, not a flat input fold.

## 22. Map index definitions to before/after writes (`make-index-writes`)

- Source: `snapback4/crates/snapback4-core/src/rows.rs:39` (span 39–57).
- Time: apply **0.007 / 5.28%**; born-grants **0.050 / 1.66%**; born-rows **0.000 / 1.68%**; expiry-memory **0.057 / 8.47%**.
- Trip count/type: Two message indexes; schema-dependent receipt/contribution and target indexes. Element: `(index_name, &Index)`.
- Carried state: Growing `Vec<IndexWrite>`, shared immutable row/schema and first-error state.
- Writes/work: Before/after key vectors; oversized-key checks may allocate and sort length vectors. Work follows indexes, generated keys/tokens and encoded bytes.
- Ladder: not bulk-shaped for the generic routine: variable emissions and nested key construction/sorting per index; plain-index independence alone does not meet the loop-free-step interface.

## 23. Advance snapshot audience groups (`snapshot-groups`)

- Source: `snapback4/crates/snapback4-core/src/partition.rs:524` (span 524–566).
- Time: expiry-memory **0.000 / 6.95%**.
- Trip count/type: Expiry fixture: one audience group per populated synced table for alice, with continuation across 500-row pages. Element: `Vec<Value>` group key.
- Carried state: Table/group cursor, after-key, taken/work counts, acquisitions and event vector.
- Writes/work: Snapshot events/acquisition records and continuation cursor. Work follows visited groups and nested row scans, including empty groups.
- Ladder: not bulk-shaped: cursor-driven, audience-sensitive storage traversal with variable output and growing page state.

## 24. Advance snapshot synced tables (`snapshot-tables`)

- Source: `snapback4/crates/snapback4-core/src/partition.rs:504` (span 504–569).
- Time: expiry-memory **0.000 / 6.95%**.
- Trip count/type: Usually one active table per 500-row page; at most the schema's synced-table count (not separately instrumented). Element: `(&str,&Table,&Sync)`.
- Carried state: Cross-table/group snapshot cursor, page budget, event/acquisition vectors and held groups.
- Writes/work: Page events, acquisitions and next cursor; nested groups/rows perform database reads. Work follows tables, groups and selected rows.
- Ladder: not bulk-shaped: heterogeneous nested scans and evolving page/cursor state, not uniform per-table work.

## 25. Fetch live rows of one snapshot group (`snapshot-fetch-pages`)

- Source: `snapback4/crates/snapback4-core/src/partition.rs:632` (span 632–671).
- Time: expiry-memory **0.000 / 6.56%**.
- Trip count/type: Fetch batches are at most 256 rows; normally two fetches fill a 500-row page, with extra scans when rows are filtered. Element: fetched page.
- Carried state: Bounds, live-result vector, examined/exhausted counters, reader and aggregate Runners.
- Writes/work: Decoded/projected live row buffer and read/meter metadata. Work follows rows examined, authorization/aggregate work and payload bytes.
- Ladder: not bulk-shaped: paginated store calls, live aggregate evaluation and variable selection/output.

## 26. Apply each memory IndexWrite (`write-memory-indexes`)

- Source: `snapback4/crates/snapback4-device/src/memory.rs:438` (span 438–451).
- Time: apply **0.040 / 4.80%**; expiry-memory **0.019 / 2.14%**.
- Trip count/type: Apply: two plain message index definitions per row, each normally producing one after-key and no before-key. Element: `IndexWrite`.
- Carried state: Mutable index directory, loading/replacing mode and written-entry count.
- Writes/work: Packed keys/ids appended to pending index buffers or inserted/deleted in ordered indexes. Work follows changed keys and index maintenance cost.
- Ladder: not bulk-shaped: growing indexes, mode-dependent mutations and nested before/after set differences.

## 27. Select/project rows in a snapshot fetch (`snapshot-candidates`)

- Source: `snapback4/crates/snapback4-core/src/partition.rs:649` (span 649–667).
- Time: expiry-memory **0.000 / 4.63%**.
- Trip count/type: Up to 256 `(Value, Vec<u8>)` candidates per fetch; total includes expired/unauthorized candidates as well as returned rows.
- Carried state: Bounds cursor, live vector, certified aggregate iterator and authorization/aggregate Runners.
- Writes/work: Projected live rows and continuation/read metadata. Work follows candidate count and field/aggregate/rule evaluation, not output count alone.
- Ladder: not bulk-shaped: shared cursor and authorization state, recursive row projection and optional aggregate evaluation.

## 28. Recursively validate JSON object entries (`validate-json-map`)

- Source: `snapback4/crates/snapback4-core/src/json_codec.rs:39` (span 39–39).
- Time: apply **0.042 / 4.22%**.
- Trip count/type: Apply request objects typically have three to five keys (root, event and row objects); nested object visits repeat across 4,000 events. Element: parsed map key/value.
- Carried state: Serde parser cursor, recursive nesting stack and error state.
- Writes/work: No retained tree: discards validated values and returns unit. Work follows bytes/tokens and nesting, including validation in descendants.
- Ladder: not bulk-shaped as measured: recursive JSON grammar validation with a nesting stack and variable subvalue work; this is not a flat stage-1 byte classification loop.

## 29. Recursively validate JSON array entries (`validate-json-array`)

- Source: `snapback4/crates/snapback4-core/src/json_codec.rs:36` (span 36–36).
- Time: apply **0.000 / 4.22%**.
- Trip count/type: Apply: outer event array has 4,000 elements; each element is a nested event object. Element: parsed arbitrary JSON value.
- Carried state: Serde parser cursor, recursive stack and error state.
- Writes/work: No retained tree: unit after successful validation. Work follows array elements and all recursively consumed JSON bytes/tokens.
- Ladder: not bulk-shaped: unbounded generic recursive subvalue parsing per element and nesting state. Its inclusive share overlaps the map validator.

## 30. Decode a stored key tuple (`decode-key-components`)

- Source: `snapback4/crates/snapback4-core/src/key.rs:105` (span 105–128).
- Time: query **0.091 / 4.13%**.
- Trip count/type: Query contribution keys normally contain group chat/principal, expiry and id (about four scalar components). Element: variable-width tagged component.
- Carried state: Remaining-byte cursor and growing decoded `Vec<Value>`; strings call the inner escape decoder.
- Writes/work: Decoded scalar values and owned string/byte buffers. Work follows key bytes and component types, not a fixed per-component step.
- Ladder: not bulk-shaped in this form: variable-stride parsing and variable-length string emission/growing output; byte-level subkernels would need their own extraction and measurement.
