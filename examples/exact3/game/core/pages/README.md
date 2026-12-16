# Paged resources

This is the pages group of [game core](../PLAN.md). [Coverage](coverage.csv)
records one complete source, two partial sources and ten replayed test
files. See [the audit response](AUDIT-RESPONSE.md) for the
fixes and their checks. The Update 7 receipt stops at rung 2. The full core suites fail
outside the assigned paths. See [REPORT](REPORT.md) for the failures.
Run `./check.sh` with RUST_TREE pointing at Exact3, EXACT3_PIN and
K_PIN set to the two commits under test, LASER and
LASER_LEAN_CHECK on the pinned tools, and CARGO_TARGET_DIR and
LASER_CACHE_DIR pointing at disposable storage. Use `build` for K alone,
`bench` for paired timings. The standalone join uses ../base/join followed by [join](join),
World's resource digest and hash plan, and the four shared modules
listed below. [The join script](oracle/adapter/shared.py) consumes
the original declarations through the lead's internal projection.
The lead includes the shared codec prelude once for the full core build.

## Ownership and interface

The session lends a pool of words. The index owns page allocation,
reference counts, cached sums, path copying, pruning and release.
A map owns one directory root plus a dense keyed row store for non-unit
values. A retained map pins both roots. A range borrows its root, with
a path on the reader's stack. The map publishes edits, invalidates the
affected hashes and refuses access after a mutation unwinds. K orders u32 and i32 index keys.
The selected game type supplies other comparisons and its encoding. A set has
only a directory. Registration owns the list of resource operation ids
and validates it before opening a simulation.

| Rust item | K counterpart | Owner | Reference |
|---|---|---|---|
| trait `PagedResource` | `GcPagedMap` numeric specialization | registration | src/paged.rs#8 |
| function `PagedResource::paged_hash` | `gc_pagehash_call` and `gc_paged_resource_paged_hash` | registration | src/paged.rs#9 |
| function `PagedResource::paged_difference` | `gc_paged_resource_paged_difference` | registration | src/paged.rs#11 |
| function `Registration::paged` | `gc_registration_paged` | registration | src/paged.rs#20 |
| struct `PagedMap` · impl Clone, Data, Default, PartialEq, SavedField | `GcPagedMap` | map | src/paged.rs#57 |
| enum `MapFault` | `GcPagesControl.fault` | map | src/paged.rs#69 |
| function `PagedMap::new` | `gc_pages_create` with `gc_paged_map_new` | map | src/paged.rs#116 |
| function `PagedMap::inject` | `gc_paged_map_inject` | map | src/paged.rs#160 |
| function `PagedMap::storage_rows` | `gc_paged_map_storage_rows` | map | src/paged.rs#173 |
| function `PagedMap::len` | `gc_paged_map_len` | map | src/paged.rs#178 |
| function `PagedMap::is_empty` | `gc_paged_map_is_empty` | map | src/paged.rs#182 |
| function `PagedMap::contains_key` | `gc_paged_map_contains_key` | map | src/paged.rs#186 |
| function `PagedMap::get` | `gc_paged_map_get` | map | src/paged.rs#190 |
| function `PagedMap::update` | `gc_paged_map_update` | map | src/paged.rs#199 |
| function `PagedMap::upsert` | `gc_paged_map_upsert` | map | src/paged.rs#218 |
| function `PagedMap::retain` | `gc_paged_map_retain` | map | src/paged.rs#235 |
| function `PagedMap::insert` | `gc_paged_map_insert` | map | src/paged.rs#252 |
| function `PagedMap::remove` | `gc_paged_map_remove` | map | src/paged.rs#293 |
| function `PagedMap::iter` | `gc_paged_map_iter` | map | src/paged.rs#303 |
| function `PagedMap::first_key` | `gc_paged_map_first_key` | map | src/paged.rs#307 |
| function `PagedMap::pop_first_if` | `gc_paged_map_pop_first_if` | map | src/paged.rs#313 |
| function `PagedMap::range` | `gc_paged_map_range` | map | src/paged.rs#337 |
| function `PagedMap::digest` | `gc_paged_map_digest` | map | src/paged.rs#342 |
| function `PagedMap::changes` | `gc_paged_map_changes` | map | src/paged.rs#364 |
| function `PagedMap::first_difference` | `gc_paged_map_first_difference` | map | src/paged.rs#404 |
| function `PagedMap::depth` | `gc_paged_map_depth` | map | src/paged.rs#426 |
| function `PagedMap::directory_work` | `GcPagesRead.visits`, `GcPagesEdit.copies` and `written` | map | src/paged.rs#432 |
| function `PagedMap::work` | store Work in the adapter, `GcPagesDelta` in K | map | src/paged.rs#436 |
| type alias `EntityMap` | `GcPagedMap` with layout 2 | map | src/paged.rs#530 |
| function `prune_dead_entities` | `gc_prune_dead_entities` | map | src/paged.rs#534 |
| function `PagedMap::prune_dead` | `gc_paged_map_prune_dead` | map | src/paged.rs#545 |
| function `PagedMap::sorted_reader` | `gc_paged_map_sorted_reader` | reader or writer | src/paged/stream.rs#6 |
| function `PagedMap::insert_hinted` | `gc_paged_map_insert_hinted` | reader or writer | src/paged/stream.rs#27 |
| Clone, Default, PartialEq | `gc_pages_fork`, `gc_pages_create`, `gc_paged_map_equal` | map | paged.rs |
| Data encode, decode, shape and SavedField::INLINE | `gc_paged_map_encode`, `gc_paged_map_decode`, `gc_paged_map_shape`, `GC_PAGES_INLINE` | map and codec | paged.rs |
| Index, Node, Range | `GcTicketIndex`, `gc_ticket_commit`, `gc_ord_begin`, `gc_ord_resume` and `gc_pages_*` walks | directory | paged_index.rs |
| PagedDifference, PagedMut, PagedPage, PagedVec | store reexports | game/store | paged.rs |

