# Storage group

The storage group owns mirror.rs, order.rs, poses.rs and six test files. Status
is in coverage.csv. Each group owns its implementation inside its
directory. The root schedule harness is separate.

## Mirror interface

| Rust | K | Ownership |
|---|---|---|
| Dirty::mark, merge | rc_dirty_mark, rc_dirty_merge | K owns the packed half-open intervals, count and ordering. Borrow backing words. |
| Mirror::new, of | rc_storage_mirror, rc_storage_transfer | K validates fill and initializes the descriptor. A zero stride is possible only for fixed geometry. |
| stride, byte_len, len | RcMirror.stride, bytes, elements | Published by K. The caller retains the immutable fill. |
| reserve, run | rc_storage_window, rc_storage_piece | Grow to the requested byte length. K initializes gaps and controls the visible end. |
| set, set_slice | rc_storage_count, rc_storage_transfer, rc_storage_mark | Copy bytes, then publish the dirty extent. Return bytes marked. |
| write_run | rc_storage_window, rc_storage_mark | The writer receives an exact mutable range. Mark only after writer success. |
| bytes, get | rc_storage_bytes | Borrow a checked view or the fill. Never retain a pointer. |
| truncate | rc_storage_shrink | Lower the logical end. Clip at drain. |
| drain | rc_mirror_drain, rc_mirror_uploaded | Sorted intervals stay live until successful upload. |
| replay, mark_all | rc_mirror_replay, rc_mirror_mark_all | Replace the dirty prefix with arrived runs or the whole mirror. |
| capacity | rc_mirror_capacity | Round up from 64 with checked overflow. |

The order directory owns bounded chunks and publishes changed chunk ids
and write ranges to observers. Pose storage owns packed 40-byte endpoints,
slot allocation, generation rotation and settlement. The frame borrows
immutable byte views. K state uses local row indices and never caches
a host address. Physical allocation is supplied by the enclosing owner.

The native mirror uses the byte intervals in window.lsrk. K computes
64-bit endpoints and the fill frontier on an unpublished descriptor.
The host grows the Vec before publishing the descriptor. Each K transfer
uses at most u32::MAX bytes per slice. The next frontier and phase of a
repeated fill come from rc_storage_piece. The original callback still
receives a single contiguous borrow. An unwind preserves growth and
written bytes and skips the dirty commit. A malformed single element
fails before growth. A malformed slice fails at the copy after growth.

The older compact rc_mirror_prepare, set, commit and range interfaces
in mirror.lsrk are retained for single-loan K callers and their direct
replays. rc_mirror_required refuses a byte interval outside that ABI.
The wide path shares its K dirty log, drain, replay, upload and capacity
operations. Use rc_mirror_drain before upload, then retry the same prefix
or acknowledge the entire upload with rc_mirror_uploaded.

## Order and pose interface

K owns the edits and retained claims below. The ledger separates
that work from the remaining Rust projections, callback invocations
and external objects. See [the boundary probes](BLOCKERS.md).

