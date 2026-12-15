# Collection engine

Experimental port of exact-collection. Names in the second column omit
the col_ function prefix. Each group lists the cooperating entry points.
The typed Rust façade presents the original public names and lifetimes.
K receives words, slots and byte slices. The adapter supplies storage
for the typed projections and invokes Store, callback and OS operations.
See coverage.csv for the evidence behind each group.

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| layout, storage | layout.lsrk, storage.lsrk | Key and record codecs own byte order, length checks and output publication |
| layout::MAX_APART, storage::{field_key, Summary} | collection-api apart bound and summary, notice_field | collection-api owns the field layout |
| layout::layout_key | layout_key | Layout writer |
| storage::{collection_prefix,head_key,state_key,primary_key,marker,order_key} | collection_prefix, head_key, state_key, primary_begin and primary_push, marker, database_key | Storage writer borrows descriptor and values |
| storage::PrimaryRecord {body,identity,position,generation,stamp,apart}, encode, decode | primary_encode, primary_decode, check_record, record_fill and the collection-api word layout | Record arena owns rows and summaries |
| Engine, new, new_with_local_collections | partition, grant, engine_schema, engine_open, engine_index and engine_event | Partition owns authority, jobs, tickets, lease, maintenance debt, durable bit and store handle |
| PreparedOpen, flat, take_layout, attach | flat_begin, flat_step, layout_step and engine_open | Preparation owns unpublished layout until taken or committed |
| Engine::{store,into_store} | caller borrow and move of the opaque Store handle | Borrow or transfer host handle |
| Engine::{source_grant,source_grant_for,source_read_grant,end_grant,lose_reply} | engine_gate, engine_find, ticket_filter, lease_close and engine_event | Partition validates grant, retires tickets and fences unknown replies |
| PartitionGrant, begin_page, cancel_page, apply, repeated_head, fits_packet | engine_gate, ticket_add, ticket_filter, apply_begin, engine_repeat and engine_packet | Grant borrows engine. Only committed work publishes edits |
| SourceGrant, resume, record, records | engine_resume, record_key and record_scan | Bound source borrows partition and lends record bytes to visitor |
| SourceGrant::{begin_page,cancel_page,apply,apply_with_records,apply_with_local,fits_packet,fits_packet_with_local} | engine_gate, ticket_add, ticket_filter, engine_answer, apply_begin, engine_stage, engine_extra and engine_packet | Source checks precede admission. Partition charges staged edits and discards on refusal |
| Engine::{resume,lookup,coverage,apply_local,mark_hole,maintain,maintenance_owed,reclaim,page_visits} | engine_resume, engine_record, mark_request, local_point, marks_stage, engine_work, engine_event, reap_init and point_count | Partition owns marks, generation counters, reclaim cursors and debug visit counters |
| OriginLinks, ProjectedOrigin, ProjectedOrigin::LINKS | origin_select, catalog and the caller projection callback | Descriptor selects projection once |
| Engine::{new_origin,new_origin_selected,confirm_origin}, OriginPort::{open,head,edit,read} | origin_tx, origin_select, origin_gate, origin_confirm, recover, origin_decode, origin_edit and project_begin | Origin owns epoch and catalog authority, partition owns fence |
| Engine::{open,open_for,move_to,demand_generation,current,close,take_receipt,return_credit} | refresh, lease_equal, lease_open, lease_publish, lease_move, lease_live, lease_close, lease_pending and lease_credit | Window owns one lease and credit, revision, presented base, pending refresh and repair |
| View {head,anchor,low,high}, rows | run_walk, run_take, lease_settle, view_index and view_slot with a borrowed typed iterator | Lease owns held run, readers borrow the visible range |
| Checkpoint {id,page,next,rows}, new, matches_rows | checkpoint_new, checkpoint_read, checkpoint_write and matches_rows | Page derives private offset, active and staging spaces, validates digest |
| PagedCollection, admit, attach, prepare_open | page_admit, page_fields, page_layout, flat_begin and flat_step | Admitted descriptor owns declaration digest |
| PreparedPages, attach | flat_step, page_resume and page_probe | Preparation transfers ownership to served store |
| ServedPages, page, read, store, into_store, maintain, reclaim | page_plan, project_begin, host Store borrow and move, engine_work and page_reclaim | Page session owns visible space and retired jobs |
| ServedPage, head, checkpoint, rank_rows, commit | paged_head, page_receipt, page_rank, page_walk, page_stage, page_post, page_submit, page_commit and page_publish | Attempt owns staged records until strict commit. Cancellation discards staging |
| Probe support (private to file-host) Layout, Shape, Edit, Version, key, span, demand | probe_schema, probe_size, probe_edit, probe_text, probe_bytes, probe_cuts and probe_demand | Probe schedule owns fixture and edits |
| Probe Backend, Operation, Timed, Commit, Metered, Open, native, sqlite, Given, Asked | probe_resource, probe_timed, probe_name, probe_begin, probe_offer, probe_meter, probe_serve, probe_pending, probe_given and probe_ask | Meter owns counters. Host performs clock and storage requests |
| Probe Label, Traffic, Totals, Reply, Between, ns, event, calls, pace, run | probe_sync, probe_measure, probe_pace, probe_lines, probe_format, probe_io, probe_totals, probe_times, probe_ns, probe_call, probe_rank, probe_wait, probe_prepare and probe_args | Driver owns schedule and printed fields |

