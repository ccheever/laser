# Collection engine

Experimental port of exact-collection. The table specifies the target interface.
Names without evidence in coverage.csv are planned. Rust still owns those paths.
All K names below have the prefix `col_` for functions and `Col` for types.
Method groups map in order. Reexports resolve to the defining row.

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| layout, storage | layout.lsrk, storage.lsrk | Key and record codecs own byte order, length checks and output publication |
| layout::MAX_APART, storage::{field_key, Summary} | collection-api apart bound, field key and summary handles | collection-api owns the field layout |
| layout::layout_key | layout_key | Layout writer |
| storage::{collection_prefix,head_key,state_key,primary_key,marker,order_key} | collection_prefix, head_key, state_key, primary_begin and primary_push, marker, database_key | Storage writer borrows descriptor and values |
| storage::PrimaryRecord {body,identity,position,generation,stamp,apart}, encode, decode | PrimaryRecord with matching fields, primary_encode, primary_decode | Record arena owns rows and summaries |
| Engine, new, new_with_local_collections | Engine, new, new_with_local_collections | Partition owns authority, jobs, tickets, lease, maintenance debt, durable bit and store handle |
| PreparedOpen, flat, take_layout, attach | PreparedOpen, flat, take_layout, attach | Preparation owns unpublished layout until taken or committed |
| Engine::{store,into_store} | store, into_store | Borrow or transfer host handle |
| Engine::{source_grant,source_grant_for,source_read_grant,end_grant,lose_reply} | source_grant, source_grant_for, source_read_grant, end_grant, lose_reply | Partition validates grant, retires tickets and fences unknown replies |
| PartitionGrant, begin_page, cancel_page, apply, repeated_head, fits_packet | PartitionGrant, begin_page, cancel_page, apply, repeated_head, fits_packet | Grant borrows engine. Only committed work publishes edits |
| SourceGrant, resume, record, records | SourceGrant, source_resume, record, records | Bound source borrows partition and lends record bytes to visitor |
| SourceGrant::{begin_page,cancel_page,apply,apply_with_records,apply_with_local,fits_packet,fits_packet_with_local} | source_begin_page, source_cancel_page, source_apply, apply_with_records, apply_with_local, source_fits_packet, fits_packet_with_local | Source checks precede admission. Partition charges staged edits and discards on refusal |
| Engine::{resume,lookup,coverage,apply_local,mark_hole,maintain,maintenance_owed,reclaim,page_visits} | resume, lookup, coverage, apply_local, mark_hole, maintain, maintenance_owed, reclaim, page_visits | Partition owns marks, generation counters, reclaim cursors and debug visit counters |
| OriginLinks, ProjectedOrigin, ProjectedOrigin::LINKS | OriginLinks, ProjectedOrigin, COL_LINKS | Descriptor selects projection once |
| Engine::{new_origin,new_origin_selected,confirm_origin}, OriginPort::{open,head,edit,read} | new_origin, new_origin_selected, confirm_origin, origin_open, origin_head, origin_edit, origin_read | Origin owns epoch and catalog authority, partition owns fence |
| Engine::{open,open_for,move_to,demand_generation,current,close,take_receipt,return_credit} | open, open_for, move_to, demand_generation, current, close, take_receipt, return_credit | Window owns one lease and credit, revision, presented base, pending refresh and repair |
| View {head,anchor,low,high}, rows | View with matching fields, rows | Lease owns held run, readers borrow the visible range |
| Checkpoint {id,page,next,rows}, new, matches_rows | Checkpoint with matching fields, checkpoint_new, matches_rows | Page derives private offset, active and staging spaces, validates digest |
| PagedCollection, admit, attach, prepare_open | PagedCollection, admit, paged_attach, prepare_open | Admitted descriptor owns declaration digest |
| PreparedPages, attach | PreparedPages, pages_attach | Preparation transfers ownership to served store |
| ServedPages, page, read, store, into_store, maintain, reclaim | ServedPages, page, read, pages_store, pages_into_store, pages_maintain, pages_reclaim | Page session owns visible space and retired jobs |
| ServedPage, head, checkpoint, rank_rows, commit | ServedPage, page_head, checkpoint, rank_rows, page_commit | Attempt owns staged records until strict commit. Cancellation discards staging |
| Probe support (private to file-host) Layout, Shape, Edit, Version, key, span, demand | ProbeLayout, ProbeShape, ProbeEdit, ProbeVersion, probe_key, probe_span, probe_demand | Probe schedule owns fixture and edits |
| Probe Backend, Operation, Timed, Commit, Metered, Open, native, sqlite, Given, Asked | ProbeBackend, ProbeOperation, ProbeTimed, ProbeCommit, Metered, Open, native, sqlite, Given, Asked | Meter owns counters. Host performs clock and storage requests |
| Probe Label, Traffic, Totals, Reply, Between, ns, event, calls, pace, run | Label, Traffic, Totals, Reply, Between, ns, event, calls, pace, run | Driver owns schedule and printed fields |

## Checks

Run `./check.sh` in the lane and `./check.sh bench` for the timing experiment.
The first workload is collection prefix construction over the same sequence of
u32 IDs, using optimized builds and a checksum. Report alternating raw pairs
and peak memory, with no adoption inference. The host owns ABI transport.
An unexpected trap invalidates unpublished outputs and leaves charge unknown.

Harness 9114 lines including bench and driver. Adapter 6455 lines.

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
