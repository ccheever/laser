# exact-game-mesh-gen in Laser K

| Rust API | K interface | Ownership |
|---|---|---|
| linear_rgba | mg_rgba | Packed RGBA result |
| MeshBuilder, new, default | mg_init | One builder owns vertex and index cursors and first refusal. Caller lends backing words |
| add_shape, add_height_grid | mg_shape, mg_grid | K appends transformed or painted vertices and rebased indices. 3D supplies heightfields. Caller supplies callbacks |
| add_box, add_oriented_box | mg_box | Builder appends six faces from local corners |
| add_gabled_roof, add_arched_roof | mg_gable, mg_arch | Builder owns cap and slope order |
| add_tapered_cylinder, add_sagging_wire | mg_cylinder, mg_wire | Builder owns ring frames and winding |
| add_foliage_cluster | mg_foliage | Local seeded generator, no persistent RNG |
| finish | mg_finish | Consumes builder. Publishes validated shape or first error and discards loans |

Run `./check.sh` with LASER, LASER_LEAN_CHECK, RUST_TREE, CARGO_TARGET_DIR
and LASER_CACHE_DIR set. The test overlay uses exact-game-storm.
Run `./check.sh bench` for six alternating optimized pairs measuring oriented box
with matching checksums and process peak RSS. Compare medians descriptively.
See coverage.csv for implementation status. A trap discards unpublished work.

mg_plan requests exact detached tails. mg_emit writes them, advancing
both counts together. Short backing can retry. mg_finish validates the
published prefix and returns an error with the first offending ordinal.
The adapter supplies resizable storage, renders status messages and calls
the 3D heightfield dependency and user closures. Imported shape loans
must fit in a u32 count of words, with seven words per vertex.

## Rendering tests

The checks run unmodified Cargo tests against WGPU. On Linux they respect
an installed Vulkan loader or a caller's ICD settings. If neither exists,
the harness looks in the Playwright browser cache for an existing Chromium
SwiftShader distribution. Set `SWIFTSHADER_DIR` to select a directory with
`vk_swiftshader_icd.json`, `libvk_swiftshader.so` and `libvulkan.so.1`.
No download is performed. The evidence records the three file hashes when
software Vulkan is selected. Driver settings apply only to the test process
and its children. The native K and Wasm replays require no graphics device.

## Reproduction

Scaffolding has 803 harness lines (check.sh, Python, JS, Rust
observers, benchmark and K test helpers) and 326 Rust adapter lines.
The vector transcript, vendor code, generated bindings and data files are
excluded from both counts. None of the scaffolding counts as ported code.

The joined implementation follows `modules` and uses reachable declarations
from unchanged vendor sources. Set RUST_TREE to the reference checkout and
use its pinned rustc. Supply LASER_COMMIT when the compiler has no adjacent
Git checkout or KPORT pin file. `./check.sh` verifies and builds native and
Wasm, compares fresh stock and adapter vectors, runs laser test and Node,
rejects the edits in oracle/mutations.tsv, then tests an isolated Cargo
overlay. The committed transcript is checked, never overwritten by default.

To repeat the independent scan for each file in `modules`, use
`kmutate FILE.lsrk --root . --run './check.sh replay'` in that environment.
Replay builds the K tests and committed transcript for Node without Cargo.
See oracle/km.tsv for scan results and research.md for follow-up tests.