The typed adapter uses gc_pages_open_turn and gc_pages_next_turn for insert,
remove, pop, update, upsert and hinted fallback. K sets or clears
the persistent poison flag before each user operation. gc_pages_select and
gc_pages_selected stage retain decisions. A separate block root holds
rejected keys in iteration order until all predicates have returned.
Unwinding during selection drops the pending root. gc_pages_wire and
gc_pages_field_done drive Entry and PagedMap encoding and decoding.
gc_pages_field describes both shapes. gc_pages_notify selects the stored
key for a changed row and gc_pages_first retains the earliest difference.
gc_pages_hook identifies a registration, hash or difference request.
gc_pages_range_plan selects the initial bound and reseek policy.
gc_pages_diff_stream selects a retained directory walk or a paired
row traversal. gc_pages_borrow_key enumerates candidate sides.
gc_pages_observe decides which stored keys identify the first pair.
gc_pages_inline and gc_paged_map_shape supply Rust associated constants.
Only the constant bindings run ahead of time. Each instance asks K to
interpret its actual row, stream, codec and comparison requests.

Both typed and numeric streams use gc_paged_map_sorted_reader,
gc_paged_map_insert_hinted and gc_pages_hint_live. The typed driver
lends a guarded window beginning at the requested row and answers
comparisons. The numeric driver in gc_pages_hints uses a whole 32-row
leaf. It checks the leaf number before the live offset. gc_pages_probe
saves its directory path between probes. These two numeric routines
operate on the numeric map only. Neither can borrow an arbitrary Rust
payload. The stream coverage row describes the shared decisions.

The debug faults cover poison, vacancies, allocation, row sharing,
slot identity, row marks, full walks, range start and reseeks, and
different tree heights. Test code may seed faults. Keep the Rust
oracle and generated ABI out of the implementation counts.

## Scope of the implementation

K owns the 32-way directory, split and prune operations, allocation and
release, copy work, ordered cursors, hash walk, merge decisions, stream
commands and validation. The storage contract is in [NOTES](NOTES.md).
The index admits scalar keys directly, or key numbers with explicit
ordering and hash requests. Numeric maps use dense keyed leaves, an
optional second root and u32 payloads. The encode and decode routines
cover u32, signed word and entity keys with u32 or unit values. The user
of a map must select its matching layout. A directory edit returns
presence, old slot, copies and any storage request. A rejected decode
drops its temporary map. A predicate loan supplies decisions for all
entries before a filtered copy can replace the original.

