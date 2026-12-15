# exact-game-3d in Laser K

This is an experimental, split port. The interface below includes planned
operations. [PLAN.md](PLAN.md) defines publication and release, and
[GROUPS.tsv](GROUPS.tsv) assigns the whole crate. Root [coverage.csv](coverage.csv)
claims only the lead's six values files. The other groups own their own rows.
The original Rust crate is the reference and remains shipping code.

## Public interface

Each Rust type T maps to G3T in [types.lsrk](types.lsrk). The table gives
the K function prefix followed by the Rust method suffixes, unchanged,
including methods on specialized Solids and ModelAssets. Free functions
take g3_ and constants take G3_. Reexports use the exported name. Fields
follow Rust declaration order, with array components flattened, optional
fields selected by mask or presence, nested rows addressed by typed index
and sums represented by tag and payload. Copy and Clone of values copy
words. Session clones retain the owner's generation until final release.
Default uses new where Rust does and otherwise the declared default variant
or field values. Debug and equality inspect logical fields. No Rust layout,
padding, pointers or TypeId values cross the boundary.

| Rust public item and members | K counterpart | Owner and result |
|---|---|---|
| ShapeId, MaterialId | G3ShapeId, G3MaterialId | Producer-local indices |
| AlphaMode (Opaque, CutOut, Blended), ShadowQuality (Standard, High) | G3AlphaMode, G3ShadowQuality | Material and shadow configuration tags |
| Material (new, metallic, roughness, emissive, alpha, double_sided, casts, receives, grid, clearcoat, rim, sway, opacity, surface_fx, pattern, translucency) | g3_material_* | Caller builds a value, producer validates and stores it |
| Override (default, apply, Data), FINISHES | g3_override_*, g3_finish, G3_FINISHES | Copy-on-apply fields, immutable names and overrides, game data codec |
| Solid (new, base, emissive) | g3_solid_* | Scope owns the shape, material and override look |
| Sun (new, colour, shadows), Fill (new, colour), Fog | g3_sun_*, g3_fill_*, G3Fog | World look values |
| Environment (day, golden_hour, overcast, twilight, night) | g3_environment_* | World owns the sky and fog |
| Shadows (new, default, cascades, size, distance, quality, filter_radius) | g3_shadows_* | Producer configuration |
| list | g3_list | Core registration of Solid, Sun, Fill, Environment, ModelLook |
| Vertex (new, colour), Shape (cuboid, plane, sphere, cylinder, capsule, cone, ring, torus) | g3_vertex_*, g3_shape_* | Geometry builder owns vertex and index storage until transfer |
| Shape (beveled_cuboid, wedge, gable_roof, arch, extrude_polygon, lathe, heightfield, try_heightfield_bounds, grass_tuft, boulder, canopy, ribbon), MAX_HEIGHTFIELD_VERTICES | g3_shape_*, G3_MAX_HEIGHTFIELD_VERTICES | Geometry builder owns checked procedural meshes |
| Lighting (day, golden_hour, overcast, twilight, night, shadows, present, present_with_atmosphere) | g3_lighting_* | Preset value, publishes global looks in order |
| Atmosphere, effects_list, SurfacePattern, SurfaceEffect, GrowTrack (new, end_tick) | G3Atmosphere, g3_effects_list, G3SurfacePattern, G3SurfaceEffect, g3_grow_track_* | Effects own atmosphere slot, animation flags and deadlines |
| CloudShadow (packed), SceneLighting, cloud_shadow_list, CLOUD_SHADOW_WGSL | g3_cloud_shadow_packed, G3SceneLighting, g3_cloud_shadow_list, G3_CLOUD_SHADOW_WGSL | Cloud hook owns world row and shader |
| BouncePatch, DiffuseBounce, bounce_list | G3BouncePatch, G3DiffuseBounce, g3_bounce_list | Bounce hook owns four patches and one payload |
| EnvironmentMap (from_bytes) | g3_environment_map_from_bytes | IBL owns admitted pixels and coefficients |
| Glow (new), glow_list, glow_words, glow_drawn | g3_glow_new, g3_glow_list, g3_glow_words, g3_glow_drawn | Glow owner retains per-scope tracks and encodes their endpoints |
| Emitter3D (burst, stream, life, spawn, velocity, accel, drag, turbulence, colour, size, stretch, shape, blend, world_space, tick_hz), SpawnShape, ParticleShape, ParticleBlend | g3_emitter_3d_*, G3SpawnShape, G3ParticleShape, G3ParticleBlend | Scope owns emitter values |
| Particles3D (new, Producer register, until, forget_view, sync, draw, report), particles_list | g3_particles_3d_*, g3_particles_list | Particle owner retains live emitters, counts, geometry and pipelines |
| Lamp, Spot (both new and illuminance), lamp_list | g3_lamp_*, g3_spot_*, g3_lamp_list | Scope owns input, lamps own posed rows and view grids |
| ClusterWork, ClusterFault | G3ClusterWork, G3ClusterFault | Grid counters and development seed |
| LampShadow, LocalShadows (new, default, atlas_size, tile_size, max_tiles, bias, normal_bias), local_shadow_list, MAX_SPOT_OUTER | G3LampShadow, g3_local_shadows_*, g3_local_shadow_list, G3_MAX_SPOT_OUTER | Atlas owner allocates view tiles and dirty bytes |
| LocalShadowWork, LocalShadowFault | G3LocalShadowWork, G3LocalShadowFault | Atlas accounting and seed |
| shadow_receiver_wgsl, SHADOW_PASSES | g3_shadow_receiver_wgsl, G3_SHADOW_PASSES | Cascade owner produces shader and pass names |
| shadow_quality module and reexports (cascade_room, check_cascade_room_invariant, ShadowQualityFault) | g3_cascade_room, g3_check_cascade_room_invariant, G3ShadowQualityFault | Cascade fit and development seed |
| DEFAULT_HIGH_FILTER_RADIUS, HIGH_CASCADE_BLEND_FRAC, MAX_FILTER_RADIUS, MIN_FILTER_RADIUS, SHADOW_HIGH_CORE_WGSL | G3_DEFAULT_HIGH_FILTER_RADIUS, G3_HIGH_CASCADE_BLEND_FRAC, G3_MAX_FILTER_RADIUS, G3_MIN_FILTER_RADIUS, G3_SHADOW_HIGH_CORE_WGSL | Directional filtering constants and shader |
| ModelLook (of, material, base, emissive, metallic, roughness, stand_in, grow, sway, surface_fx, opacity, clearcoat, rim, distance_range, translucency, all_materials, cast_shadows) | g3_model_look_* | Scope owns instance factors, fallback and compact effects |
| ModelAssets (new, with_capabilities, work, ready, group, socket), Animated | g3_model_assets_*, G3Animated | Asset session owns catalogue, geometry, pools and residency |
| ModelArrival (bound, inject, wanted, written, record, step), ArrivalFault | g3_model_arrival_*, G3ArrivalFault | Arrival retains assets and pending bytes until completion or cancellation |
| Animate (From<&FrameClips>), animation_list, AnimationState (assets, node, work, socket_retained, clear_work), AnimationWork | G3Animate, g3_animation_list, g3_animation_state_*, G3AnimationWork | Palette owner retains clips, instance slots, sampled matrices and counters |
| AtJoint (new, offset, in_view), socket_list | g3_at_joint_*, g3_socket_list | Socket owner retains host edges, names, revisions and view rows |
| Solids (new, default, shape, material, inject, fitted, kept, visits), SolidsFault, MODEL_PARTS, RESERVED_PARTS | g3_solids_*, G3SolidsFault, G3_MODEL_PARTS, G3_RESERVED_PARTS | Producer owns registrations, payloads, counters and part allocation |
| Solids (shadows, inject_shadow_quality, panes, glows, effects, no_sky, diffuse_bounce, cloud_shadow, translucency, dither_discard, ibl, mip_lod_bias, anisotropy, cull, cull_cell) | g3_solids_* | Unregistered producer installs feature state |
| Solids (models, animated_models, socket_models, lamps, socket_lamps, cluster_work, clear_cluster_work, cluster_seed, local_shadows, local_shadow_work, local_shadow_seed) | g3_solids_* | Producer owns feature handles and lends access to their counters |
| Solids Producer (register, until, fit, frame, forget_view, sync, draw, report, layer) | g3_solids_* | Producer publishes render-core edits and batches and retires view loans |

## Running

Source the supplied environment and set RUST_TREE to the disposable Exact3
tree. Run `./check.sh` from this directory for evidence and `./check.sh bench`
for matched timings. The compiler, Lean checker, caches, Cargo target and
pins come from the environment. Scaffolding at interface freeze is zero
oracle lines and zero adapter lines.
