# Instanced foliage

| Rust | K | Owner |
|---|---|---|
| MAX_BLADE_COUNT | FL_MAX | K constant |
| FoliageField::from_lighting | fl_field | K constructs one field. The world owns its lifetime. |
| toward_sun, sun_illuminance, sun_colour, fill_toward, fill_illuminance, fill_colour, zenith, ambient, horizon, ground, wind, cloud_packed, road | fl_field words 0..51 | K normalizes the directions. The 3D API provides the cloud projection. |
| bounds_min_xz, bounds_max_xz, focus_xz, blade_count, seed, blade_height, blade_width, translucency, vortex_pull, vortex_xz, hero_extent_xz, exclude_yard, base_colour, tip_colour | fl_field words 52..79 | K sets defaults and preserves integer count and seed until encoding. |
| FoliageField::validate and encode | fl_validate, fl_encode | K checks road, counts, bounds and sizes and emits the 320 byte payload. |
| list, foliage_list | fl_register | K requests the look. Engine macros bind the Rust schema. |
| FoliageFieldProducer::new and seeded_excess_work | fl_new, fl_sync | K owns cascade admission and upload policy. Host holds opaque resource handles. |
| shader_source, Producer::register | fl_shader, fl_register | K orders shader parts and pipeline requests. Registrar owns GPU resources. |
| Producer::sync, until, report, draw | fl_sync, fl_until, fl_report, fl_draw | K controls retirement, replacement, payload reuse, deadlines, empty reports and pass selection. The renderer applies commands. |

Benchmark validation of a lit default field with changing counts.

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE set. Use `./check.sh bench` for alternating optimized pairs with matching outputs. Report raw wall time and process peak RSS without a parity claim. A trap discards unpublished work.
