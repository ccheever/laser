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

## Nested hull saves and adapter checks

The hull shape has a list of lists of corner indices. Its header is
53 bytes. The short-write test inherited a 56-byte buffer from the
fixed-triple mesh format. Wasm reported codec result 429 with code 3
because that buffer was large enough. The test now supplies 52 bytes.
The 168 shape and codec records include every truncation of a valid
tetrahedron, bad counts and indices, trailing data, and nonzero offsets.
The 597-row replay and all 49 deliberate edits passed their checks.

The native generated comparison uses a separate random seed for hulls.
It compares both valid output bytes and the actual reason, error location
and cursor on refusal. The 1,000,000 streams produced 172,815 accepted,
159,027 end, 163,621 invalid-count and 504,537 invalid-topology results.
The nine individual early returns in the adapter all changed observations.
For the seal fault the comparison stops after the independent hull rows,
before the later contact tests unwrap their hull constructors.

The first integrated build, before adding the hull codec, passed all
eight face-preference tests, seven geometry tests, seven point-hull tests
and eight prism tests. Physics-hulls passed four with one ignored.
The geometry corpus passed five with 36 ignored. Its snapshot hashes are
in integration.json. Only the complete face-preference file exercises
the integrated SAT implementation throughout. Geometry and authoring
tests include operations whose Rust bodies still run. They do not get
file credit from these counts.

The terrain probe adds 21 source cases. Box, line, front, back, side,
zero-area, nonfinite and extreme-coordinate results come from the
original source_material. A facet reuses the unchanged mesh normal
expansion before publishing its two triangle faces and three sides.
The same 65-word table is available to SAT. A 64-word destination is
explicitly refused. Standalone mesh polygon projections, witness
reduction and feature selection are now also routed through the native
adapter. The extended 618-row comparison refused all 56 targeted faults
and all thirteen adapter bypasses. The 597-row build remains the prior
codec checkpoint. The integration snapshot is identified separately
by its source hash.
