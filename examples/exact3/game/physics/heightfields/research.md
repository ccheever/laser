# Sampled terrain results

K validates in Rust order and publishes only a complete topology. It uses binary64 for axis construction and binary32 for the collapse check. Every index derives from a bounded cell count. The saved mesh check ignores Y, checks the full triangle order and returns zero on rejection. Window endpoints use different strictness. The oracle compares ordered visits before sorting, including both sides of one ULP. The largest case runs through Wasm and the unmodified native tests. The three-arm suite validates the full height array and constructs smaller complete grids.

The physics 3D port is unavailable here. hf_zero and hf_registration are local counterparts for zero canonicalization and recipe selection. TriMesh3D::seal, its cluster builder, the registry and visitor belong to that dependency. Vendor/math holds the unchanged available K sources. Vertices cross as triples because a record cannot hold a slice. The adapter supplies and releases the backing vectors and converts to Vec3. An early adapter reserved the whole cluster list for each window. Now an inline 32-word loan handles small queries. On shortage K returns the required count with the high bit set before writing. The adapter retries with that exact capacity. The ABI still requires temporary storage for the visit list. No saved mesh is published on seal failure.

The initial replay reported 31/33 because the harness matched “origin” in the repair advice for collapse. Matching “origin outside” gives the intended distinct codes. See evidence.json for Lean and integration. In bench.json each sample constructs and seals 300 8×8 fields. The physics sealer dominates both arms. Peak RSS includes the runtime. These pairs establish a baseline only.

## Recorded checks

The archive passed 42 three-arm tests both without Rust and after a fresh Rust harvest. All 34 targeted mutations failed replay. Lean approved 58 sites and left 59 residual. The original and adapted builds passed the same 13 Rust tests including exact-game-lantern-isle. Bypassing `hf_read` in a disposable overlay caused 2 test failures (`tests::seeded_missing_cells_are_refused_at_both_sides_of_a_grid_line` and `tests::the_largest_admitted_grid_seals_and_one_extra_cell_is_refused`). The driver verifies test names and counts.

The replay includes full 65,536-cell and 65,537-cell saved meshes (`test_hf_saved_capacity`) and cluster windows (`test_hf_window_capacity`), checking both sides of the cell-count guard in `hf_read` and `hf_window`. Node runs the actual Wasm builder and recognizer. Short axis and visit loans, malformed stride and insufficient triangle storage also run under all three replay engines.

Across seven alternating release pairs on compiler 335a4d45 (update 6), Rust took a median 29,838,792 ns and K through the adapter took 28,156,458 ns. The per-pair K/Rust ratio ranged from 0.86 to 1.04. That range crosses parity, so the comparison is inconclusive. Median peak RSS was 2,605,056 bytes for Rust and 2,555,904 bytes for K. Every paired digest matched. The host load average was about 34. The update 4 run gave 25,765,209 and 25,476,083 ns. See bench.json for individual measurements.

## Mutation audit and compiler update 4

A one-cell-wide grid exposes an incorrect minimum stride. Repeating Z on the third row exposes a non-strict monotonicity check that an inconsistent row alone cannot catch. Both `hf_read` and `hf_window` now have exact 65,536-cell and 65,537-cell boundary tests and targeted mutations. The fresh 40-fault `kmutate` sweep refused all 40 faults. The reviewer’s equivalent mutation `hf_m2` (`field.lsrk:130`, `lo>0` -> `lo>1`) is documented in mutation-survivors.tsv.

The driver searches the active Rust toolchain for wasm-ld when it is absent from PATH. The full run used rustc 1.100.1 (20ddd0171 2026-11-25) and compiler `9d7587d8ff26367b49c573e7b913cfbdd79e2d64` on macOS arm64. This revision has not been rerun on Linux (the reviewer previously verified the native Linux Lantern Isle run). The standalone run omitted both Rust tree variables and the Rust revision. Its K and vector hashes in oracle/k-only.json match the full check in evidence.json.
