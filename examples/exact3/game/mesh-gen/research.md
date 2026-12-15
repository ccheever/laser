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

The import preflight takes the original 64-bit counts before any vertex
packing. Single-buffer operations preserve the ABI's storage refusal.
For larger meshes K validates runs of indices and their full vertex
domain, checks combined sizes, and transforms borrowed chunks. Each
chunk uses at most 65,535 vertices or indices. Finalization checks
the header once, all vertices in order, then triangles with three
gathered positions apiece. K returns the local error offset and the
adapter translates it to the caller's offset. The full check also
forces three-vertex chunks against the stock transcript. The practical
size still depends on host memory. No 17 GiB allocation was attempted.

The scan initially accepted an unconditional return on the first
triangle. test_later_triangle checks the error code and ordinal for a
second triangle with zero area or a bad index. The recorded edit failed
on replay. Of 160 edits, 143 were refused including this follow-up.
See oracle/km.tsv and mutation-survivors.tsv for the other 17.
Private success sentinels do not control publication. K validates both
emitted counts against the requested tail. The tests cover the axis and
transport cutoffs, leaf clamping, individual storage shortages, incomplete
index triples and exact degeneracy threshold. Lean refused an earlier
three-iteration test loop, so the three assertions are explicit.

The largest test allocates 76,172 bytes of fixed arrays in a single
function. The Wasm replay explicitly links a two MiB stack and compares
the foliage digest. The library uses caller storage. No signed i64 slice,
arena, eq_at, duplicate declaration or unresolved call was found. Decimal
arithmetic in the vendored angle reduction is binary64. The binary32
factors in primitive construction are typed locals.

All three unmodified primitive tests and all three Storm tests passed.
Storm can return early on a host without a device. The new check captures
its readback metrics and requires them on the software Vulkan path. This
run used the existing Chromium SwiftShader driver. Storm reported the
following after rendering.

```
storm 320x180 metrics: FrameMetrics { mean_luma: 110.14772, p5: 35.0, p50: 104.0, p95: 207.0, p99: 216.0, clipped_pct: 0.0, left_mean_luma: 127.95185, right_mean_luma: 92.34358 }
```

## Baseline and evidence

Six alternating optimized pairs had equal checksums. Median Rust time was
39.791 ms and K time was 37.056 ms. Median process peak RSS was
2176 KiB for Rust and 2112 KiB for K. This shared machine
was under variable load. These measurements do not isolate heap allocation.
See oracle/bench.csv for every observation.

Both Lean builds reported 425 approved and 106 residual sites each.
All 71 groups passed the release, forced-check sanitizer and Pilot
comparison and ran again on Wasm. All 26 targeted mutations were
rejected by Wasm replay. The evidence includes the compiler and Rust version
for this run. Record arguments and floating fields still require joining
sources across both targets.
