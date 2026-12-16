# Sync integration

## For the lead

The production join currently selects shared/sources.order, which omits
shared/contracts/seats.lsrk and shared/contracts/passes.lsrk. Please stage
both before sync and make them available to oracle/group.py for the sync
replay. No types.lsrk change is requested. game/core/shared now has
owner.lsrk, simread.lsrk, camera.lsrk and change.lsrk. Please include the
live pool and Sim loan providers when the combined renderer can receive
them from the actual game/core adapter. A host Rc key cannot be passed
as a GcInstanceKey.

The combined check's join.manifest() currently raises
`AssertionError: game/render-core/src/faults.rs` (237 in the values ledger,
238 in inventory). The sync check validates all twelve of its paths against
GROUPS.tsv and the Rust tree with PLAN's terminal row and passes the same
ordered GROUPS.tsv group list to join.join. Please reconcile the aggregate
ledger line convention centrally.

The native session now uses shared/contracts/{seats,passes}.lsrk unchanged
via a separate --owner build. This keeps the portable sources.order free
of duplicate declarations. The session order is in native/sources.order.
The slot adapter installs its generated rlib beside the lead's joined
rlib under the configured target. Preserve this step in the combined
adapter until there is a shared persistent owner build.
