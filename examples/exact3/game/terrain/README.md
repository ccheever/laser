# exact-game-terrain in Laser K

| Rust API | K interface | Ownership |
|---|---|---|
| RoadProfile, default, validate, packed | TrRoad, tr_default, tr_validate, tr_pack | Value owns road_half_width, verge_width, rut_offset, rut_width, rut_depth, hill_amp, hill_freq and road_curve |
| center_x, elevation, ROAD_PROFILE_WGSL | tr_center, tr_elevation, TR_ROAD | Pure queries and immutable shader bytes |
| TerrainPatch, from_lighting | tr_patch | Patch words hold toward_sun, sun_illuminance, sun_colour, fill_toward, fill_illuminance, fill_colour, zenith, horizon, ground, ambient, cloud_packed, road and road_colour, rut_colour, soil_colour, verge_colour |
| list, terrain_list | tr_register | Core supplies the component type registry |
| ProceduralTerrain, try_new, new, MAX_TERRAIN_VERTICES | tr_new, TR_MAX | Validated bounds and grid sizes determine exact loans for vertices, heights and indices |
| Producer.register, sync, until, report, draw | tr_register, tr_sync, tr_until, tr_report, tr_draw | Producer owns held look, payload and pipeline selections. Renderer owns opaque handles and applies requests |

The test overlay uses exact-game-foliage.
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

The recorded run used Laser `9d7587d8ff26367b49c573e7b913cfbdd79e2d64`,
Exact3 `fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f` and
`rustc 1.100.1 (20ddd0171 2026-11-25)`.

Scaffolding has 1013 harness lines (check.sh, Python, JS, Rust
observers, benchmark and K test helpers) and 393 Rust adapter lines.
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
during the replay. It observed all 23 local K implementation functions.
The Rust overlay uses the original uninstrumented library. The vector
observers separately record successful calls in scratch bindings. Every
entry listed in oracle/config.json must be reached. A second run per
entry returns a default before calling K. The check requires a changed
answer or a failed observer except for the documented neutral cases in
oracle/config.json. Substitution changed 14 of 15 outcomes.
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
