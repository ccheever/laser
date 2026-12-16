## For the lead

The ten physical line counts in BRIEF.md sum to 2,087. The root
inventory and validator count a final empty line on each path, giving
2,097. Keep the existing ledger convention for the combined check.
This lane consumes the existing schema and order and pose adapters.

The root manifest currently fails with `AssertionError: game/render-core/src/faults.rs`
(238 inventory, 237 values). Please reconcile physical counts across
groups. The spatial driver checks all ten of its own assignments and
uses GROUPS.tsv with the unmodified lead join and overlay.

Spatial adds observer.lsrk and queues.lsrk in sources.order. Both are
ordinary exports with borrowed buffers. No new shared records. Existing
tests still need writable Boxes.chunks, Spatial.ids and Grid.radii.
The current records seam reads ids directly during removal.

## For the lead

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
