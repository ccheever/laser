#!/usr/bin/env python3
"""Render the frozen list from measured spans plus source-review notes."""
import json
import pathlib
base=pathlib.Path(__file__).resolve().parent
loops=json.loads((base/'loops.json').read_text())
metrics=json.loads((base/'loop-metrics.json').read_text())
# These are source inspection notes, not benchmark or derivation results.
notes={
'statement-dispatch':('Interpreter statement dispatch',
'One `Stmt::Return` per isolated unread query; a program-dependent small statement count elsewhere. Element: `&Stmt`.',
'Runner environment, component/presence state, meter and control-flow outcome; nested statements can access storage.',
'Runner locals, dependency/coverage records, return `Value`; nested operations may write the transaction. Work follows executed statements and their nested operations, not source bytes.',
'not bulk-shaped: general control flow, environment mutation and arbitrary nested operations; here a trip-count-one dispatch loop encloses a large read.'),
'aggregate-pages':('Page through local aggregate sources',
'Query: 7,200 source rows in 32-row batches, normally 225 full batches plus an empty terminal batch. Element: a scanned page.',
'Bounds/cursor, `i128 total`, `any`, meter and Runner authorization/expiry observations.',
'Local result accumulator, cursor and read/meter metadata; allocates decoded page vectors. Work follows candidates examined, page fetches, field decoding and keyed lookups.',
'not bulk-shaped: paginated store calls and growing decoded page objects; the numeric count alone is a smaller monoid-shaped part, not the measured whole loop.'),
'seed-rows':('Authoritative import rows',
'5,000/20,000 public rows, 1,250/5,000 memberships, or 100/10,000 receipts per fresh import. Element: `(String, Value)`.',
'Shared transaction, Runner, created/born-row maps, aggregate state, event collection and count.',
'SQLite rows/indexes and Runner bookkeeping; partition log appended after the loop. Work follows rows, indexes, constraints and dependent aggregates, plus serialized bytes.',
'not bulk-shaped: iterations observe and mutate the same transaction and growing identity/event maps.'),
'rebuild-rows':('Rebuild restored memory indexes: rows',
'Diet: 100,000 message rows per open; expiry fixture: up to 10,000 receipts plus maintained rows. Element: `((String,String), Image)`.',
'Growing index directory and sorted page indexes; transient decoded `Value`, id tails and cap counters.',
'`state.entries`, with complete encoded index keys and shared row ids. Work follows rows × indexes/components and payload decoding bytes, with ordered insertion cost.',
'not bulk-shaped: decoding and insertion into growing ordered indexes; current carried state is a collection, not a fixed-width summary.'),
'publish-pages':('Publish staged snapshot pages',
'Apply: 4,000 staged rows fetched in pages of 500, normally eight full pages and a terminal empty page. Element: staged page.',
'`after` string cursor, shared transaction, delivery candidates and media/history state.',
'Published memory rows, index-loading buffers and device metadata through nested row installation. Work follows staged rows/pages and row payload bytes.',
'not bulk-shaped: cursor-driven storage traversal plus transactional publication and changing delivery state.'),
'publish-rows':('Install rows from a staged page',
'Up to 500 `(key, table_name, data)` records per page; 4,000 total per isolated apply.',
'Last staged key, shared transaction, delivery-candidate set and media records.',
'Row images, pending indexes and per-row delivery/media metadata. Work follows rows, JSON bytes and indexes.',
'not bulk-shaped: row installation mutates several keyed stores and growing publication state.'),
'aggregate-rows':('Recount candidate rows',
'Up to 32 `(Value, Vec<u8>)` candidates per batch, 7,200 candidates per isolated query. Expiry fixture also exercises a metered cut.',
'Cursor bounds, `i128 total`, `any`, meter, beyond-horizon state and next-expiry/read observations.',
'Accumulator, bounds and Runner accounting; materializes each candidate. Work follows examined rows, their fields and rule/group predicates.',
'not bulk-shaped as measured: decoding cursors, metering, authorization and mutable observation state surround the scalar sum; no separate pure reduction was timed.'),
'range-rows':('Memory range iterator: fetch and decode',
'Usually 32 selected entries per query scan; `take(limit).filter_map(pick).collect()`. Element: `(&Key, &Rc<str>)`.',
'Ordered range iterator and growing output vector; reads the row-image tree by table/id.',
'A vector of decoded `(Value, key bytes)` records; no durable writes. Work follows entries, tree lookups and row/key byte lengths.',
'not bulk-shaped: pointer-based range traversal, per-row tree probes and recursive decoding, rather than a loop-free step over flat elements.'),
'rebuild-indexes':('Rebuild restored indexes: index definitions',
'Diet: two message indexes per restored row. Element: `(&String, &Index)`; other schemas use their own index count.',
'Shared growing `state.entries`; decoded row and shared encoded id tails.',
'One or more ordered index entries per index. Work follows indexes × components/key bytes; word indexes can emit multiple keys.',
'not bulk-shaped: nested variable key construction and mutation of growing index collections.'),
'rebuild-keys':('Rebuild restored indexes: generated keys',
'Diet plain indexes: one `Vec<u8>` key per index per row (200,000 total entries per 100,000-row restore).',
'Mutable destination index directory/pages and shared row-id/tail handles.',
'Packed keys and ids inserted into the relevant memory index. Work follows generated keys, comparisons and page movement, not just input bytes.',
'not bulk-shaped: ordered index insertion carries and modifies an expanding data structure.'),
'maintain-views':('Visit aggregate maintainers after a write',
'Expiry fixture declares four receipt views; up to four matching `&Maintain` definitions per receipt change.',
'Runner write/meter state and prepaid flags; each view can observe already-written rows.',
'Maintained view rows/indexes and their event/accounting state through `maintain_one`. Work follows affected views and each view\'s reads/writes.',
'not bulk-shaped: effectful aggregate maintenance across a shared transaction, including variable nested work.'),
'apply-view-deltas':('Apply per-group aggregate deltas',
'Usually one `(Vec<Value>, i128)` change on insertion or deletion; at most two distinct old/new groups on a move.',
'Runner transaction, retiring-aggregate map when present, and aggregate error/meter state.',
'Target aggregate row/indexes, or retirement map entry. Work follows changed groups and storage operations, not a long sequence of numeric additions.',
'not bulk-shaped: a short effectful loop calling aggregate row updates; the `i128` value does not make the storage update a reduction.'),
'membership-dependents':('Maintain tables depending on membership',
'Born-grants schema: one dependent content table (`messages`) per membership. Element: `(content_name, Sync)`.',
'Old/new membership, born-grant/born-row maps, event list, meter and shared transaction.',
'Join/scope events, grant bookkeeping and dependent partition state. Work follows audience dependencies and predecessor probes; output depends on prior writes.',
'not bulk-shaped: cross-record authority transitions with shared keyed state and nested storage probes.'),
'restore-rows':('Load persisted device changes',
'Diet: 100,005 `Change` records per restore (100,000 rows plus five metadata changes).',
'Mutable rows/meta/outbox/base/staged maps; later changes can overwrite or delete earlier identities.',
'Canonical row strings and other persisted memory-store maps. Work follows change count, JSON bytes, and ordered map insertion/removal.',
'not bulk-shaped: ordered replay into growing maps, including deletes and duplicate-key overwrite semantics.'),
'stage-events':('Validate and stage acquisition events',
'Apply: positions `0..=4000`, processing 4,000 event records plus the terminal position. No acquisition markers in that diet request.',
'Boundary editor, acquisition-marker iterator, expiry clock and staged transaction state.',
'Canonical staged row wrappers, staged deletes and boundary metadata. Work follows events/markers, wire payload bytes and keyed storage operations.',
'not bulk-shaped: mutable acquisition boundaries and identity validation coupled to staged storage writes.'),
'materialize-columns':('Fill missing optional/default columns',
'Typically seven message columns or eight receipt columns per row; message input supplies five fields. Element: `(&String, &ColumnType)`.',
'Mutable `ObjectFields` map and shared schema/default maps.',
'Inserts null, zero or a cloned literal into the row map when missing. Work follows schema columns and lookup/clone cost, not row byte count alone.',
'not bulk-shaped in the current representation: growing mutable dictionary with copy-on-write access; independent default decisions are only a possible subproblem.'),
'event-log-write':('Serialize and append coalesced events',
'Public-row imports: 5,000 or 20,000 surviving row events per commit; grant events depend on the membership transitions. Element: filtered `&Event`.',
'Event ordinal, coalescing lookup map from the previous pass, and SQLite transaction.',
'Canonical JSON payload and `_log` rows in ordinal order. Work follows retained events, payload bytes and database insertion cost.',
'not bulk-shaped: serialization of variable payloads plus ordered transactional log effects.'),
'history-events':('Update delivered-history membership from events',
'Apply: 4,000 `Event` records; only tables with delivered-history leave policy enter the detailed branch.',
'Membership/group map, joined-group sets and accumulated rejoined-id sets.',
'History membership state and delivered-id sets, later encoded to device metadata. Work follows events, row-field decoding and keyed membership operations.',
'not bulk-shaped: growing per-group/id sets and authority-sensitive event ordering.'),
'check-complete-image':('Check that a row contains every schema column',
'Up to seven message or eight receipt column names; short-circuits at the first missing field. Element: `&String` column name with one immutable row.',
'Boolean all-so-far and iterator position; row and schema are read-only.',
'No row writes in this expression: one Boolean result choosing borrowed versus materialized image. Work follows columns and BTree field-lookup/string-comparison cost.',
'small monoid (logical shape only): AND of independent membership predicates. The keyed lookups remain irregular; this is not a certificate, a flat Boolean input, or an 8.83% speedup opportunity proved.'),
'decode-wire-fields':('Convert wire row fields into typed values',
'Apply: five supplied message fields per JSON row; schema-dependent counts elsewhere. Element: `(name, serde_json::Value)`.',
'Growing output BTreeMap and first-error state; recursive column conversion for general values.',
'Typed field map and cloned strings/ids. Work follows fields, string bytes and any nested values.',
'not bulk-shaped as implemented: keyed output construction and variable recursive work/output per general JSON field.'),
'membership-probe-pages':('Probe predecessor membership in pages',
'32-row batches; born-grants inputs normally have one batch containing the newly inserted membership and no wanted predecessor. Element: scanned page.',
'Bounds cursor and shared Runner/store; early success Boolean.',
'Local decoded pages and cursor only. Work follows rows probed, database search and row decoding.',
'not bulk-shaped: data-dependent database traversal and early predicate success, not a flat input fold.'),
'make-index-writes':('Map index definitions to before/after writes',
'Two message indexes; schema-dependent receipt/contribution and target indexes. Element: `(index_name, &Index)`.',
'Growing `Vec<IndexWrite>`, shared immutable row/schema and first-error state.',
'Before/after key vectors; oversized-key checks may allocate and sort length vectors. Work follows indexes, generated keys/tokens and encoded bytes.',
'not bulk-shaped for the generic routine: variable emissions and nested key construction/sorting per index; plain-index independence alone does not meet the loop-free-step interface.'),
'snapshot-groups':('Advance snapshot audience groups',
'Expiry fixture: one audience group per populated synced table for alice, with continuation across 500-row pages. Element: `Vec<Value>` group key.',
'Table/group cursor, after-key, taken/work counts, acquisitions and event vector.',
'Snapshot events/acquisition records and continuation cursor. Work follows visited groups and nested row scans, including empty groups.',
'not bulk-shaped: cursor-driven, audience-sensitive storage traversal with variable output and growing page state.'),
'snapshot-tables':('Advance snapshot synced tables',
'Usually one active table per 500-row page; at most the schema\'s synced-table count (not separately instrumented). Element: `(&str,&Table,&Sync)`.',
'Cross-table/group snapshot cursor, page budget, event/acquisition vectors and held groups.',
'Page events, acquisitions and next cursor; nested groups/rows perform database reads. Work follows tables, groups and selected rows.',
'not bulk-shaped: heterogeneous nested scans and evolving page/cursor state, not uniform per-table work.'),
'snapshot-fetch-pages':('Fetch live rows of one snapshot group',
'Fetch batches are at most 256 rows; normally two fetches fill a 500-row page, with extra scans when rows are filtered. Element: fetched page.',
'Bounds, live-result vector, examined/exhausted counters, reader and aggregate Runners.',
'Decoded/projected live row buffer and read/meter metadata. Work follows rows examined, authorization/aggregate work and payload bytes.',
'not bulk-shaped: paginated store calls, live aggregate evaluation and variable selection/output.'),
'write-memory-indexes':('Apply each memory IndexWrite',
'Apply: two plain message index definitions per row, each normally producing one after-key and no before-key. Element: `IndexWrite`.',
'Mutable index directory, loading/replacing mode and written-entry count.',
'Packed keys/ids appended to pending index buffers or inserted/deleted in ordered indexes. Work follows changed keys and index maintenance cost.',
'not bulk-shaped: growing indexes, mode-dependent mutations and nested before/after set differences.'),
'snapshot-candidates':('Select/project rows in a snapshot fetch',
'Up to 256 `(Value, Vec<u8>)` candidates per fetch; total includes expired/unauthorized candidates as well as returned rows.',
'Bounds cursor, live vector, certified aggregate iterator and authorization/aggregate Runners.',
'Projected live rows and continuation/read metadata. Work follows candidate count and field/aggregate/rule evaluation, not output count alone.',
'not bulk-shaped: shared cursor and authorization state, recursive row projection and optional aggregate evaluation.'),
'validate-json-map':('Recursively validate JSON object entries',
'Apply request objects typically have three to five keys (root, event and row objects); nested object visits repeat across 4,000 events. Element: parsed map key/value.',
'Serde parser cursor, recursive nesting stack and error state.',
'No retained tree: discards validated values and returns unit. Work follows bytes/tokens and nesting, including validation in descendants.',
'not bulk-shaped as measured: recursive JSON grammar validation with a nesting stack and variable subvalue work; this is not a flat stage-1 byte classification loop.'),
'validate-json-array':('Recursively validate JSON array entries',
'Apply: outer event array has 4,000 elements; each element is a nested event object. Element: parsed arbitrary JSON value.',
'Serde parser cursor, recursive stack and error state.',
'No retained tree: unit after successful validation. Work follows array elements and all recursively consumed JSON bytes/tokens.',
'not bulk-shaped: unbounded generic recursive subvalue parsing per element and nesting state. Its inclusive share overlaps the map validator.'),
'decode-key-components':('Decode a stored key tuple',
'Query contribution keys normally contain group chat/principal, expiry and id (about four scalar components). Element: variable-width tagged component.',
'Remaining-byte cursor and growing decoded `Vec<Value>`; strings call the inner escape decoder.',
'Decoded scalar values and owned string/byte buffers. Work follows key bytes and component types, not a fixed per-component step.',
'not bulk-shaped in this form: variable-stride parsing and variable-length string emission/growing output; byte-level subkernels would need their own extraction and measurement.')
}
header='''# Frozen snapback4 hot-loop selection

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

'''
lines=[header]
for rank,(id,file,start,end) in enumerate(loops,1):
    title,trip,state,writes,kind=notes[id]
    times=[]
    for w,v in metrics.items():
        m=v['loops'][id]
        if m.get('inclusive_us',0)/v['cpu_us']>=.01:
            times.append(f"{w} **{100*m.get('self_us',0)/v['cpu_us']:.3f} / {100*m.get('inclusive_us',0)/v['cpu_us']:.2f}%**")
    lines += [f'## {rank}. {title} (`{id}`)', '',
              f'- Source: `{file}:{start}` (span {start}–{end}).',
              '- Time: '+ '; '.join(times)+'.',
              '- Trip count/type: '+trip,
              '- Carried state: '+state,
              '- Writes/work: '+writes,
              '- Ladder: '+kind, '']
(base.parent/'HOT-LOOPS.md').write_text('\n'.join(lines))
print('Rendered',len(loops),'frozen entries')
