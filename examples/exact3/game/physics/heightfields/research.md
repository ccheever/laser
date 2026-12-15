# Sampled terrain results

K validates in Rust order and publishes only a complete topology. It uses binary64 for axis construction and binary32 for the collapse check. Every index derives from a bounded cell count. The saved mesh check ignores Y, checks the full triangle order and returns zero on rejection. Window endpoints use different strictness. The oracle compares ordered visits before sorting, including both sides of one ULP. The largest case runs through Wasm and the unmodified native tests. The three-arm suite validates the full height array and constructs smaller complete grids.

The physics 3D port is unavailable here. hf_zero and hf_registration are local counterparts for zero canonicalization and recipe selection. TriMesh3D::seal, its cluster builder, the registry and visitor belong to that dependency. Vendor/math holds the unchanged available K sources. Vertices cross as triples because a record cannot hold a slice. The adapter supplies and releases the backing vectors and converts to Vec3. An early adapter reserved the whole cluster list for each window. Now an inline 32-word loan handles small queries. On shortage K returns the required count with the high bit set before writing. The adapter retries with that exact capacity. The ABI still requires temporary storage for the visit list. No saved mesh is published on seal failure.

The initial replay reported 31/33 because the harness matched “origin” in the repair advice for collapse. Matching “origin outside” gives the intended distinct codes. See evidence.json for Lean and integration. In bench.json each sample constructs and seals 300 8×8 fields. The physics sealer dominates both arms. Peak RSS includes the runtime. These pairs establish a baseline only.

## Recorded checks

The compiled K passed 37 three-arm tests and the suite refused 30 seeded mutations. Lean approved 57 sites and left 60 residual. The reference and adapter each passed the same 13 tests including exact-game-lantern-isle. The runner compares names as well as counts and invalidates restored library timestamps to exclude cached harvest tests.

The full grid has 66,049 samples and 131,072 triangles. Node runs the actual Wasm builder and recognizer. Short axis and visit loans, malformed stride and insufficient triangle storage also run under all three replay engines.

Across seven alternating release pairs, Rust took a median 22,807,125 ns and K through the adapter took 23,193,208 ns. Median peak RSS was 2,605,056 bytes for Rust and 2,506,752 bytes for K. The paired digests matched. See bench.json for individual measurements.
