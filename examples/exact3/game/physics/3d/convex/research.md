# Convex contact

The first slice calls the pinned private rounded functions through an
observer appended to a scratch copy. There are 30 clipped spans, 60
segment pairs, four face-tilt checks and 44 capsule contacts. A previous
normal breaks coincident-core ties. Parallel cores keep two separate
feature IDs only when the overlap and tilt checks both pass. Native,
sanitized, Pilot and Wasm agree with Rust on these cases. The first
observer build used debug-only counters with release dependencies and
failed with missing QueryWork and Work.counts. The observer now matches
the release dependency configuration.

The expanded sample includes 36 hull inputs, 48 box feature checks,
44 plane clips and 44 witness reductions. The hull build checks each
oriented plane against every submitted vertex. It sorts directed edges
in place by endpoints, direction and face using a binary heap. Invalid
topology returns the first error in Rust's order. The test probes read
the normals through an identity-frame geometry, which may normalize
signed zero. The vector comparisons themselves keep both signs distinct.

The 44 separating-axis samples use the original resting, rotated and
nearly separated pair generators in tests/unit/face_preference.rs plus
crossed, coincident and tetrahedron inputs. The resting series uses
stride 37 and the rotated series uses stride 193. These subsets do
not exhaust the Rust tests. The first run failed at SAT vector 321.
Seven differing results traced to the two box Z face vertex orders.
Using the original cyclic ordering fixed both winding and tie breaks.
The full 354-case check then passed with all 32 seeded faults rejected.

The rounded-against solver uses the four-row simplex and a subset
enumeration in K. Invalid weights, containment, repeated support,
insufficient progress and the caller's iteration budget are separate
paths to the degraded hull result. A box can take the sphere shortcut.
A core tilted close enough to a face may instead publish a span with
two feature IDs and a lower bound. The 72 additional probes cover box
and hull inputs at budgets 0, 1 and 24. All 426 probes passed Wasm and
three-arm replay, with 40 seeded changes detected. The generated native
binding with the Rust projection matched the 426 rows, and bypassing
against changed all 72 of its rows.

The native integration uses K to seal and retain immutable hull words
and compute SAT, core projections and round contacts. Unported mesh
callers still see a Rust projection of hull arrays. Rust still builds
open terrain facets, constructs geometry, supplies Vec storage for K
scratch, handles saves, and runs the original standalone mesh clip
helpers. The projections are scaffolding. No memory or performance claim
is made for this partial adapter.
