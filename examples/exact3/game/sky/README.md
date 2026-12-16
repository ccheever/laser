# sky

Interface plan. See coverage.csv for verified subsets. The host owns the lifetime of borrowed storage and commits successful requests.

| Rust | K | State and publication |
|---|---|---|
| sky_list, vortex_list | sky_look | host registers look types |
| StormSky (all fields in payload order), from_lighting, validate | sky_light, sky_validate, sky_encode | caller holds 37 floats including two reserved lanes, K writes checked payload |
| VolumetricSky, Default, new | sky_initial | producer holds state between calls |
| Producer.register, sync, until, report, draw | sky_register, sky_sync, sky_until, sky_report, sky_draw | K chooses effects, host holds opaque owner and render handles |
| VolumetricVortex (origin_base_r, funnel_shape, sun_dir_density, sun_colour_silver, core_colour_dust_r, dust_colour_dust_h, wall_cloud, haze_colour_enable), Default | sky_vortex_default | eight caller-held vec4 values |
| VolumetricVortex.validate, Effect.parameters | sky_vortex_validate, sky_parameters | K refuses before publication |
| Effect.NAME, DEPTH, GLOBALS, TIME, STEPS, WGSL, FIELDS | sky_effect, shader assets | post consumes immutable descriptors |
| Data and components derives | host type bridge | core owns registration and codecs |

Run ./check.sh with the pinned environment and RUST_TREE pointing to the Exact3 checkout. Use ./check.sh bench for paired samples.
