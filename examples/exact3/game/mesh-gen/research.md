# Mesh generation

The vector observer records the stock sequence of vertex and index words,
including normals, raw colors, winding and offsets, as a 64-bit FNV digest.
It repeats the same inputs through the native adapter. The K replay checks
each appended suffix before rebasing to zero for a separate finish check.
The native runs also check combined builders. A digest collision could hide
a difference. Largest logical sizes use planner tests without a large loan.

K owns size arithmetic, the first sticky error, transforms, assembly order,
the seeded lobe stream, normal checks and topology. The Rust facade lends
contiguous tails after a size request, renders error tags as strings, and
converts between words and the caller's Vertex type. Height sampling calls
the actual 3D dependency and paint is a caller closure. Both callbacks
remain outside K. No local heightfield approximation is used. Vector and
quaternion math uses unchanged game-math declarations. K defines its own
packed tint, checked count calculations, random step and channel conversion.
The public MeshBuilder has no method to observe a failed builder's internal
mesh. K discards a refused solid's whole suffix. The Rust builder may have
staged some faces. Per-face reservation order preserves the first error.
Debug formatting differs. Single contiguous word loans have u32 lengths,
limiting a seven-word vertex slice to 613,566,756 vertices. This is above
the primitive budget but below the theoretical limit for imported shapes.

The stock tests include composite construction, painting and callback
failures. Extra cases include zero rotations, malformed triangles,
nonfinite positions, degenerate output, narrow sizes and random cylinder
counts (seed 2026). Very large arch, wire, cylinder and foliage requests
fail before allocation. The initial whole-solid budget logic could report
the wrong face label on a gable. The planner now checks the three quads
before the two triangles. test_faces covers both dimensions and ordering.
The transport helper has tests at the axis selection and rotation thresholds
and synthetic nonunit inputs to exercise both dot product clamps.

The paired workload builds oriented boxes. It includes adapter traffic and
validation and excludes foliage, callback time and large imported shapes.

The separate kmutate scans initially refused 31 of 40 mesh changes, 26 of
40 solid changes, 27 of 40 foliage changes and 32 of 40 composition changes.
I reapplied the 26 behavior-changing survivors to the expanded replay, which
refused each one. On ambiguous lines all matching operator positions were
tested. The other 18 changes are listed in mutation-survivors.tsv. Private
success sentinels do not control publication. K validates both emitted counts
against the requested tail. The scan line numbers in oracle/km.tsv precede
the 16-line face budget insertion at mesh.lsrk line 156. The new tests cover
the exact axis and transport cutoffs, leaf clamping, individual storage
shortages, incomplete index triples and exact degeneracy threshold. Lean
refused a three-iteration test loop, so the three assertions are explicit.

All three unmodified primitive tests and all three Storm tests passed.
Storm builds a scene and validates shaders. Its original test returns on
failure to create a device at fixtures/storm/tests/storm.rs lines 72–73.
The host has no GPU adapter, so this pass gives no pixel evidence.

## Baseline and evidence

Six alternating optimized pairs had equal checksums. Median Rust time was
35.274 ms and K time was 34.337 ms. Median process peak RSS was
2176 KiB for Rust and 2176 KiB for K. This shared machine
was under variable load. These measurements do not isolate heap allocation.
See oracle/bench.csv for every observation.

Both Lean builds reported 396 approved and 96 residual sites each.
All 59 groups passed the release, forced-check sanitizer and Pilot
comparison and ran again on Wasm. All 20 targeted mutations were
rejected by Wasm replay. The evidence includes the compiler and Rust version
for this run. Record arguments and floating fields still require joining
sources across both targets.
