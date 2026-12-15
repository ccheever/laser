# Terrain

[observed] The two elevation grids, seeded samples, packed words, curve, invalid
configurations, exact grid cap and step overflow run through the three arms and
Wasm. The public harness links stock Rust. A second observer appends a main
function in scratch to an unchanged copy of the module so it can also measure
the private mesh builder, payload and shader assembly. The adapter runs both
observers. Geometry checks include normals, triangle order and little-endian
positions via FNV over each complete mesh. The largest test is 625 vertices.
The original shader version test checks all four cascade counts. K tests the
producer request flags and narrow count failures. Hash comparison alone can
miss collisions. No pixel result was obtained.

The terrain and foliage tests fail creating WGPU at terrain.rs:173 and
foliage.rs:140. Stock terrain also fails there. See evidence.json for output.
The GPU checks stay enabled and check.sh exits with a failure. The original
test still covers shader validation and frame recording before the device call.

Game math supplies normalization, sine, cosine and exp from unchanged vendor
files. The 3D dependency supplies packed cloud and shadow receiver inputs.
Core's component macro and renderer's concrete registrar, passes, changes
and owner handles stay on the Rust side of the interface. Render-core has
no corresponding K Registrar API. K owns decisions, operation order, data
layout, packing and the producer's logical slots. The view and role are
translated at the boundary. The original WGSL data is committed in K and
the Rust constant exposes a copy of the road text. No game source is needed
for the K build. Hex escapes were required for multi-line shader data.

One mutation first used an ambiguous substring (`AssertionError: return 14`).
The narrowed edit now changes only the nonfinite height refusal. The measured
100,000-point elevation workload excludes mesh creation, shader validation,
rendering and producer traffic. See oracle/bench.csv for raw samples including
process RSS. Keep the existing renderer.

The separate kmutate run tried 40 road, 40 terrain and all 28 shader
changes. It first rejected 36, 35 and 28 respectively. New short-loan
cases pass independently too few heights, bytes or indices, a short patch
and a short registration array. Another case passes the widest segment
count to the mesh function to distinguish its native error. Reapplying
the five affected changes after those tests rejected all five, including
both possible sites on the line with two disjunctions. The four remaining
changes preserve the exact result. See mutation-survivors.tsv and the
per-edit record in oracle/km.tsv. The extra shader test checks the required
size and full byte digest with small dependency fragments. Stock Foliage
independently gave the same adapter error as the overlay.

## Baseline and evidence

Six alternating optimized pairs had equal checksums. Median Rust time was
18.101 ms and K time was 19.520 ms. Median process peak RSS was
1920 KiB for Rust and 1920 KiB for K. This shared machine
was under variable load. These measurements do not isolate heap allocation.
See oracle/bench.csv for every observation.

Both Lean builds reported 161 approved and 82 residual sites each.
All 69 groups passed the release, forced-check sanitizer and Pilot
comparison and ran again on Wasm. All 25 targeted mutations were
rejected by Wasm replay. The evidence includes the compiler and Rust version
for this run. Record arguments and floating fields still require joining
sources across both targets.
