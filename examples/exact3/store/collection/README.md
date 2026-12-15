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
| Engine, new, new_with_local_collections | engine_schema, engine_open, engine_index and engine_event | Partition owns authority, jobs, tickets, lease, maintenance debt, durable bit and store handle |
| PreparedOpen, flat, take_layout, attach | flat_begin, flat_step, layout_step and engine_open | Preparation owns unpublished layout until taken or committed |
| Engine::{store,into_store} | caller borrow and move of the opaque Store handle | Borrow or transfer host handle |
| Engine::{source_grant,source_grant_for,source_read_grant,end_grant,lose_reply} | engine_gate, engine_find, ticket_filter, lease_close and engine_event | Partition validates grant, retires tickets and fences unknown replies |
| PartitionGrant, begin_page, cancel_page, apply, repeated_head, fits_packet | engine_gate, ticket_add, ticket_filter, apply_begin, engine_repeat and engine_packet | Grant borrows engine. Only committed work publishes edits |
| SourceGrant, resume, record, records | engine_resume, record_key and record_scan | Bound source borrows partition and lends record bytes to visitor |
| SourceGrant::{begin_page,cancel_page,apply,apply_with_records,apply_with_local,fits_packet,fits_packet_with_local} | engine_gate, ticket_add, ticket_filter, apply_begin, engine_stage, engine_extra and engine_packet | Source checks precede admission. Partition charges staged edits and discards on refusal |
| Engine::{resume,lookup,coverage,apply_local,mark_hole,maintain,maintenance_owed,reclaim,page_visits} | engine_resume, engine_record, mark_request, local_point, marks_stage, engine_work, engine_event, reap_init and point_count | Partition owns marks, generation counters, reclaim cursors and debug visit counters |
| OriginLinks, ProjectedOrigin, ProjectedOrigin::LINKS | origin_select, catalog and the caller projection callback | Descriptor selects projection once |
| Engine::{new_origin,new_origin_selected,confirm_origin}, OriginPort::{open,head,edit,read} | origin_select, origin_gate, origin_confirm, recover, origin_decode, origin_edit and project_begin | Origin owns epoch and catalog authority, partition owns fence |
| Engine::{open,open_for,move_to,demand_generation,current,close,take_receipt,return_credit} | lease_open, lease_publish, lease_move, lease_live, lease_close, lease_pending and lease_credit | Window owns one lease and credit, revision, presented base, pending refresh and repair |
| View {head,anchor,low,high}, rows | lease_settle, view_index and view_slot with a borrowed typed iterator | Lease owns held run, readers borrow the visible range |
| Checkpoint {id,page,next,rows}, new, matches_rows | checkpoint_new, checkpoint_read, checkpoint_write and matches_rows | Page derives private offset, active and staging spaces, validates digest |
| PagedCollection, admit, attach, prepare_open | page_admit, page_fields, page_layout, flat_begin and flat_step | Admitted descriptor owns declaration digest |
| PreparedPages, attach | flat_step, page_resume and page_probe | Preparation transfers ownership to served store |
| ServedPages, page, read, store, into_store, maintain, reclaim | page_plan, project_begin, host Store borrow and move, engine_work and page_reclaim | Page session owns visible space and retired jobs |
| ServedPage, head, checkpoint, rank_rows, commit | paged_head, page_receipt, page_rank, page_walk, page_commit and page_publish | Attempt owns staged records until strict commit. Cancellation discards staging |
| Probe support (private to file-host) Layout, Shape, Edit, Version, key, span, demand | probe_schema, probe_size, probe_edit, probe_text, probe_bytes, probe_cuts and probe_demand | Probe schedule owns fixture and edits |
| Probe Backend, Operation, Timed, Commit, Metered, Open, native, sqlite, Given, Asked | probe_name, probe_begin, probe_offer, probe_meter, probe_serve, probe_pending, probe_given and probe_ask | Meter owns counters. Host performs clock and storage requests |
| Probe Label, Traffic, Totals, Reply, Between, ns, event, calls, pace, run | probe_format, probe_io, probe_totals, probe_times, probe_ns, probe_call, probe_rank, probe_wait, probe_prepare and probe_args | Driver owns schedule and printed fields |

