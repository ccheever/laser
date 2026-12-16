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
