# Storage group

The lead owns mirror.rs, order.rs, poses.rs and six test files. Status
is in coverage.csv. Each group owns its implementation inside its
directory. The root schedule harness is separate.

## Mirror interface

| Rust | K | Ownership |
|---|---|---|
| Dirty::mark, merge | rc_dirty_mark, rc_dirty_merge | K owns the packed half-open intervals, count and ordering. Borrow backing words. |
| Mirror::new, of | rc_mirror_new, rc_mirror_of | K validates fill and initializes the descriptor. A zero stride is possible only for fixed geometry. |
| stride, byte_len, len | RcMirror.stride, bytes, elements | Published by K. The caller retains the immutable fill. |
| reserve, run | rc_mirror_required, rc_mirror_prepare | Grow the loan on request, retry before writing. K initializes gaps and controls the visible end. |
| set, set_slice | rc_mirror_set, rc_mirror_set_slice | Copy bytes, then publish the dirty extent. Return bytes marked. |
| write_run | rc_mirror_prepare, rc_mirror_commit | The writer receives an exact mutable range. Mark only after writer success. |
| bytes, get | rc_mirror_range, rc_mirror_get | Borrow a checked view or the fill. Never retain a pointer. |
| truncate | rc_mirror_truncate | Lower the logical end. Clip at drain. |
| drain | rc_mirror_drain, rc_mirror_uploaded | Sorted intervals stay live until successful upload. |
| replay, mark_all | rc_mirror_replay, rc_mirror_mark_all | Replace the dirty prefix with arrived runs or the whole mirror. |
| capacity | rc_mirror_capacity | Round up from 64 with checked overflow. |

The order directory owns bounded chunks and publishes changed chunk ids
and write ranges to observers. Pose storage owns packed 40-byte endpoints,
slot allocation, generation rotation and settlement. The frame borrows
immutable byte views. K state uses local row indices and never caches
a host address. Physical allocation is supplied by the enclosing owner.

Use a fresh dirty loan when rc_dirty_mark returns u32::MAX. Retry with
an additional slot. Use rc_mirror_required before reserve or a write.
A negative result refuses arithmetic overflow or a loan over u32::MAX
bytes. rc_mirror_prepare returns an inverted range on refusal. The
set and commit paths return −1 for an invalid range and −2 when the
dirty log needs space. The frame owner grows storage and K publishes
the visible prefix. Use rc_mirror_drain before upload, then either
retry the same prefix or clear the cursor with rc_mirror_uploaded.

## Draw order queries

rc_list_query starts a cursor over immutable chunks. rc_list_answer
returns a directory probe (1), a chunk header request (2), a key
request (3), a physical span (4), a prefix source request (5) or a
prefix (6). Zero marks completion and seven refuses an invalid loan
or response. The caller owns the 20-word backing and provides answers
at the selected chunk and slot. K owns both partition searches, the
endpoint shortcuts and work counts. The Rust fixture supplies actual
size and keys. The replay also checks the seed that forces a search
of every full chunk.

## Directory edits and sparse slots

rc_order_seek drives partition probes and rc_order_cmp handles the
canonical owner, part and sort tuple. rc_list_insert, rc_list_remove
and rc_list_rekey emit triples in execution order for the loan holder.
The adapter moves Rust owners, borrows adjacent entries for rekey,
notifies observers and writes one contiguous run per changed suffix.
K selects the first available chunk, split point, continuation slot,
join and reseed behavior. rc_order_walk and rc_order_sides select
the iteration loans and both neighbours across chunk boundaries.
The adapter retains vectors for the Rust fixture and observers.

rc_page_span lends a page of 64 words. rc_page_edit returns an edit
code for the directory, its new population and the changed count.
rc_page_first returns the first present slot and its run length.
The page directory uses the game-data K AVL, as do the held ranges
and owner buckets. rc_index_need requests node words and payload
space. rc_index_edit recycles payload rows. rc_index_read returns
the key and payload index in one loan. rc_owner_bucket selects a
digest. rc_owner_probe asks for exact comparisons with rc_order_cmp.
rc_owner_forget selects a swap or the final bucket deletion.

## Pose and payload slots

The free prefix packs a start and count in one u64 per hole. Single
slots stay distinct until rc_runs_activate compacts adjacent holes
in place. rc_runs_give uses one predecessor search and checks both
neighbors before inserting, joining or lowering high water. Supply
one spare word on give. rc_runs_take returns the lowest fitting run,
then splits or erases that hole. Outputs include actual search counts.
The adapter keeps debug fault switches, the one-time activation flag,
the free buffer and the last high water published by K.

A predecessor lookup takes logarithmic comparisons. A packed array
can move a linear suffix when editing interior holes. The work counter
measures searches and excludes such moves, just as the tested Rust
contract measures comparisons. Measure fragmented workloads separately.

## Pose endpoints

rc_pose_encode and rc_pose_decode move ten raw binary32 words per pose.
Decode zero-fills missing whole words. rc_pose_admit and rc_pose_mix call
the math provider with a nested GMPose value inside the join. Only raw
integer words cross the boundary. oracle/providers.py in the crate root
imports the provider's unchanged type declarations, constants and the
27 functions reachable from gm_admitted and gm_pose_lerp. This includes
the exact generated lerp definition and its shader select helper.

## Generations

rc_poses_set chooses the two addressed mirrors, encodes the first-write
break, and determines unsettled membership and work. rc_poses_turn and
rc_poses_finish control rotation, pending copies and identity writes.
rc_pose_read resolves the visible endpoint before settlement. The
adapter transports the writer callback and directory loans. rc_pose_use,
rc_pose_next and rc_pose_named validate reference and generation tokens.
The adapter retains physical owner payloads and forwards callback
loans. rc_pose_route selects entities, instance endpoints and the
freshness check. rc_pose_extent and rc_pose_copy resolve the longer
mirror and the opposite endpoint. rc_scope_pack and rc_scope_unpack
use game-data for the view and world key representations. The native differential harness also hashes
512 frames of churn and checks stale range tokens and reference release.

## Sparse ownership

rc_sparse_need publishes the two backing lengths. rc_sparse_apply
checks those lengths before editing. Code 12 asks for a larger loan
and code 7 rejects invalid state. The update crosses page boundaries
inside K and returns live, changed, read and write counts. A reset
calls rc_sparse_forget to drop only the entity prefix. A reused page
is cleared before use. Each page uses six directory words and 65
payload words, including its population. rc_sparse_first lends the
next run without consuming it. The host transports the reservation
and issues the deletion through the same K update.

Run `./check.sh profile` here for calls and process peak RSS for
each of the five workload families in separate instrumented builds.
Use `./check.sh bench` for uninstrumented paired times.

## Scaffolding counts

| Source | Lines |
|---|---:|
| Rust adapter | 1254 |
| Rust oracle and benchmark sources | 1100 |
| K replay | 1065 |
| Driver and scripts | 507 |