## Checks

Run `./check.sh` in the lane and `./check.sh bench` for the timing experiment.
The first workload is collection prefix construction over the same sequence of
u32 IDs, using optimized builds and a checksum. Report alternating raw pairs
and peak memory, with no adoption inference. The host owns ABI transport.
An unexpected trap invalidates unpublished outputs and leaves charge unknown.

Harness 9541 lines including bench and driver. Adapter 6466 lines.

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

Origin selection uses origin_select, origin_gate and recover. K holds
the failure state and the admitted catalog across operations. The shim
performs get_many, the optional family probe, and a strict commit for
a new origin. For ordered reads K retains positions, chooses the gather,
checks completeness and supplies the output slots. Callers supply their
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
mutation sample. It runs two faults per implementation file by default.
Set COL_FAULTS for a larger sample or name specific files after audit.
Each temporary copy checks the committed vectors through laser test.

Page writes use page_walk and page_plan to issue mark, gather, point
and retirement work. Page sessions retain the checkpoint and debt flags
in K word buffers. Typed rows and product descriptors are borrowed.
page_commit selects token refusal, retry or strict submission. The
host applies the selected operations to the partition. The page set
in pages.lsrk is shared with replacement batches.

Point edits use point_position, rows_slot and the point action
sequence in point_apply.lsrk. K owns gathering, duplicate detection,
slot selection, generation checks, write ordering and final counts.
The adapter lends the key and index buffers. It also lends typed slots
for the original API values associated with the K index. These slots
and the unpublished write owner expire together.

Replacement batches use apply_begin, apply_delta and page_protect.
K binds the source, schedules ticket and coverage lookups, enforces
the offered range and journals deferred effects. The adapter projects
the selected edits into typed values and dispatches point and mark calls.

Coverage uses marks_stage to request both endpoint reads, the bounded
change scan, run updates, retirements, job creation and writeback.
The sorted point and counter buffers belong to one unpublished batch.
K owns their layout and the live, retired and durable flags. The
caller frees those buffers after publication or refusal.

Reclamation uses reap_init, reap_next, reap_visit, reap_emit and
reap_save. K owns the visit limit, bounded delete groups, progress
and the fallback cursor. Rust performs ordered Store ranges, forwards
the requests and presents the selected deletion log as a Store batch.

The view index uses view_edit, view_slot, view_range and view_index.
The adapter lends slots for typed row and point projections. K owns
the sorted index, notice selection, cache budget and field reuse.
The receipt diff uses the wire representation of each held value.

The window controller in window.lsrk uses a 15-word lease frame and
a session counter. K reserves grants and serials, tracks demand and
revision, charges cached changes, and orders delivery, acknowledgement,
repair and retirement. Rust lends slots for the typed demand, current
view, last acknowledged view and outstanding receipt.

The reader issues bounded coverage and data requests through scan_step.
K validates the returned keys, selects gather slots, and patches held
fields with the collection API completion routine. The run controller
uses held_size, run_reuse, run_local, run_center, run_target, run_extend,
run_counts, run_slot and trim. It selects the anchor and fetch order,
measures the wire image, and decides which contiguous rows to publish.
The adapter projects caller values and presents the ordered slots as a
Rust iterator. Store calls and user projection callbacks run on the host.

Engine startup uses engine_schema and engine_index. The engine retains
the immutable index for grant and collection lookups. engine_gate,
engine_event, engine_stage, engine_publish and engine_work decide
authority, the token transition, publication and maintenance. The
store handle belongs to the caller, which also holds typed projections
of the publication flags. Failed reads can retire authority. A lost
commit reply additionally resets durability and closes the view.

