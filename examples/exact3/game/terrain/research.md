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
miss collisions.

The initial renderer run stopped at device creation on stock Rust and both
overlays. The host lacks a system Vulkan loader. An existing Playwright
Chromium installation supplies SwiftShader. With its loader and ICD, stock
Terrain and Foliage passed four tests each and both overlays passed the
same tests. The unmodified cases require GPU command submission and texture
readback, including the road pixel and golden wheat region. The driver
runs on the CPU. Its hashes are in evidence.json. This result gives no
hardware performance evidence.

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

An independent audit found a signed-zero discrepancy. The old survivor
explanation failed to check the lighting call with a zero floor. A
regression reproduced the incorrect sign bit at offsets 12, 44 and 76.
The maximum now takes the floor on equality. New native observations
and K assertions cover all lighting words, a nonzero second cloud axis
component and normals just below, at and above the step floor.
See AUDIT-RESPONSE.md for the examples and mutation-survivors.tsv for
the remaining equivalences. The tests cover individual buffer
shortages, registration capacity, narrow counts, an exact shader byte digest
and a same-length mismatch for the depth pass name. The new cases check
the cloud speed threshold, validation order, and a four-million-vertex
grid before any allocation. The stock and adapter road queries also test
NaN results by class and negative zero by its exact representation.

There are no duplicate declarations, unresolved names, arenas or signed
i64 slices in the joined library. The single eq_at call checks the length
before comparing a literal. The largest sum of fixed locals in any test
function is 31,324 bytes. Wasm replay links a two MiB stack. The arithmetic
with decimal constants in the game-math reduction kernels is binary64.
The road calculations bind binary32 coefficients to typed locals.

## Baseline and evidence

Six alternating optimized pairs had equal checksums. Median Rust time was
39.184 ms and K time was 24.593 ms. Median process peak RSS was
1920 KiB for Rust and 1920 KiB for K. This shared machine
was under variable load. These measurements do not isolate heap allocation.
See oracle/bench.csv for every observation.

Both Lean builds reported 161 approved and 82 residual sites each.
All 83 groups passed the release, forced-check sanitizer and Pilot
comparison and ran again on Wasm. All 29 targeted mutations were
rejected by Wasm replay. The evidence includes the compiler and Rust version
for this run. Record arguments and floating fields still require joining
sources across both targets.