| Rust | K counterpart | State and publication |
|---|---|---|
| CHUNK, Chunk, Entry, Ord, PartialOrd, Eq, PartialEq | RcOrderEntry, rc_order_cmp, rc_order_rows | K owns the 512-row cut and tuple order. Owner ids name live canonical values on the loan. |
| Chunks::take, give, high | rc_chunks_take, rc_chunks_give | K owns the live map and high water. |
| Observer::install, touch, changed, moved, spatial, spatial_mut | rc_list_insert, rc_list_remove, rc_list_rekey events | K issues the touch requests. The consumer supplies the observer and optional spatial loans. Other trait defaults are inert. |
| List::len, planning_work, bucket, position | rc_order_seek, rc_order_probe, rc_order_position, edit header | K selects the bucket and slot, publishes length and probe charges. |
| List::insert, remove, rekey | rc_list_insert, rc_list_remove, rc_list_rekey, rc_order_sides, rc_storage_edit, rc_order_directory, rc_order_payload, rc_storage_publish | K edits directory and row loans before observer delivery. |
| List::iter, prefixes, spans | rc_order_walk, rc_list_query, rc_list_answer | K owns the cursor. The caller collects borrowed results. |
| Scope, ScopeKey, ViewKey, PackKey | rc_scope_pack, rc_scope_unpack | K encodes optional and plain view ids. |
| INSTANCE, POSE_BYTES, encode, encode_run, decode, mix | rc_instance_slot, rc_pose_encode, rc_pose_decode, rc_pose_mix | K owns the high bit and 40-byte little-endian layout. |
| Slots::high, single, run, give, Many, Runs::above, take, give | rc_slots_route, rc_slots_release, rc_runs_activate, rc_runs_take, rc_runs_give | K owns the free prefix and high water. |
| Generations::now, moving, turn, cover, holds | rc_poses_turn, rc_pose_extent, rc_pose_cover, rc_pose_holds | K selects active mirror, rotation, coverage and presence. |
| Generations::write_entity_run, write, finish | rc_poses_set, rc_poses_finish, rc_pose_copy, rc_sparse_apply, rc_sparse_first | K issues write and settlement loans. Host invokes the encoder. |
| Generations::latest, pair | rc_pose_read | K resolves physical endpoints. |
| Instances::acquire, release, slot, taken | rc_owner_bucket, rc_storage_find, rc_storage_candidate, rc_storage_compare, rc_storage_bind, rc_storage_use, rc_owner_drain | K retains an independent claim for each pending notification. |
| Instances::take_run, named, give_run, write | rc_pose_next, rc_pose_issue, rc_storage_range, rc_storage_named, rc_poses_set | K issues and matches the complete range. The records consumer lends Users. |
| Poses::now, moving, turn, write_entity_run, write, finish, holds, cover, lens | generation operations above, rc_pose_route | One entity and one instance set, each with its own directories. |
| Poses::forget_entities, slot, taken, mirrors | rc_sparse_forget, instance operations above, rc_pose_read | K drops entity membership. Caller hands out the selected mirror loans. |
| Poses::latest, pair, drawn_pair, admit | rc_pose_route, rc_pose_read, rc_pose_admit | K checks fresh slots and calls the math provider. |
| Poses::seed_reads, set_faults, seed_sets, counters, admissions | debug adapter switches and K work outputs | Only the development harness selects injected faults and aggregates work. |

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
rc_order_directory edits the live directory and recycles physical ids.
rc_order_payload selects an owner id from the inactive suffix.
rc_order_rows performs the move, split, join or in-place key change
on two disjoint editable RcOrderEntry loans and returns prefix lengths.
rc_storage_edit publishes the new sizes in a K table by backing id.
rc_storage_keep writes the owner tag, namespace and canonical bytes.
rc_storage_publish emits the mirror bytes from those K rows.
The adapter projects the changed suffix into Rust Entry values for
bucket and Observer::touch, lends neighbours for rekey and transports
one contiguous mirror write per changed suffix.
K selects the first available chunk, split point, continuation slot,
join and reseed behavior. rc_order_walk and rc_order_sides select
the iteration loans and both neighbours across chunk boundaries.
The adapter retains vectors for the Rust fixture and observers.

rc_page_span lends a page of 64 words. rc_page_edit returns an edit
code for the directory, its new population and the changed count.
rc_page_first returns the first present slot and its run length.
The page and held-range directories use the game-data K AVL. rc_index_need requests node words and payload
space. rc_index_edit recycles payload rows. rc_index_read returns
the key and payload index in one loan. rc_owner_bucket selects a
digest. rc_storage_find selects the first matching digest in the sorted
directory. rc_storage_candidate returns the next stable claim id and
rc_storage_compare checks scope and the first loan. Further loans use
rc_order_cmp until the complete key is checked. A collision cannot
substitute another owner's slot.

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
The adapter lends the key backing and forwards callback loans. rc_pose_route selects entities, instance endpoints and the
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
| Rust adapter | 1592 |
| Rust oracle and benchmark sources | 1456 |
| K replay | 1609 |
| Driver and scripts | 1286 |

## Pending instance owners

