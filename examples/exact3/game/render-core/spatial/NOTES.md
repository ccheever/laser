## For the lead

The ten physical line counts in BRIEF.md sum to 2,087. The root
inventory and validator count a final empty line on each path, giving
2,097. Keep the existing ledger convention for the combined check.
This lane consumes the existing schema and order and pose adapters.

The root manifest currently fails with `AssertionError: game/render-core/src/faults.rs`
(238 inventory, 237 values). Please reconcile physical counts across
groups. The spatial driver checks all ten of its own assignments and
uses GROUPS.tsv with the unmodified lead join and overlay.

Spatial adds observer.lsrk, queues.lsrk, sync.lsrk and bounds.lsrk. All are
ordinary exports with borrowed buffers. No new shared records. Existing
tests still need writable Boxes.chunks, Spatial.ids and Grid.radii.
The current records seam reads ids directly during removal.

To retire the remaining host-backed state, expose a shared store loan
for the live row at (scope, owner, part), including the canonical owner
and its lifetime, plus subscription append and bucket reacquisition
after a rekey. The current RcOrderEntry only carries an owner index.
The spatial adapter resolves it against the live row on every request.
Use the existing RcBoundId, RcPlacement and RcBox3 fields. The observer
needs a single retained directory accessible to records/seams, order
and the frame. The native --owner binding cannot be passed as a value
to the ordinary joined archive. See the lane BLOCKERS.md reproducer.
No edits to types.lsrk requested.

The join uses RcBoundId in declaration order (index, owner, renderer),
RcOrderEntry and RcPlacement. No extra vendor imports. When refreshing
the aggregate mutation list use the SURVIVED rows from the new
spatial/oracle/kmutate.tsv, including both parity sites on line 88.
The local list records one proof per distinct replacement. The raw
sweep, including cases caught by the additional tests, is in
spatial/oracle/sweeps/. Record the public retirement probe separately
from the unchanged suite count. One of the 31 negative controls,
rc_arrived, uses a direct ABI probe because K calls it internally.

### Update 7 spatial integration

The typed observer consumes RcBox3 and exposes RcSpatialHead and
RcSpatialBand in bands.lsrk. The slice ABI succeeded on both targets.
The group now calls rc_spatial_filter once per span. Update the
aggregate required.tsv witness for rc_span_step to rc_spatial_filter
when integrating this branch. rc_span_step, rc_spatial_plan,
rc_spatial_touch and rc_spatial_refit now execute within K. Direct
controls for those ABI exports stay in the spatial probe. The lead
owns required.tsv and the aggregate survivor ledger.

### Spatial at integration 2eb275736a

* Registered and Registrar. routes.lsrk imports RcRegistrationState
  from shared/registered.lsrk. Registrar::bound passes the actual
  Registered.header to rc_spatial_registered. This consumes renderer
  and owner directly, regardless of flags. Records::bound uses the two
  words granted by its own loan. rc_registration_find expects a
  registration arena, while a registrar already has the selected row.
  RcRegistrar in types.lsrk holds producer and epoch. Its declaration
  operations validate pipelines. Please expose the Initial.spatial
  construction loan and publication of OptionalRecords, including
  duplicate installation and its disposal. No epoch is supplied by
  the host Registrar for that operation.
* Plan. routes.lsrk imports RcPlan from types.lsrk, the target of
  shared/contracts/types.lsrk. rc_spatial_batches selects the batch
  range to filter. rc_plan_draws would skip batches of fewer than
  three elements, which Rust filters too. rc_plan_push publishes
  batches before this pass. Please expose a mutable span prefix per
  CheckedBatch, including replacement of its length, plus a pass
  operation that can replay Pass::count_batches and its filters.
  The current RcPlan only locates a range in the frame owner's table.
* Store in spatial.rs. rc_spatial_reassign writes the id under an
  exclusive loan and issues the edge. Store::find still needs
  (Scope, Owner, part) lookup including the entity chain. Neither
  RcPayloadLease nor rc_index_read (one u32 key) grants this access.
  RcInstanceLook describes (instance, look) claims. It cannot resolve
  entities or retained part owners. No payload run is allocated by
  spatial code.
* The standalone group recipe omits registered.lsrk for spatial.
  oracle/linked.py supplies the lead's linked_source for it in memory.
  The normal production join already includes it. When updating
  required.tsv, replace the rc_rebind entry by rc_spatial_reassign
  in addition to the rc_span_step change above. Both helpers are
  still covered by the direct probe. Avoid the parameter name
  mode in exported functions until the witness selector has a
  distinct name.

### Store in spatial/store.rs

The spatial store lends 64 presence bytes and the corresponding id
prefix to rc_spatial_subscribers. K emits the live offsets in ascending
row order. The adapter resolves only those callbacks. It passes each
fresh RcOrderEntry from rc_spatial_entry to the existing live list
lookup after rekey. An owner index is local to that lookup.

The published records::Store change supplies RcPayloadLease for
allocation and generation only. This file never issues or retires
a payload lease. RcRecords has producer, scope and epoch. It does not
supply rows or a list. RcOwnerChange lacks the retained Owner, pose
and PoseUse::Bound subscription. Please supply the following together.

* A live borrow of the row by slot, including scoped canonical Owner
  retention, pose, full part, sort and the retire bit.
* Access to the order list by ScopeKey, including rekey and lookup
  of the new chunk id and entry prefix after a move.
* A store operation that appends (Scope, Owner, pose, Bound(index),
  added) and retains the owner until the pose map consumes it.

SEAMS.tsv still lists game_core::Owner, records::Row, records::Key,
records::OrderHooks and order::List as open. A generation lease alone
cannot discharge the callback. Leave both rows partial.