The scratch build replaces all three modules. The [map
driver](oracle/adapter/map.rs) calls game-defined Ord, Data, resource
hooks and capturing callbacks, and handles unwinding. Rust supplies
concrete shape values and renders unsupported diagnostics.

## Published Pages interfaces

The linked build uses the original shared records and operations.

* [blockbind](../shared/blockbind.lsrk) binds the physical leaves to
  GcBoundRow. K retains, detaches, writes, pops and redirects the
  moved row through the directory transaction. One row extent is
  reserved per physical page, including internal and spare pages.
  [loanwork](loanwork.lsrk) observes the path under the same exclusive
  loan to report work. A game value outside the numeric layouts uses
  tag 4, with a host-retained immutable payload behind the word.
* [tickets](../shared/tickets.lsrk) keeps a directory and a 64-row
  binding tree per index. The paired clone, drop and commit own the
  two roots. A vacancy holds its free link in K. The Rust index no
  longer detaches key columns. It supplies the open game handle and
  materializes references lazily so a second version can grow its
  arena while a reference from the first version is live.
* [ordkeys](../shared/ordkeys.lsrk) preserves the query, direction
  and visits across a comparison request. K handles numeric and
  registered Labelled keys. Other orders use the game comparator
  without an outstanding pool borrow. An unwind abandons the path
  before commit and leaves the map poison rule in force.
* [pagehash](../shared/pagehash.lsrk) dispatches the signed map,
  u32 vector, Value and ResourceNested operations. The scratch
  registration binds the pinned producers by fully qualified type
  name and resource ID. Each World slot has one memo, cleared on
  replacement and the first mutable dereference. These producer
  names are local to the oracle. Rust still supplies Data bytes
  for the private payloads, including the signed map which is
  decoded into a temporary K numeric map. Other PagedResource
  implementations retain their own method. Sealed content stays
  on World's path.

The native generator leaves nine arena operations without Rust
bindings. [arena.py](oracle/adapter/arena.py) reads the emitted C
header and generates checked slice loans over initialized GcBoundRow
storage. The capacity and byte budget equal the lent extent. K
reserves the new prefix on growth. No arena pointer escapes. Wasm
keeps the arena inside K, with traces from the lead's test modules.
All four traces run against their committed Rust observations on both
targets. The additional [borrow test](oracle/borrowed.rs) keeps game
records and scalar references live across growth and reuse in a fork.

