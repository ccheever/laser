## For the lead

Supply types.lsrk once. Native --owner needs the record declarations
separated from the routines in shared/canvas_store.lsrk. The private
build joins those routines from the shared file in scratch. Portable
tests import the published file directly.

CeSceneHead now holds the live head and the outer and inner pairs for
shown, previous and pending publications. There is no separate published
PublicationStamp declaration. Header grant 1 refers to session metadata
in K. The open exact_scene::Header and Revision seams need a producer
loan for whole revisions and an authenticated acknowledgement handle.
The evaluator still requires a temporary BTreeSet<String> derived from
K-selected Plan IDs. Please expose evaluate_canvas_surfaces with a loan
of those IDs, plus a reader for numbers and layout. ce_request_data
selects the operation. Session work and delivery still need the host.

CeSurfaceInputs refers to the surface name, argument list and ordered
name range in the K payload arena. The only surface-name cache is the
result of surface_by_node, filled on demand. A read-only session borrow
that remains valid until the next mutation would remove that cache and
the DrawFailure loan. The open DrawIdentity, DrawList and DrawRequest
seams need authenticated API handles with the same lifetime.

The ledger now builds the full shared name index before any lookup.
ce_drawer_find requires a Slice[u8]. The compiler disallows lending
text.as_slice() from a persistent field. An overload taking the
retained Arena[u8] directly would remove the temporary K byte copy
on every issue, status query and name lookup.

The engine retains its inner revision and work capabilities through a
drawing call.
Draw publication has a separate outer clock. The CeDrawingHead owner
holds the last scene header, its roots and the pending acknowledgement.

The drawing join includes actions.lsrk and events.lsrk. The group builds
the five private owners under retained/ with oracle/owners.py and links
their generated bindings to draw_k. Keep one session per engine instance.
The slice exports remain available for the lead's aggregate compilation.
The separate dependency archive in oracle/deps.py supplies private
bindings to the scratch overlay. Keep it separate from the production
join to avoid duplicating core-link, core-plan and Canvas symbols.

The aggregate inventory accepts all four paths. It counts 2,211 lines
including one extra line per file. The lane brief assigns 2,207, which
is the total in coverage.csv. There is no request to change types.lsrk.
The shared prerequisite for a full replacement is a persistent engine
handle that lends committed surface values, slots, queued payloads,
and scene projection across invocations.
The reader, publisher and API still retain those objects in Rust.

The documented group check exits 1 on the stock clipboard, contract
and Apple failures. This is intentional. Preserve the failing gate
when aggregating the results. The 41 worker tests do not require
drawing. The 7 motion tests reach the core-link predicates, and both
Apple Canvas session input tests and the engine cancellation test pass.

The 86-file engine, drawing and paint join passes laser check. The
full manifest at 03cc742837 reports CeProjection in both types.lsrk
and snapshot/mount.lsrk. The snapshot owner and shared record need
distinct names before the full graph can assemble.

## Shared lifecycle integration

The posted viewport path now imports CeLifecycle and CeCoreDrawing
from types.lsrk and ce_hook_drawing and ce_hook_resize from
shared/hooks.lsrk. The single selected engine and its drawing each
use slot one. Only action two refreshes a committed viewport.
The ordinary engine still lends the committed reader, evaluator
and scene producer. For the lead, the remaining need is a loan
of the evaluated surfaces, their layout reader and the authenticated
DrawStamp from the API owner. No change to the shared record
layouts is requested.
