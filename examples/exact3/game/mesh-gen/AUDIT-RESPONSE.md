# Mesh generation audit response

## F5 · Wire transport

The Rust transcript now includes the shallow wire from (0, 0, 0) to
(10, 1, 3) with sag and radius 0.05, four segments and four sides.
`test_transport_cutoff` also distinguishes 1e-5 from the next larger
binary32 value. The `transport-floor` and `transport-tie` edits
exercise the scale and the strictness of the rotation test.

## F6 · Infinite area

The vector observer finishes both a finite-area triangle and a triangle
with finite 1e20 legs whose area overflows. `test_area_overflow` requires
code 74 and detail 0x7f800000 for the latter. The `finite-area` edit
drops the finite check. Both finish paths use the same K area calculation.

## F7 · Vertex and storage limits

`test_total_import` distinguishes the one-loan limit of 613,566,756
seven-word vertices, the next vertex, u32::MAX vertices and an overflowing
combined vertex count. The single-loan planner returns 28 at u32::MAX
and 67 or 68 for overflow. The `word-limit` and `import-limit` edits
check both boundaries.

The Rust-facing builder can now process a larger import using multiple
loans. K selects the path, validates index runs against the whole shape,
checks the total vertex count, rebases indices and checks the finished
mesh. The host supplies storage, the full index length and slices of
the requested data. `test_multi_loan` and `test_gathered_triangle` check
the component operations. The full check also builds an adapter with
three vertices per loan and compares the entire transcript against stock
Rust. This exercises the split path without allocating a 17 GiB buffer.
The maximum logical counts are tested arithmetically.

## Reproduction

Run `./check.sh` for the native comparison, three-arm and Wasm replay,
targeted mutations, primitive tests and Storm. Skipping any of the 13
K operations fails the observer check. Skipping `mg_finish` must change
the result or stop the observer. The first reviewer lacked some offline crates.
The check uses Cargo's reported artifacts with the pinned lock file.
`./check.sh k-only` exercises committed K and vectors without Rust.
See evidence.json and oracle/km.tsv for results.

## Additional scan finding

The scan accepted an unconditional return after the first triangle
in mg_finish. The new `test_later_triangle` first finishes two valid
triangles, then checks a degenerate second triangle and an out-of-range
second triangle. The expected failures carry ordinal 1 and codes 74
and 73 respectively. The `later-triangle` edit repeats the early return.

## Second audit B · Cylinder and area bounds

The Rust observer and both adapters run 12 new cases. Cylinders cover
two and three sides and lengths below, at and above 1e-5, plus 5e-5.
Triangles use a unit base and heights below, at and above 1e-10, plus
5e-10. The observer records the adjacent binary32 values with next_down
and next_up. The K replay checks refusal codes or the full output digest.
The cylinder-length, cylinder-sides and triangle-area edits in
oracle/mutations.tsv repeat the three surviving mutations.

## Second audit A2 · Split finish

The new triangle fixtures have four vertices. With three vertices per
loan, an empty index list exercises mg_header, a zero normal at vertex 3
exercises mg_vertices in the second loan, and a tiny triangle exercises
mg_face. Skipping any of these must change the answer or stop the observer.

Three default substitutions leave the public output unchanged. The
initial state is zero, the ordinary imports fit their loans and the two
paths produce the same mesh. The check separately corrupts initialized
state and the import status after K returns. It also checks that changing
mg_windows to false removes the split path, including mg_part, from the
three-vertex observer. This is path evidence for mg_windows.
