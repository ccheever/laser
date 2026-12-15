# caltrain/data in Laser K

Target interface at the Exact3 pin. See coverage.csv for what is implemented and verified.

| Rust surface | K counterpart and owner |
|---|---|
| Station (id, name, zone, lat, lon, offset_min), STATIONS | ct_station and immutable string table |
| DAY_START_MS, DEFAULT_LOCATION | CT_DAY_START and station 6 coordinates |
| distance_m | ct_distance, synchronous scalar result |
| Caltrain, Default, DataSource::app_id, canvas_surfaces, draw_2d, query | stateless ct_query and ct_draw own validation, sorting, schedule, widget, metadata and reply publication |
| map::train_progress, draw | ct_progress and ct_draw issue ordered commands to the caller's canvas |

Calls borrow inputs synchronously. A caller lends storage, publishes only successful
output and discards unpublished work on a trap. The host owns OS handles and closes them.
Indices are u32 and portable byte totals are u64.

Set RUST_TREE to the pinned workspace and supply LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR and CARGO_TARGET_DIR. Run ./check.sh for evidence or
./check.sh bench for raw paired samples.
The Rust oracle and benchmark contain 237 lines. The adapter including constant declarations contains 276 lines. The check recompiles the original caltrain app and its tests against the K-backed library.