Both implementation rows remain partial. See the [lead requests](NOTES.md#for-the-lead),
[generic type](repro/entry.lsrk) and [field loan](repro/borrow.lsrk).
The [Store overlay](oracle/adapter/store.py) covers separate reexport
tests for comparisons and supported text.

The oracle has 3,524 source lines including tests and measurement
code. The adapter has 2,375 source lines including scripts. These
counts exclude vector files, trace lists and generated bindings.
Production K in the group's manifest has 2,002 lines before the
lead's prelude and shared sources. Coverage counts only Rust paths
in the ledger.

The public word loan has a u32 length. A pool also refuses to publish
a new root when all nonzero u32 serials are spent. Reusing one would
make a stale handle valid. The caller can enlarge a short loan up to
the ABI limit. The typed adapter uses separate private pools where
each live owner holds a distinct descriptor until Drop. In those
pools gc_pages_private_epoch can roll over the serial before a shared clone. Never expose
the handle of such a pool to a raw client. The growth calculation
saturates at u32::MAX if a complete page still fits. The public
raw path retains its exhaustion refusal.

## Reproduction

Run `./check.sh build` without Rust or `./check.sh` for the whole
receipt. The check sets CARGO_PROFILE_RELEASE_LTO=false for mixed
Cargo and rustc links. For a standalone replay of oracle/evidence.py
from the results directory, export that same setting and preserve the
original tool, pin and tree variables. The check runs stock and linked development and release suites.
It exits nonzero on a mismatch, a build failure or a failed group
check. Shared failures appear in both sections of the evidence.
matched_stock can be true while full_check_passed is false. The full run needs the reference
Cargo cache, Node, and the Bun version named by Exact3 or a newer one. A scratch workspace holds
the integration build. The harness fingerprints the ten source files
and save fixture, runs the nine public test modules against stock Rust,
collects scalar vectors, rejects runtime mutations and compares the test
inventory with the original suite in the linked build. Internal
registration tests run inside game core. A native comparison of the
standalone numeric map with stock Rust exercises 34,815 operations
and a signed-key round trip. It also checks 3,072 batches of hinted
edits against stock streams. Every batch compares canonical bytes,
cached and fresh digests and the results of 129 ordered probes.
The independent typed replay compares
36,876 writes and removals at both page widths with stock PagedVec.
Wasm exercises 18,438 typed edits in addition to the directory replay.
A [sibling client](oracle/cell_graph.lsrk) imports the production
record and checks copy, edit and refusal on native64 and Wasm32.
Wasm also checks 146 cell edits and refusals. The linked client
compares 130 generated signed keys with retained forks and f32
payloads. It checks raw bits, bytes and digests, including both zeros,
both infinities, NaN and subnormals. K carries the float without
arithmetic. A separate three-arm trace checks the
direction and sequence of 685 calls to the comparator. The two store-only projections
use a separate three-arm replay. The map compares canonical encodings,
including stored NaNs and signed zeros. There is no floating-point
arithmetic producing a platform NaN in this code. A computed
NaN would be compared by class. Raw stored values must retain their
bits in a field loan, including the sign of zero and NaN payloads. Read [evidence](evidence.json) and
[research](research.md) for what each run establishes.

The [seeded decoder comparison](oracle/decode.rs) runs 1.2 million
direct calls per numeric layout against the original Rust decoder.
It compares accepted prefixes and digests, all three refusal kinds,
public text, byte offsets and pool cleanup. Regenerated K replay inputs
must match [the committed vectors](oracle/vectors.lsrk) and
[store vectors](oracle/store_vectors.lsrk).

The scratch bindings log only successful K returns for the additional
paging run and the small client. The original test run must reach
[these exports](oracle/adapter/probe.txt). The release client must
reach the [operation-specific returns](oracle/adapter/dispatch.txt)
and produce the same answers as a second executable built against stock
Rust. Replacing a trace segment with the corresponding stock execution
must fail that operation's check. Each required return is also removed
individually with all other return names and the answer preserved.
Ten changed replies must fail specific original tests. They cover
streams, bound rows, resource hashing, retained keys, commit and
ordered comparison. Another probe challenges one actual reply at
each listed entry. [The control builds](oracle/adapter/clients.sh) issue that
call and use the unmodified stock answer, which the sensitivity
test must refuse. [The audit response](AUDIT-RESPONSE.md) explains
the scope and limitations of these checks.
The receipt keeps the generated scalar run's distinct return names,
per-name counts and hashes of the full trace and matched answers.
The complete trace remains in linked.calls in scratch.
The separate retained client measures
allocation traffic on the same two libraries with tracing disabled.
Its clock readings are diagnostic. The allocation check compares the
median bytes per edit at 64,000 and 1,000 entries for maps and sets.

Update 7 sampled pool, turns and the new loanwork file. [Their input hashes](mutation-inputs.tsv)
cover each source, the replay and committed vectors, the actual shared
prelude, the compiler pin and executable. Use oracle/sweep_key.py with
the group path and section name to reproduce a key. [The sample
counts](mutation-sample.tsv) retain the compiler pin for each run.
The other reports retain
their original compiler pin. To repeat the full sample, run from
this directory with TMPDIR in the scratch area. The command uses the
committed vectors and native execution. For cells and keycells it
also runs Wasm boundary probes. The sweep reports any
survivors. Check the reports against [the explanations](mutation-survivors.tsv)
and [the counts](mutation-sample.tsv) with the second command.
[Historical equivalents](mutation-history.tsv) are excluded from this check.

```sh
bash oracle/sweep.sh "$TMPDIR/sweep" $(sed 's/[.]lsrk$//' join) store
python3 oracle/samples.py "$TMPDIR/sweep"
```

## Measurement rule

Measure construction, lookup, and release of a u32 key directory on
ascending input with equal checksums. Alternate order, retain all raw
times and include storage costs. This is a baseline for the experiment.
