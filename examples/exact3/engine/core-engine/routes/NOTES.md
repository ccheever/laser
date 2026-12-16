# Routes integration

## For the lead

CeRoutesVisit, CeEntries, CeRouteFence and CeSpan now come from types.lsrk.
The route owner imports shared/visit_store.lsrk. Remove any staging of
routes/rows.lsrk. The scene now receives its Rows<Entry> at its own two
construction sites. There is no pushed set. After installing all group
transforms in the combined scratch engine, run the routes installer's
route_consumers(src) once on the scratch src directory. It changes the
consumer arguments and scene conversions for publication, structure,
native and publish. State's joined entry loop uses
self.entries.rows.iter() through that hook. The isolated state reader
uses VisitRows::get.

TurnLog.turns is accessed by lib.rs::record_with_arrival, never by
routing.rs. The route calls record with a Cause, Verdict and writes.
Please bind ce_turn_append there when the engine can lend an API Turn
handle. CeTurnStore manages opaque u32 handles and has no constructor
for a Turn from a routing cause. A separate routing log would duplicate
the engine's turn and break its numbering. The shared fence queue is
still passed by state and origin as (sequence, Option<visit>) pairs.
The routing operation now uses ce_fence_store and ce_fence_read.

DialogState uses a dedicated CeCommandFlight and keeps an active bit
for a bound empty revision. The host supplies the presented node list
through set_presented_dialogs. The only projected reads in dialogs.rs
are visit and outlet observations from view.last.tables.sides.entries.
The adapter owns no Projection.native table. shared/epochs.lsrk checks
a CeProjectionLoan in the publication owner's arena. To consume that
loan here please expose an active entry lookup by visit returning
presence, node and outlet together with the generation-matched
NodeNumbers loan. A native_tables handle alone cannot supply those
three values. Keep the externally presented dialog list separate.

At 31a620780c the snapshot owner is CeSnapshotMount. The 258-input
combined join checks without diagnostics. The merged inventory accepts
local_drag.rs. The lead now uses route_consumers after all installs.

## Binding the group

The group check builds native archives for the routes slice, route
provider and core-route declarations. Keep symbol prefixes
ce_route_provider_ and ce_route_location_ for the latter two. The route
archive includes route_hinge, which also occurs in the joint graph.
Export the engines' ce_ operations using the combined ABI, with route.rs
and location.rs in distinct modules. The two providers are built by
oracle/providers.py. Build the canonical archive using the updated
core-route order through declarations, including its text, input,
index and hooks dependencies. The engine entry points do not require a separate
copy of a shared record.

The group installer resets the scratch modules it adapts and the scratch manifest
and lockfile. Use it only on a fresh isolated copy. For a combined
engine call the individual covered, routing and dialogs transforms from
oracle/adapter/install.py on their corresponding modules. Provide the
routes_k binding path or remap that import to the combined binding
module. The provider accepts borrowed u64 fields and UTF-8 bytes.
Use providers.bundle() to include location spelling from the vendored
study helpers. The templates reference the group's oracle
directory relative to this directory. Retain the original tests,
including their cfg and defect seeding. The development diagnostic
uses thread-local transport.

## Outstanding boundaries

The session, projection and publication APIs still consume and return
Rust values. Queue events live with state. K edits sequence and expected
visit triples in one operation. The presented slice remains readable
from submit.rs. The K header owns dialog selection, lengths, binding,
release and stale acknowledgement. Keep the order of session commit,
journal recording, projection, target synchronization and publication.

Both unmodified stock and adapted contract builds report E0063 at the
core-link fixture for the missing clipboard field. This group does not
change it. See BLOCKERS.md and the separate remaining-target command in
evidence.json.
