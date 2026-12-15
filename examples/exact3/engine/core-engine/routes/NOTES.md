# Routes integration

## For the lead

Please publish the CeRoutesVisit declaration in rows.lsrk verbatim for
the publisher, state and routes groups. CeEntries.rows should address
the occupied slice and CeEntries.inspector the seven control words
documented in visits.lsrk. The origin field indexes the one-based URL
loan in tab order. Publication needs to accept those rows and URL spans
directly, including pushed, to retire Rows<Entry> and BTreeSet snapshots.
For the shared back_fences queue please declare CeRouteFence with
sequence: u64, present: u64 and visit: u64 in that order. The current
local representation is a slice of triples. Keep the existing shared
descriptors. Assemble join.list after state and windows. Strip import
lines when joining. packet.lsrk belongs to the provider archive only.
The standalone check extracts the same helpers from byte copies.

## Binding the group

The group check builds native archives for the routes slice, route
provider and core-route declarations. Keep symbol prefixes
ce_route_provider_ and ce_route_location_ for the latter two. The route
archive includes route_hinge, which also occurs in the joint graph.
Export the engines' ce_ operations using the combined ABI, with route.rs
and location.rs in distinct modules. The two providers are built by
oracle/providers.py. The engine entry points do not require a separate
copy of a shared record.

The group installer resets three scratch files and the scratch manifest
and lockfile. Use it only on a fresh isolated copy. For a combined
engine call the individual covered, routing and dialogs transforms from
oracle/adapter/install.py on their corresponding modules. Provide the
routes_k binding path or remap that import to the combined binding
module. The provider accepts borrowed u64 fields and UTF-8 bytes. The templates reference the group's oracle
directory relative to this directory. Retain the original tests,
including their cfg and defect seeding. The development diagnostic
uses thread-local transport.

## Outstanding boundaries

The typed session, projection and publication APIs still consume and
return Rust values. The queue keeps the original event and back-fence
payloads. Dialog state exposes selected and presented to other modules.
K decides the release mask and acknowledgement match. The adapter owns
the buffers and performs the transfers. A shared whole-engine installer
must preserve these loans and the order of session commit, journal
recording, projection, target synchronization and publication.

Both unmodified stock and adapted contract builds report E0063 at the
core-link fixture for the missing clipboard field. This group does not
change it. See BLOCKERS.md and the separate remaining-target command in
evidence.json.
