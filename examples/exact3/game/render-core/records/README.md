# Retained records and cuts

rc_record_encode borrows 20 bytes in shader order. Counts never enter
the GPU bytes. rc_seam_member changes a counted list with a caller
supplied logical length and preserves order when it removes a row.
rc_count_index builds the vendored game-data AVL on a six-word loan
per input position. rc_count_next reports the candidate below the
exclusive end and returns the updated comparison counter. The sync
helper rc_break_search is included here for the counted membership
fixture. The renderer/sync.rs coverage claim belongs only to sync.

The first free clip slot is allocated from a 385-word table. Slot
zero reports invalid input, 65 reports exhaustion. An update checks
both owners and the generation. Neither a referenced clip nor one
at the last generation can be freed. Scissors are computed in
binary32 with ties away from zero, clamped to the pass viewport.

Run ./check.sh for integration or RC_JOIN_CHECK=1 ./check.sh for
isolated replay. ./check.sh bench compares counted batch indexing.
The Rust oracle takes 162 lines and the bench takes 63. There are
182 K replay lines, 184 Rust adapter lines and 112 Python lines for
oracle and overlay preparation, excluding the shared drivers.

## Interface and owners

The table covers the four assigned Rust modules. It includes crate-private
entry points used by other groups. Names marked planned describe the next
slice. The ledger counts the terminal empty row as required by PLAN.md
(3,537 rows for 3,527 physical lines). The storage, spatial, producer and
device groups own their own implementations.

| Rust item | K boundary | State owner and host loans |
|---|---|---|
| MAX_CLIPS, ClipId, ClipId::slot | RC_MAX_CLIPS (planned), RcClipId.slot | Producer table issues a 1-based slot and generation bound to owner and renderer. |
| Records::alloc_clip, update_clip, free_clip | rc_clip_alloc, rc_clip_change, rc_clip_valid | ClipTable owns live slots, rectangle words and generations. Renderer receives wake requests. |
| ClipTable::alloc, validate, update, free, has_active_refs | Above plus rc_clip_refs and rc_scissor | Table owns the active count. Scope map migration planned. |
| SpanList, SplitClips, DrawClipped, ClipHooks, HOOKS | rc_clip_split (planned), rc_scissor, device rc_emit_clip | Pass lends order positions, device owns draw and scissor commands. |
| counted::draw, Counts::new, next | rc_count_index, rc_count_next, rc_count_vertices, rc_count_layout, rc_count_step (planned) | Batch owns the AVL and comparison count. Pass lends admitted pipelines, ordinary batches and a command sink. |
| Record and pose, payload, words, poses, sort, clip, count | RcRecord, rc_record_encode, RECORD_BYTES = 20 | Store owns CPU rows. Only the five shader words go to the mirror. |
| Users, Payloads::new, named, high, allocate, take, give | RcPayloadLease, rc_payload_vacant, rc_payload_named, rc_payload_extent, rc_payload_issue, rc_next_generation, rc_payload_retire, storage runs and mirror | Producer holds leases past truncation. Pose and payload owners lend their scope maps. |
| Key, Row, PoseUse, Store::new, find, get, keys, view_keys, key_comparisons, seeded | RcRecords, RcOwnerChange, rc_store_find (planned) | Store owns entity chains. Host retains typed Owner keys, debug counters and faults. |
| Store::set, remove, entities, high, ordered | rc_record_set, rc_record_order, rc_store_set, rc_store_remove (planned), storage runs | Store publishes row, name and subscription edits. Storage owns mirror, poses, chunks and free runs. |
| Store::len, drawn, order_clip, spans, Pass::sort_key_prefixes | storage list queries, rc_record_in_scope | Host lends live lists, typed iterators and keys. |
| Store::watch, moved, clear_pending, reorder_with | rc_store_queue, rc_store_reorder (planned) | Store owns pending flags and revision. Renderer supplies poses and the producer's rule. |
| Store::planning_step, planning_work, counts | rc_record_in_scope, rc_count_next | Store charges visits, order list supplies position comparisons. |
| OwnerChange, OrderHooks::set, remove, reorder, PoseOrder, PLAIN_ORDER, SPATIAL_ORDER, Edits::new, touch | RcOwnerChange, rc_record_order, rc_seam_edges | Renderer receives subscriptions. Storage and spatial borrow the changed chunk. |
| SeamRecords::install, spatial, spatial_mut, moved_bound, OptionalRecords::observer, install_seams | rc_seam_dispatch (planned) | Host lends optional spatial observer and renderer. |
| SeamRecords::set, remove, counts, check, OptionalRecords::counted | rc_seam_edges, rc_seam_member, rc_record_in_scope | Store owns the membership prefix. Sync consumes pose-use changes. |

The local branch starts from the lead's partial rung 3 adapter. The
existing Rust files in oracle/ are scaffolding. The lead's tree also
provides the combined join, schema and generated binding harness.
