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