RcStorageBook owns a FIFO and a free list. The one-based links stay
inside this owner. An active pose binding and an outstanding notification
share a row. rc_owner_retire and rc_owner_drain return its id in the
low word and a final release bit in the high word. K retains the canonical
scope, tag, entity or instance fields and size in RcStorageKey. Each
key has independent backing. The digest covers the first ABI loan.
rc_storage_keep fills that loan and rc_storage_transfer writes each
remaining part. The K comparators check every part and compare part
numbers at the end. The first unequal result determines order.
rc_storage_drop invalidates the row on final release. rc_storage_use
updates the count and removes the last live directory entry before
returning the slot. The adapter converts delivered keys to Owner
values. It no longer stores a map of Rust Owner objects for poses. A zero result from bind or
drain refuses the operation. rc_pose_issue receives the generation
successor and returns a zero length on an unrepresentable grant.

## Reproduction

Run `./check.sh` from storage with the lane environment sourced. The
script also accepts an explicit RUST_TREE, LASER, LASER_LEAN_CHECK,
CARGO_TARGET_DIR and LASER_CACHE_DIR, with EXACT3_PIN and K_PIN for the
two revisions. The unmodified game workspace needs its pinned rustc,
Bun 1.4.5, cached Cargo dependencies and a working graphics adapter.
On headless Linux the script looks for an existing Chromium SwiftShader
ICD when there is no configured system ICD. An explicit VK_DRIVER_FILES
takes precedence. Builds, generated bindings and logs stay in the
temporary directory printed at startup.

The default check recompiles the join, compares freshly harvested
vectors and native traces, runs the three native arms and Wasm,
checks the recorded mutation inputs and tests the sibling retained
instance contract. It then rebuilds the two Rust packages in a scratch
overlay. The script compares a failing suite to stock on the same host
by counts, exact test names and pixel diagnostics. Both exit codes
remain in evidence.json. It requires all 33 assigned cases and two
readbacks to pass, then checks both a pre-call bypass and a changed successful result for
every K binding referenced from oracle/adapter. The checked-in
oracle/binding-sites.tsv tracks the multiplicity per adapter source.
Removing the only call to a binding cannot shrink the required set. The parent RC_JOIN_CHECK
mode omits Cargo integration and the final ledger check.

| Command | Scope |
|---|---|
| `./check.sh build` | Native and Wasm libraries without Rust sources |
| `./check.sh smoke` | Storage vectors, native differential, three native test arms and Wasm |
| `./check.sh seeds` | Regenerate changed seeded fault witnesses |
| `./check.sh sweep` | Rerun kmutate on changed inputs and check the equivalence ledger |
| `./check.sh bench` | Five release workloads with paired elapsed samples |
| `./check.sh profile` | Separate per-arm peak memory and K call counts |
| `python3 oracle/summary.py` | Summarize the committed windows samples |

The sibling replay imports the lead's shared/contracts/instance_rows.lsrk
and game-core payload provider unchanged. It compares retained keys with
the production slice comparator. The production library has no arena
bridge to those modules yet. The pose path retains its own K rows on typed
loans. The Rust host supplies records::Users and invokes the encoder
that captures mutable renderer state. rc_storage_range installs and
clears the RcPoseRange table. rc_storage_named checks the full token
before disclosing a Users index.

The default check also compares one million seeded cases per entry
for encode, decode, admission, interpolation, ordering, key retention
and comparison, and mirror reserve, set, slice, write, shrink and drain.
The key loan probe uses seven-byte chunks. The mirror also tries caps
from one to twelve bytes and compares state after caught panics.
Set `STORAGE_LARGE_PROBE=1` on a 64-bit host with lazy zero allocation
for the additional real vector crossing 4 GiB. This option was enabled
for the recorded run. An isolated
float probe varies each component and the phase across signed zeros,
both infinities, subnormals and several NaN payloads. The target flag
for invalid arithmetic selects the NaN sign. The ABI uses raw u32 bits.
Only the x86-64 native Rust oracle was available on this host.
Use `STORAGE_FOCUS="catalog.lsrk held.lsrk" ./check.sh focus` for the
affected replays and a reduced 4096-case native oracle comparison.