## Checks

Run `./check.sh` in this directory and `./check.sh bench` for the timing experiment.
The first workload is collection prefix construction over the same sequence of
u32 IDs, using optimized builds and a checksum. Report alternating raw pairs
and peak memory, with no adoption inference. The host owns ABI transport.
An unexpected trap invalidates unpublished outputs and leaves charge unknown.

The item table maps K entry points. The row notes in coverage.csv limit
each claim to the logic K executes. Source counts below use newline
bytes and exclude generated bindings, recorded vectors and evidence.

| Source | Lines |
| --- | ---: |
| Local implementation and declarations in K | 6,349 |
| Vendored K | 5,542 |
| Adapter Rust fragments | 6,653 |
| Python adapter generator | 691 |
| Oracle Rust outside the adapter | 6,508 |
| K replay and guard tests | 4,268 |
| Oracle Python outside the adapter | 1,919 |
| Wasm runner in JavaScript | 14 |
| Shell entry point | 30 |

The adapter and oracle are test infrastructure. Only the pinned Rust
inventory in coverage.csv contributes to the ported-line counts.

## Persistent state

ColSpans and ColWrites own native arenas. Ticket storage is portable.
The adapter lends zeroed capacity for the live book and each batch journal.
K lays out records, owns the nonce and sorted index, prunes history,
compacts live bytes and publishes the journal. A capacity reply requests
a larger loan with the original bytes preserved. A failed batch drops the
journal. The private unit test reads a projection of the committed index.
The adapter uses collection-api Wire to transport a ticket without its
last eight nonce bytes, and passes the nonce separately.

Layout preparation uses layout_begin, layout_value and layout_step.
K selects the access method, ranges, probe order, writes and errors.
The adapter supplies catalog words and store replies. It translates
the admitted entries back into a Store batch. A layout session ends
on a terminal response or by discarding its unpublished heap.

The reclamation index uses jobs_scan and jobs_visit to load the durable
rows. The host lends index words and payload bytes. K owns the ordering,
the version lookup, the transient pressure flag and deletion. Staged jobs
use a separate index and merge only on commit. Only private Rust tests
can request a map view of the keys.

Origin selection uses origin_link, origin_select, origin_gate and recover.
The origin_tx cursor selects preparation, commit and confirmation. K holds
the failure state and the admitted catalog across operations. The shim
performs get_many, the optional family probe, and a strict commit for
a new origin. For ordered reads K retains positions, chooses the gather,
checks completeness and supplies the output slots through project_next. Callers supply their
product-specific links.

The origin edit journal lives in origin_records.lsrk. K retains the
first primary read per key, constructs and validates the locator
gather, stages successive changes, checks collisions and emits the
final write set. Rust submits the requested Store operations.

Page admission, flat inspection and resume are in served_page.lsrk.
K identifies the rank slot and apart fields, selects the requested reads
and visits, decodes checkpoints and distinguishes migration from damage.
The host supplies typed descriptors and the storage session.

Run `./check.sh audit` with kmutate on PATH for the separate automated
mutation sample. The default budget is 40 per implementation file.
Set COL_FAULTS to change the budget and COL_SEED to change the seed.
The default seed is 1. The [second sample](oracle/sample-audit.tsv)
uses `COL_SEED=2 COL_FAULTS=20 ./check.sh audit`.
Each temporary copy joins its local K sources and runs laser test on
the committed vectors. The baseline covers all callers of the file.
Declaration hashes restrict a single change to its transitive callers.
A documented equivalence requires the file, line, class, original and
replacement to match mutation-survivors.tsv. Every other survivor makes
the command fail. The checked-in [sample](oracle/sampled.tsv) gives
both the original result and the disposition after testing the missed
faults. To test a subset, run `./check.sh audit storage.lsrk tickets.lsrk`.
The host session checks rebuild and link the owners in the copy.

Page writes use page_walk and page_plan to issue mark, gather, point
and retirement work. Page sessions retain the checkpoint and debt flags
in K word buffers. Typed rows and product descriptors are borrowed.
page_commit selects token refusal, retry or strict submission. K stages
the checkpoint words and uses page_post and page_submit to select
the next operation after every storage completion. The
host applies the selected operations to the partition. The page set
in pages.lsrk is shared with replacement batches.

