# Sampled terrain results

K validates in Rust order and publishes only a complete topology. It uses binary64 for axis construction and binary32 for the collapse check. Every index derives from a bounded cell count. The saved mesh check ignores Y, checks the full triangle order and returns zero on rejection. Window endpoints use different strictness. The oracle compares ordered visits before sorting, including both sides of one ULP. The largest case runs through Wasm and the unmodified native tests. The three-arm suite validates the full height array and constructs smaller complete grids.

The physics 3D port is unavailable here. hf_zero and hf_registration are local counterparts for zero canonicalization and recipe selection. TriMesh3D::seal, its cluster builder, the registry and visitor belong to that dependency. Vendor/math holds the unchanged available K sources. Vertices cross as triples because a record cannot hold a slice. The adapter supplies and releases the backing vectors and converts to Vec3. An early adapter reserved the whole cluster list for each window. Now an inline 32-word loan handles small queries. On shortage K returns the required count with the high bit set before writing. The adapter retries with that exact capacity. The ABI still requires temporary storage for the visit list. No saved mesh is published on seal failure.

The initial replay reported 31/33 because the harness matched “origin” in the repair advice for collapse. Matching “origin outside” gives the intended distinct codes. See evidence.json for Lean and integration. In bench.json each sample constructs and seals 300 8×8 fields. The physics sealer dominates both arms. Peak RSS includes the runtime. These pairs establish a baseline only.

## Recorded checks

The archived source at `93248e5dd` passed 40 three-arm tests both with the committed vectors alone and after a byte comparison with a fresh Rust harvest. The replay caught 30 targeted mutations. Lean approved 57 sites and left 60 residual. The original and adapted builds passed the same 13 Rust tests including exact-game-lantern-isle. The driver compares test names as well as counts and refreshes the library timestamp after restoring the workspace to prevent reuse of a harvest binary.

The full grid has 66,049 samples and 131,072 triangles. Node runs the actual Wasm builder and recognizer. Short axis and visit loans, malformed stride and insufficient triangle storage also run under all three replay engines.

Across seven alternating release pairs, Rust took a median 28,721,584 ns and K through the adapter took 28,846,584 ns. Median peak RSS was 2,637,824 bytes for Rust and 2,523,136 bytes for K. Every paired digest matched. See bench.json for individual measurements.

## Compiler update 2 and mutation audit

A one-cell-wide grid exposes an incorrect minimum stride. Repeating Z on the third row exposes a non-strict monotonicity check that an inconsistent row alone cannot catch. The new probe checks both conditions. The repeated sweep refused all 40 faults.

The wide count check keeps 4,294,967,300 distinct from 4 samples. The replay also exercises mixed invalid inputs, exact and adjacent extent values, subnormal spacing and axis collapse on each side of the limit.

The full run used rustc 1.100.1 (20ddd0171 2026-11-25) and compiler `378c10b84def2dd2baa2c8a5c6f9fd7d15c7f5fe` on macOS arm64. Linux x86-64 remains unverified. The standalone run omitted both Rust tree variables and the Rust revision. Its K and vector hashes in oracle/k-only.json match the full check in evidence.json.
