# exact-game-terrain in Laser K

| Rust API | K interface | Ownership |
|---|---|---|
| RoadProfile, default, validate, packed | TrRoad, tr_default, tr_validate, tr_pack | Value owns road_half_width, verge_width, rut_offset, rut_width, rut_depth, hill_amp, hill_freq and road_curve |
| center_x, elevation, ROAD_PROFILE_WGSL | tr_center, tr_elevation, TR_ROAD | Pure queries and immutable shader bytes |
| TerrainPatch, from_lighting | tr_patch | Patch words hold toward_sun, sun_illuminance, sun_colour, fill_toward, fill_illuminance, fill_colour, zenith, horizon, ground, ambient, cloud_packed, road and road_colour, rut_colour, soil_colour, verge_colour |
| list, terrain_list | tr_register | Core supplies the component type registry |
| ProceduralTerrain, try_new, new, MAX_TERRAIN_VERTICES | tr_new, TR_MAX | Validated bounds and grid sizes determine exact loans for vertices, heights and indices |
| Producer.register, sync, until, report, draw | tr_register, tr_sync, tr_until, tr_report, tr_draw | Producer owns held look, payload and pipeline selections. Renderer owns opaque handles and applies requests |

Run `./check.sh` with LASER, LASER_LEAN_CHECK, RUST_TREE, CARGO_TARGET_DIR
and LASER_CACHE_DIR set. The test overlay uses exact-game-foliage.
Run `./check.sh bench` for six alternating optimized pairs measuring road elevation
with matching checksums and process peak RSS. Compare medians descriptively.
See coverage.csv for implementation status. A trap discards unpublished work.

tr_mesh and tr_encode fill caller loans. tr_shader joins the dependency
fragments with K's committed shader bytes. The adapter executes registration
requests, maps external IDs and retains the renderer's resource handles.
The component list macro is Rust type registration.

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

Scaffolding has 563 harness lines (check.sh, Python, JS, Rust
observers, benchmark and K test helpers) and 393 Rust adapter lines.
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
