# Sync integration

## For the lead

The native build stages the published seat and pass modules separately.
game/core/shared now has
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

Native session assembly now also imports shared/contracts/instance_rows.lsrk
and the unchanged game/core/shared/owner.lsrk in the group vendor directory.
The two independent ordered prefixes keep entity and instance owners separate.
Use the generated visible method with the view, ticket and serial before
frame and device reads. The frame adapter still needs to own those calls.
The sync adapter checks on reacquisition. Its test rlib has method tracing
only when RC_SYNC_TRACE is set. Keep calls to the sync slot adapter after
the registration transformations.

The K clock exports rc_renderer_new, rc_renderer_sync and rc_renderer_advance.
They govern the clock, work accounting and step decisions. The surrounding
facade still owns the host callbacks. The renderer group needs a live
Store owner-change loan, a typed observer request and response channel,
and a Sim page cursor shared by the core and renderer adapters to retire
the remaining host orchestration. Neither a change to types.lsrk nor
a new vendor fork is needed for the current build.

The root audit currently counts only single-archive sources. Please
extend oracle/audit.py to accept the native owner's exact assembly
from sync/oracle/session.py as a second linked unit. Validate the
source digest against sync/evidence.json owner.sha256 and include the
native paths in the check on k_paths. The group check validates all
six native sweep files under sync/oracle/sweeps. The existing combined
oracle/kmutate.tsv projection contains the seven portable files. Also
append the following tab-separated row to the root mutation-survivors.tsv.

```tsv
sync/marks.lsrk	37	<	<=	SURVIVED	When the next break equals end, assigning that break leaves end unchanged and it cannot equal first after the nonempty guard.
```

### Route arena

The route arena uses the exact RcSlotRoute declaration from shared/slots.lsrk.
The lead's rc_slot_find and rc_slot_bind receive a transient two-row window
with room for the new route. slot_adapter.py builds the independent owners
in state/sources.order before the existing native session. Check the source
hashes in evidence.json under state as well as owner in the aggregate audit.
Please expose the registered producer and order evaluator as typed scoped
requests, and a lifetime-bound LookChange and Store loan for those requests.
The cross-group KeySet<ScopeKey> in Records and Geometry also needs a
shared K scope accumulator so those providers can lend one owner to sync.

### Shared interface review at 2eb275736a

The following dependencies refer to the names in SEAMS.tsv. I used
the published registration, callback, slot, binding, lease, epoch,
instance, seat and pass contracts. The live registration lookup uses
the exact RcRegistrationState module through state/registry.lsrk.
Please publish these remaining interfaces under shared/ so the four
renderer files can give up the corresponding Rust fields.

| Interface | What the renderer still needs |
|---|---|
| producer::Registered and producer::Registrar | A publication operation for name, declaration ranges, bindings, shader key, geometry, initial payload and callback handles. RcRegistrationState covers identity and the five flag selectors. RcPipelineBook is a pipeline declaration writer owned by the registrar. It cannot lend a completed registration. |
| producer::Producer and renderer::Slot | A slot-owned opaque producer and matching Store handle with scoped register, sync, until, retire and forget requests, including a typed callback failure and abort path. RcProducerCalls covers pending and deadline selection. RcSlotTable routes ids and admits a dense slot. Neither table contains producer bodies. |
| records::Store | A borrowed owner-change cursor and record/seam observer operations keyed by a checked store generation, plus a scope wake accumulator shared with Geometry. RcPayloadLease provides extent and generation, without the typed records or observers. |
| gpu::Gpu | A capability and handle loan for the current device, including format, samples, retained objects and rebuild operations. RcDeviceEpoch supplies current, newest and next id. |
| renderer::Seat | A view payload loan bound to the reservation generation for world cursor, settings, camera pair, schedule, frame stamp, pixel state and presentation lifetime. RcSeatSlot owns the transaction and visibility. |
| post::PostHooks and layers::LayerHooks | Give RcPassHooks an installed producer id and dispatch requests for filter, check, schedule, forget, layer admission and device replay. Hook eligibility and installation already execute in K. |
| time::Uniform, arrival::Pending, producer::Deadline and renderer::producer_of | The closed decisions already use the published APIs. Keep the live producer and Records arguments with their existing owners until the scoped request interface lands. |

### World reads

The world adapter now reads the pose listener latch directly and uses
the published RcLookRow for the sorted restart permutation. Please
provide a scoped resolver for RcLookRow.value tied to the borrowed
LookChange page, including the lifetime of the matching camera and
WorldPose slice. The current index is only valid during one pass over
the input. A persistent slot number alone cannot keep this loan alive.

### Pose observers

The K registry reads the published selectors 4 and 2 and returns one
observer request per slot. The live request still needs the matching
Store and scope under one generation. Please expose a cursor over
RcOwnerChange with typed owner and latest-pose loans, a receiver for
moved and moved_bound, and a call path for the optional eager order
rule. The reply must propagate refusal and release that loan before
the next change. RcPayloadLease alone cannot provide those operations.

The group integration check also loads the state owners in
state/sources.order. The stage function in oracle/state.py selects
RcSlotRoute from shared/slots.lsrk, the registry declarations and
functions from shared/registered.lsrk and RcLookRow from types.lsrk.
Those exact inputs are hashed for their respective sweeps. The four
state owners need entries alongside the other native unit in the
aggregate audit. They have no surviving mutations.