Point edits use point_position, rows_slot and the point action
sequence in point_apply.lsrk. K owns gathering, duplicate detection,
slot selection, generation checks, write ordering and final counts.
The row_load and write_next cursors select retained heaps and the
next write. The adapter lends the key and index buffers. It also lends typed slots
for the original API values associated with the K index. These slots
and the unpublished write owner expire together.

Replacement batches use apply_begin, apply_delta and page_protect.
delta_step and replace_step own the row, omission and run indices.
K binds the source, schedules ticket and coverage lookups, enforces
the offered range and journals deferred effects. The adapter projects
the selected edits into typed values and dispatches point and mark calls.

Coverage uses marks_stage to request both endpoint reads, the bounded
change scan, run updates, retirements, job creation and writeback.
mark_range, mark_overlay and mark_write control the scan bounds,
overlay precedence and publication. Point and counter buffers belong
to one unpublished batch.
K owns their layout and the live, retired and durable flags. The
caller frees those buffers after publication or refusal.

Reclamation uses reap_init, reap_next, reap_visit, reap_emit and
reap_save. K owns the visit limit, bounded delete groups, progress
and the fallback cursor. reclaim_batch and reclaim_drain determine
when to submit or resume. Rust performs ordered Store ranges, forwards
the requests and presents the selected deletion log as a Store batch.

The view index uses view_edit, view_slot, view_range and view_index.
The adapter lends slots for typed row and point projections. K owns
the sorted index, notice selection, cache budget and field reuse.
notice_walk, notice_visit and notice_update choose the pass, item and
action. The receipt diff uses the wire representation of each held value.

The window controller in window.lsrk uses a 15-word lease frame and
a session counter. lease_equal and refresh route each request to an
existing view or a new read. K reserves grants and serials, tracks demand and
revision, charges cached changes, and orders delivery, acknowledgement,
repair and retirement. Rust lends slots for the typed demand, current
view, last acknowledged view and outstanding receipt.

The reader issues bounded coverage and data requests through scan_step.
K validates the returned keys, selects gather slots, and patches held
fields with the collection API completion routine. patch_next selects
which outstanding field to request. The run controller
uses held_size, run_reuse, run_local, run_center, run_target, run_extend,
run_counts, run_slot and trim. It selects the anchor and fetch order,
measures the wire image, and decides which contiguous rows to publish.
run_walk, run_pair and run_take drive both sides of the anchor.
The adapter projects caller values and presents the ordered slots as a
Rust iterator. Store calls and user projection callbacks run on the host.

Engine startup uses engine_schema and engine_index. The engine retains
the immutable index for grant and collection lookups. engine_gate,
engine_event, engine_stage, engine_publish and engine_work decide
authority, the token transition, publication and maintenance. The
store handle belongs to the caller, which also holds typed projections
of the publication flags. partition owns the flag word, grant binds the
source handle and engine_answer interprets the delivery completion. Failed reads can retire authority. A lost
commit reply additionally resets durability and closes the view.

The file-host probe uses probe_schema, probe_parse, probe_name,
probe_edit, probe_text, probe_bytes, probe_cuts and probe_demand. Rust
holds static projections of the two descriptors and their labels.

Probe commit recording uses probe_begin, probe_entry, probe_offer,
probe_meter, probe_serve and probe_pending. probe_resource and
probe_timed schedule host initialization and timed calls. The adapter executes the
selected commit, maintenance and close operations. Rust supplies the
Instant and FileIo samples and lends typed event storage. K folds those
samples in probe_io and selects report fields, decimal encodings,
percentile ranks and JSON layouts. probe_lines accepts acknowledgments
from the output stream. An error stops the report at the failed write.

The driver uses probe_args, probe_prepare, probe_history, probe_fill,
probe_age, probe_version, probe_wait, probe_read and probe_reopen.
probe_measure, probe_pace and probe_sync select commit, drain, reopen,
verification and output operations. The version book and phase cursors
live in caller buffers. Rust resolves
the path and opens the requested backend, supplies the clock, sleeps,
dispatches requested engine calls and projects results for comparison.
The adapter also provides the spelling of usage and error messages.

The portable build joins modules in the order in oracle/check.py. It
selects complete definitions from the vendored snapshots, normalizing
indentation for the joined unit. ColWrites and ColSpans use separate
native owner builds. Wasm runs the same span and write algorithms with
an arena local to each exported replay. Persistent sessions between
calls use the caller-backed storage in buffers.lsrk. Both paths replay
the same 128 span and 96 pending-write inputs. The wasm_arenas and
portable_buffers entries in evidence.json count the replays separately
so the backend count cannot inflate the number of Rust vectors.

