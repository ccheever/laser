# exact-game-mesh-gen in Laser K

| Rust API | K interface | Ownership |
|---|---|---|
| linear_rgba | mg_rgba | Packed RGBA result |
| MeshBuilder, new, default | mg_init | One builder owns vertex and index cursors and first refusal. Caller lends backing words |
| add_shape, add_height_grid | mg_import, mg_shape, mg_grid | K appends transformed or painted vertices and rebased indices. 3D supplies heightfields. Caller supplies callbacks |
| add_box, add_oriented_box | mg_box | Builder appends six faces from local corners |
| add_gabled_roof, add_arched_roof | mg_gable, mg_arch | Builder owns cap and slope order |
| add_tapered_cylinder, add_sagging_wire | mg_cylinder, mg_wire | Builder owns ring frames and winding |
| add_foliage_cluster | mg_foliage | Local seeded generator, no persistent RNG |
| finish | mg_finish | Consumes builder. Publishes validated shape or first error and discards loans |

The test overlay uses exact-game-storm.
Run `./check.sh bench` for six alternating optimized pairs measuring oriented box
with matching checksums and process peak RSS. Compare medians descriptively.
See coverage.csv for implementation status. A trap discards unpublished work.

mg_plan requests exact detached tails. mg_emit writes them, advancing
both counts together. Short backing can retry. mg_finish validates the
published prefix and returns an error with the first offending ordinal.
The adapter supplies resizable storage, renders status messages and calls
the 3D heightfield dependency and user closures. Each loan can hold a
u32 count of words. mg_windows selects a series of loans for larger
meshes. mg_part, mg_total and mg_rebase validate and place imported
data. mg_header, mg_vertices and mg_face check the result across loans.
The builder retains the u32 vertex limit and the full index count.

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

The recorded run used Laser `9d7587d8ff26367b49c573e7b913cfbdd79e2d64`,
Exact3 `fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f` and
`rustc 1.100.1 (20ddd0171 2026-11-25)`.

Scaffolding has 1158 harness lines (check.sh, Python, JS, Rust
observers, benchmark and K test helpers) and 423 Rust adapter lines.
The vector transcript, vendor code, generated bindings and data files are
excluded from both counts. None of the scaffolding counts as ported code.

The joined implementation follows `modules` and uses reachable declarations
from unchanged vendor sources. Set LASER, LASER_LEAN_CHECK, K_PIN (or
LASER_PIN) and EXACT3_PIN from the pinned environment. Supply the reference
in RUST_TREE or EXACT3_BASE and select its Rust toolchain. The check uses
Cargo's reported library paths and runs Cargo offline with its lock file.
CARGO_TARGET_DIR and LASER_CACHE_DIR can point at existing build caches.
Without them the check uses fresh scratch directories.

`./check.sh` prints its scratch directory first. It writes evidence.json
there. `./check.sh bench` writes bench.csv there. Neither changes tracked
files. The full run verifies both targets, compares fresh stock and adapter
answers with oracle/vectors.txt, runs laser test and Node, checks the
faults in oracle/mutations.tsv and tests a temporary Cargo overlay.
A separate diagnostic build traces function entries in the generated C
during the replay. It observed all 55 local K implementation functions.
The Rust overlay uses the original uninstrumented library. The vector
observers separately record successful calls in scratch bindings. Every
entry listed in oracle/config.json must be reached. A second run per
entry returns a default before calling K. The check requires a changed
answer or a failed observer except for the documented neutral cases in
oracle/config.json. Substitution changed 10 of 13 outcomes.
See `adapter_controls` for these results and `result_faults` for separate
corruptions after a completed call. The check disables release LTO so
standalone Rust observers can link the Cargo libraries. Floating point
results compare NaNs by class and all other values by bits, including
signed zeros. Packed data keeps its original bytes.

`./check.sh k-only` verifies and builds both targets and runs the three
test arms and Wasm from committed K with no Rust tree or Cargo. To repeat
the fault scan on each file in `modules`, run
`kmutate FILE.lsrk --root . --run './check.sh replay' --timeout 300`.
Replay joins the K and committed answers in the current copy and runs
the Wasm tests in Node. See oracle/km.tsv for the individual outcomes.