The file-host probe uses probe_schema, probe_parse, probe_name,
probe_edit, probe_text, probe_bytes, probe_cuts and probe_demand. Rust
holds static projections of the two descriptors and their labels.


Probe commit recording uses probe_begin, probe_entry, probe_offer,
probe_meter, probe_serve and probe_pending. The adapter executes the
selected commit, maintenance and close operations. Rust supplies the
Instant and FileIo samples and lends typed event storage. K folds those
samples in probe_io and selects report fields, decimal encodings,
percentile ranks and JSON layouts. The host writes the resulting lines.

The driver uses probe_args, probe_prepare, probe_history, probe_fill,
probe_age, probe_version, probe_wait, probe_read and probe_reopen.
The version book and phase cursors live in caller buffers. Rust resolves
the path and opens the requested backend, supplies the clock, sleeps,
dispatches requested engine calls and projects results for comparison.
The adapter also provides the spelling of usage and error messages.

The portable build joins modules in the order in oracle/check.py. It
selects complete definitions from the vendored snapshots, normalizing
indentation for the joined unit. ColWrites and ColSpans use separate
native owner builds. Wasm uses
caller-backed storage in buffers.lsrk. Native and Wasm both replay the
same 224 span and pending-write vectors against that storage. The
portable_buffers entry in evidence.json counts those tests separately
to keep the vector total independent of the number of backends.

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

Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, RUST_TREE,
CARGO_TARGET_DIR, RUSTUP_TOOLCHAIN and the two pins as in PORTING.md.
Use a dedicated scratch parent for CARGO_TARGET_DIR, or set COL_SCRATCH.
Cargo requires an offline registry with the packages in oracle/Cargo.lock.
The script copies the pinned store workspace to scratch. It builds the
Rust oracle and the adapter in separate copies. Neither requires writes
to RUST_TREE. To build without a Rust tree, use `./check.sh build`. It emits
native/libcol.a, native/libspans.a, native/libwrites.a, col.wasm and
buffers.wasm below the scratch root. It also emits the generated
native bindings. The command verifies both targets and does not
overwrite the differential evidence.

Run `./check.sh` for the enabled suites, differential vectors, seeded
faults, Lean and Wasm replay. The file-host gates include the collection
and probe binaries and the native mark module. The declared_tests map
uses Rust test names and actual libtest outcomes. The same module can
run in multiple binaries. Helper files list the suite using them.

`./check.sh extended` repeats that gate and then runs the ignored
collection workloads in release mode, the additional file-host sync
and mark cases, the harness-free comparison on three backends and the
stock window regressions. It writes oracle/extended.json and exits
nonzero on failures even when they reproduce on the Rust pin. It does
not repeat duplicate imports of acceptance.rs or build the unrelated
ignored collection-host browser admission fixture.

The full audit writes `oracle/sampled.tsv` with the exact sites checked.
The automatic sample is separate from the 588 deterministic seeded
changes in the default check. The latter count includes the 18
freestanding storage faults in `rungs.2.portable_buffers`.

The extended check also writes `oracle/hourly.json`. It isolates the
192 hourly seeds so the first assertion failure cannot hide the next
seed. The pinned stock implementation and adapter both fail the two
ignored window regressions. The command retains a failing exit status.

The current base files are unchanged copies of snapshot 006. The
enabled gate and isolated hourly comparison use 006. The supplemental
release evidence records all 40 ignored cases at 005, plus matching
006 reruns of acceptance, costs, reading, native marks and comparison.
The 21 ignored file-host sync cases ran on 005.

## Results

All 24 source rows have native rung 3 evidence. All 78 test and
fixture rows ran through the adapter. Replayed indicates execution.
The 668 enabled instances passed. Of the 40 distinct ignored
collection cases, 38 passed. Two fail on both the reference and
adapter at window_schedules.rs line 641. The individual seed audit
found the same two failures and 190 matching successes. See
[release evidence](oracle/extended.json) and [seed results](oracle/hourly.json).
The file inventory follows the supplied line counts, which include
the final empty field after a trailing newline.