Each portable span or write instance has its own byte log and u32
index. The first two zero-initialized words are used bytes and slot
count. Each span uses three words and each write uses five. Only K
updates the index. On growth preserve both live prefixes. buf_add
returns 1 for index space or 2 for log space. buf_query tests a point
or half-open range. buf_command holds eight additional u64 price and
error words and returns 3 for insufficient capacity. buf_lower and
buf_fetch expose sorted entries and byte offsets. Discard all loans
on batch cancellation. As with the other sessions, mutation by the
host invalidates the private layout.

## Reproduction and scope

Use the tools and pins from the port environment. The check needs
LASER, LASER_LEAN_CHECK, K_PIN (or LASER_PIN), EXACT3_PIN, the pinned
Rust toolchain, a populated offline Cargo registry, Python 3, Node
and the system C toolchain (cc, ar and linker). Set RUST_TREE to the pinned Exact3 checkout,
or supply EXACT3_BASE. On macOS an explicit SDKROOT takes precedence
over the compatibility SDK discovered from the package receipts.
CARGO_TARGET_DIR and LASER_CACHE_DIR are optional. Use absolute paths
for environment variables that name directories.

By default the runner creates a temporary directory and prints its
location. Set COL_SCRATCH to choose a dedicated work directory. All
results including evidence.json go there. The runner copies the pinned
store workspace twice, for the reference and for the adapter. It checks
the new Rust vectors against oracle/vectors.txt byte for byte and
compares the test file contents in both workspaces with the pin.

* `./check.sh build` needs no Rust source. It builds and verifies the
  native engine, native owners, portable buffers and Wasm modules.
* `./check.sh` runs the enabled suites, fixed and generated comparisons,
  mutation tests, Lean and Wasm. The generated release examples use the
  stock crate, original private functions and the joined K library.
  Generated cuts compare decoded floating-point bits directly, treating
  NaNs as a class and preserving signed zero. The ordered decoder accepts
  numbers the ordinary Wire writer refuses.
* The enabled gate logs calls in debug bindings. It reruns a witness
  for each entry with that binding returning an error before entering K.
  It requires both the fault marker and a failing process. The evidence
  distinguishes the original suites from the extra ABI probes and a
  stock and adapter confirmation case. These extra tests are excluded
  from the pinned totals. Entries used only by K callers can also have
  a supplemental direct ABI witness.
* A second pass records calls made inside K. It compiles a scratch copy
  of emitted C with a trap switch at each of 27 function entries. The
  pinned test selected for each entry must fail when that trap fires.
  The ordinary integration pass links the original archive. The additional
  execution of pinned tests does not increase the suite counts.
* Five paired tests run in the private Rust modules in the two scratch
  workspaces. The binding in the adapter workspace then substitutes a
  different successful value or suppresses one state change. The harness
  requires the exact predicted change in the typed result. See
  [the audit response](AUDIT-RESPONSE.md) for the separate witness groups
  and [evidence.json](evidence.json) for their names.
* `./check.sh extended` repeats the gate and then runs ignored release
  workloads, additional file-host sync and mark cases, three comparison
  backends, the stock window regressions and isolated hourly seeds.
  It writes extended.json and hourly.json under the work directory and
  returns failure on the two known anchor regressions. It omits duplicate
  imports and the unrelated ignored collection-host browser admission case.
* `./check.sh audit` writes audit/sampled.tsv for the whole automatic
  sample. The default gate has its own deterministic changes, including
  the freestanding storage faults counted under portable_buffers.

The current base files are unchanged copies of snapshot 006. The
enabled gate and isolated hourly comparison use 006. The supplemental
release evidence records all 40 ignored cases at 005, plus matching
006 reruns of acceptance, costs, reading, native marks and comparison.
The 21 ignored file-host sync cases ran on 005.

## Results

All 24 source rows (8,419 lines) are complete at native rung 3.
All 78 test and fixture rows (30,642 lines) are replayed at that rung.
The inventory counts newline bytes and totals 39,061 lines. Host
operations and typed projections are listed per file in coverage.csv.

The enabled run includes duplicate imports across Cargo binaries.
Of the 40 distinct ignored collection cases in the earlier release
run, 38 passed. Two failed in both the reference and adapter at
window_schedules.rs line 641. The individual seed comparison found
the same two failures and 190 matching successes. See the historical
[release evidence](oracle/extended.json) and [seed results](oracle/hourly.json).

The [release supplement](oracle/release-check.json) records
the repeat of all 18 ignored cases in the collection acceptance,
container_cost and reading binaries on 9d7587d8. Sixteen passed. Both
anchor schedules failed again. The reference produced the same
failures, including both locations and the step numbers. The two
schedules reproduced again on 91ed8193 in the reference and adapter. The larger
file-host release runs above are historical.
