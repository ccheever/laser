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
The component list macro is Rust type registration. An unavailable WGPU
adapter causes check.sh to exit nonzero after recording evidence.
