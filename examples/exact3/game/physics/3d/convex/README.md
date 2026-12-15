# Convex geometry

| Rust entry | K entry | Owner |
|---|---|---|
| ConvexHull3D, seal | P3Hull, p3_hull_seal | The shape table publishes a sealed hull after checking all oriented faces and paired edges. A rejected build keeps no loans. |
| Data::shape, encode, decode | p3_hull_shape, p3_hull_encode, p3_hull_decode | The wire stream contains vertices and face lists. Decode seals before publication. |
| Geometry face, normal, point, support, incident and edges | p3_convex_ functions with the same suffix | Queries borrow P3Geometry and the matching numeric hull store. Boxes derive local topology from the feature ordinals. |
| rounded::closest, segments, core, pair, against | p3_convex_closest, p3_convex_segments, p3_convex_core, p3_convex_pair, p3_convex_against | Per-query values. P3Patch owns up to four ordered witnesses. |
| rounded::clip_interval, spans_face | p3_convex_clip_interval, p3_convex_spans_face | A clipped parameter span stays with the caller. |
| clip::plane, feature, faces, reduce | p3_clip_plane, p3_clip_feature, p3_clip_faces, p3_reduce | The caller loans point and witness buffers. K owns clipping, order, feature identity and reduction. |
| poly::sat, source_material | p3_sat, p3_convex_source_material | Contact query scratch lives through one pair. A caller releases all loans on return. |

The table defines the interface. See coverage.csv for the current ownership.

Run `./check.sh` here. It builds and verifies the production join,
replays the committed vectors on Wasm and the three native test arms,
reharvests them from the pinned module and checks targeted mutations.
The observer lives in oracle/cases.rs. Floating results compare by bit
pattern including signed zeros, except NaNs which compare by class.

## Hull loan

The input has three counts for vertices, faces and corners, followed by
vertex triples, face offsets including the last endpoint and the vertex
index list. The caller obtains word counts from `p3_hull_words` and
`p3_hull_scratch`. Only zero publishes the store. Status 1 rejects
an open size, 2 a nonfinite coordinate, 3 an index or face size, 4 a
plane, 5 face winding and 6 edge incidence. Status 7 means malformed
transport and 8 means insufficient scratch or output. P3Hull's starts
count words within this hull's store. The shape owner releases the
scratch after seal and retains the store until the last query completes.

## Decision probes

The original 618 inputs were retained. The expanded suite checks short loans,
malformed offsets, private simplex reductions, face lookup, flip, reach,
edge scoring, axis order, stopping conditions and exact tolerance boundaries.
The observer appends readers inside a scratch copy of the pinned modules.
For block-local predicates, oracle/expressions.py takes the expressions from
the original source. The projected reader submits the same arguments to
the K functions used by production. An early return is tested independently
on each projected reader.

The ten-file mutation sweep used the initial source line numbers in
mutation-survivors.tsv. Of 371 trials, 290 failed the initial replay and
81 required review. The targeted edits named audit_* exercise the 71
additional distinctions. Two of these now undo the signed-zero tie fix.
The ledger describes the ten edits that leave the published result unchanged.

## Cargo projection

The hull Data implementation passes the reader's remaining bytes straight
to K. A short unpublished loan is retried with twice the space. On return
the projection advances by the K cursor, rebases the error position and
maps its code to the original public message. Successful decode projects
the very same K store as seal. The writer appends K's encoded bytes. K's
schema bytes are projected into Rust's Shape with the static in-memory
field names restored. K also supplies the box face and edge constants
used for slice-valued lookups. Those two immutable tables live for the
duration of the process.
