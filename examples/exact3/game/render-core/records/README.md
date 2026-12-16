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

## Reproduce

Use the sourced lane environment or set LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR, K_PIN, EXACT3_PIN, RUST_TREE and CARGO_TARGET_DIR.
Run `./check.sh` for the group differential and the combined production
join. It stages the original crate and dependent in scratch and writes
only records/evidence.json. The driver compares test totals, failure
names and expected missing-tool diagnostics against stock Rust. An
`integration_attempt` section records failures separately from rungs.
New failures fail the check. Baseline failures remain in evidence and
prevent rung 3. All debug cases must match. The two release tests run
on both builds even if only the adapter passes one of them.

* `RC_JOIN_CHECK=1 ./check.sh` runs just the group differential.
* `./check.sh smoke` runs the vector comparison and both targets.
* `./check.sh sweep directory` refreshes just the named module using
  kmutate --fast, at most 40 edits and two workers. The default check
  validates the recorded fingerprints and [equivalence notes](mutation-survivors.tsv).
  The original six unedited modules keep their original joined receipt.
* With RUST_TREE set, `python3 oracle/trial.py indices` runs 4,096
  generated operations. Full checks always restore the million-case
  comparison. The driver also checks arithmetic with overflow checks
  disabled and debug assertions enabled.
* `./check.sh bench` prints raw rotating samples for the counted index.

The helper shared with sync predates the group split. The scratch
renderer/sync.rs overlay connects break_search and supplies the
committed slot table, registration and slot index for order routing.
The group's production sources are listed in sources.order. The lead
stages types and the vendored game-data AVL and game-math functions.

## Test scaffolding

These physical line counts exclude generated files, fixtures, shared
lead tools and production K. None counts toward coverage.

| Group-local files | Lines |
|---|---:|
| Rust oracle and Python extraction | 929 + 176 |
| Rust adapter fragments including clip and counts | 761 |
| Python adapter, staging and integration check | 469 |
| Rust benchmark | 63 |
| K replay and unit tests | 836 |
| Python sweeps, trials, linking and evidence | 289 |

## Interface and owners

The table covers the four assigned Rust modules. It includes crate-private
entry points used by other groups. The ledger follows physical wc -l counts
(3,527 lines, 3,537 with terminal rows). The assets group owns the geometry reexports bytes_of, wake_world,
Geometry and GeometryViews. The storage, spatial, producer and device
groups own their implementations.

| Rust item | K boundary | State owner and host loans |
|---|---|---|
| MAX_CLIPS, ClipId, ClipId::slot | RC_MAX_CLIPS, RcClipId, rc_clip_id_slot | Producer table issues a 1-based slot and generation bound to owner and renderer. |
| Records::alloc_clip, update_clip, free_clip | RcRecords, rc_clip_issue, rc_clip_edit, rc_clip_valid | ClipTable owns live slots, rectangle words and generations. Renderer receives wake requests. |
| ClipTable::alloc, validate, update, free, has_active_refs | rc_clip_alloc, rc_clip_valid, rc_clip_change, rc_clip_active, rc_clip_refs, rc_clip_arithmetic and rc_scissor | Table owns the active count. Each clip owns a scope AVL. |
| SpanList, SplitClips, DrawClipped, ClipHooks, HOOKS | rc_clip_plan, rc_clip_split, rc_scissor, device rc_emit_clip | Pass lends order positions, device owns draw and scissor commands. |
| counted::draw, Counts::new, next | RcRegistrationState, RcPipeline, RcCheckedBatch, rc_count_choose, rc_count_admit, rc_count_range, rc_count_index, rc_count_page | Batch owns the AVL and comparison count. Pass lends admitted pipelines, ordinary batches and a command sink. |
| Record and pose, payload, words, poses, sort, clip, count | RcRecord, rc_record_encode, RECORD_BYTES = 20 | Store owns CPU rows. Only the five shader words go to the mirror. |
| Users, Payloads::new, named, high, allocate, take, give | rc_user_get, rc_user_change, rc_user_step, RcRecords, RcPayloadLease, RcPayloadId, rc_lease_issue, rc_lease_named, rc_lease_give, rc_payload_extent, storage runs and mirror | Producer holds leases past truncation. Pose and payload owners lend their scope maps. |
| Key, Row, PoseUse, Store::new, find, get, keys, view_keys, key_comparisons, seeded | RcEntityLink, RcRowState, RcRecordKey, rc_store_find, rc_store_link, rc_store_unlink, rc_key_search, rc_key_splice, rc_key_span | Store owns entity chains. Host retains typed Owner keys, debug counters and faults. |
| Store::set, remove, entities, high, ordered | rc_record_set, rc_record_order, rc_store_set, rc_store_remove, storage runs | Store publishes row, name and subscription edits. Storage owns mirror, poses, chunks and free runs. |
| Store::len, drawn, order_clip, spans, Pass::sort_key_prefixes | storage rc_list_query and rc_list_answer, rc_record_in_scope, rc_clip_split | Host lends live lists, typed iterators and keys. |
| Store::watch, moved, clear_pending, reorder_with | rc_store_watch, rc_store_queue, rc_store_reorder, rc_store_sort, rc_store_revision | Store owns pending flags and revision. Renderer supplies poses and the producer's rule. |
| Store::planning_step, planning_work, counts | rc_record_in_scope, rc_count_next | Store charges visits, order list supplies position comparisons. |
| OwnerChange, OrderHooks::set, remove, reorder, PoseOrder, PLAIN_ORDER, SPATIAL_ORDER, Edits::new, touch | RcSlotTable, RcOrderMode, rc_order_route, RcOwnerChange, RcPoseNotice, rc_notice_append, rc_notice_drain | Renderer receives subscriptions. Storage and spatial borrow the changed chunk. |
| SeamRecords::install, spatial, spatial_mut, moved_bound, OptionalRecords::observer, install_seams | rc_seam_dispatch selects set and removal requests. Installation and moved_bound remain host calls | Host lends optional spatial observer and renderer. |
| SeamRecords::set, remove, counts, check, OptionalRecords::counted | rc_seam_edges, rc_seam_member, rc_record_in_scope | Store owns the membership prefix. Sync consumes pose-use changes. |

## Remaining ownership

The host retains canonical owner byte loans, scope-to-list and
pending queue maps, typed rows and producer loans between calls. K owns
the entity chains, sorted instance and overlay keys and live indexed scope uses. The adapter executes
observer, pose, target filter, ordinary pass and device callbacks and
translates K batches and typed change rows. See [NOTES.md](NOTES.md)
for the missing provider interfaces. None of the four source rows
claims completion.
