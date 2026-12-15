# exact-game-3d in Laser K

This is an experimental, split port. The table below maps the Rust interface to K. [PLAN.md](PLAN.md) defines publication and release, and
[GROUPS.tsv](GROUPS.tsv) assigns the whole crate. Root [coverage.csv](coverage.csv)
lists six values files. The lead also owns [sun](sun/README.md), with its
own [seven rows](sun/coverage.csv), and the [clusters group](clusters/README.md)
with [22 rows](clusters/coverage.csv). The lead also owns [effects](effects/README.md)
with [six rows](effects/coverage.csv), and [geometry](geometry/README.md)
with [seven rows](geometry/coverage.csv). [Visibility](visibility/README.md)
adds [nine rows](visibility/coverage.csv) and [models](models/README.md) adds
[sixteen rows](models/coverage.csv). The [animation group](animation/README.md) owns another
[sixteen rows](animation/coverage.csv). [Sockets](sockets/README.md) covers
[twelve paths](sockets/coverage.csv). [Maps](maps/README.md) covers
[twelve more](maps/coverage.csv). [Sky](sky/README.md) owns [seven files](sky/coverage.csv).
[Atlas](atlas/README.md) covers [two paths](atlas/coverage.csv).
[Producer](producer/README.md) has [20 paths](producer/coverage.csv). Every path has one writer.
The original Rust crate is the reference and remains shipping code.

## Results and limits

[The report](REPORT.md) and [combined evidence](evidence.json) cover
all thirteen groups. Of 142 Rust paths, 140 have integrated evidence,
including all 41 source files and eight examples. The implementation
has 9,603 K lines across 77 implementation files and the shared
schema. The 336 vendor files, generated bindings and scaffolding have
separate counts.

Of 93 Rust test paths, 90 are replayed and one has partial coverage.
The unmodified paused-owner assertion fails on both trees. The two
registration files are blocked by the installed Bun version. See
[the diagnostics](BLOCKERS.md) and [the unfiltered development run](oracle/development.json).
No compiler or shipping Rust changes are required to inspect the port.

## Current scope

Values and sun cover six Rust sources (1,355 lines) and seven unchanged
Rust tests (1,608 lines). Local lights add the point and spot illuminance
methods, projection and a retained grid. The grid records membership
changes and issues ordered uploads. Its disposable adapter retains
opaque buffers of K's requested sizes. K also owns lamp
registration, sorted rows, cache relocation, pose interpolation, socket
and shadow placement, view lifetime, work totals and local shader edits.
The adapter transports the renderer's socket matrices, pose caches,
buffers and typed callbacks. K generates primitive, architectural and
organic meshes from validated dimensions, profiles or sample callbacks.
K also selects culling bounds and pane pipelines and packs model override rows.
The model port includes catalogue checks, pool assignment, arrival,
rigid part and stand-in updates, bounds, sockets and browser framing.
The animation port checks bake layouts, pairs clocks, samples clips,
composes poses, prepares weights and packs dirty ranges. The animation
adapter lends owner and view storage and calls the typed
renderer. Socket ownership includes host lookup, retained endpoints,
dirty rows, light transforms, shader assembly and three-frame export.
Maps selects model geometry, pipeline registration, texture arrays,
winding and owner ranges, then projects a box or delegates to motion.
Lighting owns diffuse patch admission, cloud movement, EIBL parsing
and all five presets. K ranks local lights and writes per-view shadow tiles.
The [producer](producer/README.md) admits shapes and materials, selects
pipelines, owns the fit cache, manages shared and private payloads and
orders updates. It publishes index ranges, shader changes, layer loans
and frame pages. The original renderer, device and scene owners run
in the mixed integration workspace.

The directional shadow port fits up to three cascades, emits depth and
sampling commands, builds WGSL and checks the filter guard. Rust forwards
the ordered commands to the renderer. The producer stores fits in K-managed rows keyed by view. The [sun interface](sun/README.md) defines buffer lengths,
flags and ownership. Real fit inputs collected during unmodified tests
are replayed through the original Rust implementation for comparison.

K constructs materials and looks by value, validates light and surface
inputs, applies overrides, packs material words, writes shader text,
declares the five ordered looks, and owns the name, type, tag, width
and optionality of each Override field. The immutable finishes, schema
and component IDs live in K. Callers own returned values and lend bounded
output storage. None of these operations keeps pointers or owns a heap.
A completed shader returns the full byte count even when only a prefix
fits. Invalid UTF-8 returns u64 maximum before a write. A bad wire flag or
short field leaves decoded storage untouched and reports consumed bytes.
A short encoding destination receives no bytes. All float words are
compared exactly, including signed zeros. The game-data wire writer
canonicalizes NaNs by specification. Payload copies preserve NaN bits.

The typed adapter converts records, panic messages, trait types and
compile-time constants. K selects the reserved part numbers and counts
visits and fits. It writes the retained mesh buffers and material rows. It removes the original components macro and
Override Data derive. Core still supplies its generic registration carriers.
The game-data provider handles evolved saves with its own Cursor, Slot
and step operations using K's declared schema. Its implementation remains
Rust in this mixed build. The plain codec runs K for encode, decode and
skip. The Rust fixture and shader macro require compile-time constants.
A build helper runs K on all shader sources and the original fixture.
An independent native comparison drives the same K exports at runtime,
including short buffers, baked selection and untouched tails.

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
| Environment (day, golden_hour, overcast, twilight, night) | g3_environment_day, g3_lighting_preset | World owns the sky and fog |
| Shadows (new, default, cascades, size, distance, quality, filter_radius) | g3_shadows_*, g3_shadow_quality_default | Producer configuration |
| list | g3_list | Core registration of Solid, Sun, Fill, Environment, ModelLook |
| Vertex (new, colour), Shape (cuboid, plane, sphere, cylinder, capsule, cone, ring, torus) | g3_vertex_*, g3_shape_* | Geometry builder owns vertex and index storage until transfer |
| Shape (beveled_cuboid, wedge, gable_roof, arch, extrude_polygon, lathe, heightfield, try_heightfield_bounds, grass_tuft, boulder, canopy, ribbon), MAX_HEIGHTFIELD_VERTICES | g3_shape_*, G3_MAX_HEIGHTFIELD_VERTICES | Geometry builder owns checked procedural meshes |
| Lighting (day, golden_hour, overcast, twilight, night, shadows, present, present_with_atmosphere) | g3_lighting_* | Preset value, publishes global looks in order |
| Atmosphere, effects_list, SurfacePattern, SurfaceEffect, GrowTrack (new, end_tick) | G3Atmosphere, g3_effects_list, G3SurfacePattern, G3SurfaceEffect, g3_grow_track_* | Effects own atmosphere slot, animation flags and deadlines |
| CloudShadow (packed), SceneLighting, cloud_shadow_list, CLOUD_SHADOW_WGSL | g3_cloud_shadow_packed, G3SceneLighting, g3_cloud_list, G3_CLOUD_SHADOW_WGSL | Cloud hook owns world row and shader |
| BouncePatch, DiffuseBounce, bounce_list | G3BouncePatch, G3DiffuseBounce, g3_bounce_list | Bounce hook owns four patches and one payload |
| EnvironmentMap (from_bytes) | g3_environment_map_from_bytes | IBL owns admitted pixels and coefficients |
| Glow (new), glow_list, glow_words, glow_drawn | g3_glow_new, g3_glow_list, g3_glow_words, g3_glow_drawn | Glow owner retains per-scope tracks and encodes their endpoints |
| Emitter3D (burst, stream, life, spawn, velocity, accel, drag, turbulence, colour, size, stretch, shape, blend, world_space, tick_hz), SpawnShape, ParticleShape, ParticleBlend | g3_emitter_3d_*, G3SpawnShape, G3ParticleShape, G3ParticleBlend | Scope owns emitter values |
| Particles3D (new, Producer register, until, forget_view, sync, draw, report), particles_list | g3_particles_3d_*, g3_particles_list | Particle owner retains live emitters, counts, geometry and pipelines |
| Lamp, Spot (both new and illuminance), lamp_list | g3_lamp_*, g3_spot_*, g3_lamp_list | Scope owns input, lamps own posed rows and view grids |
| clusters_wasm::lit3d_frames, cluster_cpu | g3_room_stream, g3_room_frame, g3_room_begin, g3_room_complete | K orders the requests, writes the frame stream and owns the CPU loop. The room lends typed frames |
| ClusterWork, ClusterFault | G3ClusterWork, G3ClusterFault | Grid counters and development seed |
| LampShadow, LocalShadows (new, default, atlas_size, tile_size, max_tiles, bias, normal_bias), local_shadow_list, MAX_SPOT_OUTER | G3LampShadow, g3_atlas_config, g3_atlas_set, g3_local_shadows_fit, g3_local_shadow_list, G3_MAX_SPOT_OUTER | Atlas owner allocates view tiles and dirty bytes |
| LocalShadowWork, LocalShadowFault | G3LocalShadowWork, G3LocalShadowFault | Atlas accounting and seed |
| shadow_receiver_wgsl, SHADOW_PASSES | g3_shadow_receiver_wgsl, g3_sun_pass | Cascade owner produces shader and pass names |
| shadow_quality module and reexports (cascade_room, check_cascade_room_invariant, ShadowQualityFault) | g3_cascade_room, g3_cascade_slack, G3ShadowQualityFault | Cascade fit and development seed |
| DEFAULT_HIGH_FILTER_RADIUS, HIGH_CASCADE_BLEND_FRAC, MAX_FILTER_RADIUS, MIN_FILTER_RADIUS, SHADOW_HIGH_CORE_WGSL | g3_sun_constant (indices 0, 3, 2, 1), g3_sun_core | Directional filtering constants and shader |
| ModelLook (of, material, base, emissive, metallic, roughness, stand_in, grow, sway, surface_fx, opacity, clearcoat, rim, distance_range, translucency, all_materials, cast_shadows) | g3_model_look_* | Scope owns instance factors, fallback and compact effects |
| ModelAssets (new, with_capabilities, work, ready, group, socket), Animated | g3_model_assets_*, G3Animated | Asset session owns catalogue, geometry, pools and residency |
| ModelArrival (bound, inject, wanted, written, record, step), ArrivalFault | g3_model_arrival_*, G3ArrivalFault | Arrival retains assets and pending bytes until completion or cancellation |
| Animate (From<&FrameClips>), animation_list, AnimationState (assets, node, work, socket_retained, clear_work), AnimationWork | G3Animate, g3_animation_list, g3_animation_state_*, G3AnimationWork | Palette owner retains clips, instance slots, sampled matrices and counters |
| AtJoint (new, offset, in_view), socket_list | g3_at_joint_*, g3_socket_list | Socket owner retains host edges, names, revisions and view rows |
| Solids (new, default, shape, material, inject, fitted, kept, visits), SolidsFault, MODEL_PARTS, RESERVED_PARTS | g3_solids_*, G3SolidsFault, G3_MODEL_PARTS, g3_solids_part | Producer owns registrations, payloads, counters and part allocation |
| Solids (shadows, inject_shadow_quality, panes, glows, effects, no_sky, diffuse_bounce, cloud_shadow, translucency, dither_discard, ibl, mip_lod_bias, anisotropy, cull, cull_cell) | g3_solids_* | Unregistered producer installs feature state |
| Solids (models, animated_models, socket_models, lamps, socket_lamps, cluster_work, clear_cluster_work, cluster_seed, local_shadows, local_shadow_work, local_shadow_seed) | g3_solids_* | Producer owns feature handles and lends access to their counters |
| lit3d_wasm::lit3d_frames | g3_solids_page, g3_map_frame | K writes each encoded frame and its enclosing length prefix before the caller publishes the page |
| Solids Producer (register, until, fit, frame, forget_view, sync, draw, report, layer) | g3_solids_register, g3_solids_until, g3_solids_frame, g3_solids_sync, g3_solids_draw, g3_solids_report, g3_solids_layer | Producer publishes render-core edits and batches and retires view loans |

## Running

Source the supplied environment and set RUST_TREE to the disposable
Exact3 root. Use the pinned compiler, Lean checker, Rust toolchain,
Node and an offline Cargo cache. Point CARGO_TARGET_DIR and LASER_CACHE_DIR
at scratch. On Darwin with the SDK 27 linker failure, check.sh discovers
the installed SDK 26 unless the caller already supplied SDKROOT.

| Command | Work |
|---|---|
| `./check.sh` | Run landed checks, audit ledgers and the frozen layout, regenerate stock answers in scratch, compare committed vectors, verify and test K, refuse mutations, run the renderer and dependent overlays and write evidence.json only on success |
| `./check.sh build` | Build and verify native and Wasm from K and vendor alone, exercise the cross-file graph |
| `./check.sh replay` | Run the Wasm replay on committed vectors, used by kmutate |
| `./check.sh harvest` | Deliberately refresh vectors from stock Rust and rerun the differential |
| `./check.sh integrate` | Run just the build and disposable integration |
| `./check.sh bench` | Print 11 raw timing pairs, peak RSS and summary for lit.wgsl |
| `./geometry/check.sh` | Compare vertex words, bounds, winding, sampled heights and ordered geometry |
| `./visibility/check.sh` | Compare culling and placement decisions, pane pipelines and both shader variants |
| `./models/check.sh` | Check model effects, catalogue admission, texture pools, uploads, rigid sync and browser encoding |
| `./animation/check.sh` | Replay clock intervals, slot revisions, weights, palette ranges and crowd work |
| `./sockets/check.sh` | Compare host admission, paired poses, joint transforms, placement and vertex expansion |
| `./producer/check.sh` | Check admission, fits, light bytes, diagnostic edits, scheduling, draw ranges, page framing and lighting inputs |
| `./atlas/check.sh` | Check local light selection, tile matrices, receiver text and per-view uploads |
| `./sky/check.sh` | Check diffuse bounce, cloud motion, EIBL files, presets and shader assembly |
| `./maps/check.sh` | Compare material shaders, registration, draw commands and projected bounds |
| `./geometry/check.sh bench` | Time and measure memory for 96 boulders at three subdivision levels |
| `./clusters/check.sh` | Compare light samples, projection, membership, ranking, writes and per-view callbacks |
| `./effects/check.sh` | Compare glow owners, timelines, atmosphere values, shader edits, particle payloads and render requests |
| `./clusters/check.sh bench` | Measure the pinned 141 point and spot cases repeated 1,024 times |
| `./sun/check.sh` | Run the standalone directional shader, registration and camera differential |
| `./sun/check.sh bench` | Measure shifted perspective fitting at three cascades |

Each group gate runs in a disposable copy of the crate. The aggregate
requires a fresh receipt and records its checksum without updating
another writer's checkout. The harness prints its scratch directory. The log number is the zero-based
command index in [evidence.json](evidence.json). The overlay adds a local
FFI dependency and a lock entry to a disposable copy. The release run
includes all tests for 3D, sky, terrain and foliage
with two test threads. The additional development run selects the five
sun modules, the cluster cases, glow, surfaces, particles, geometry,
visibility, model assets, animation, sockets, material maps, sky lighting,
local shadows and the producer. It feeds observed light rows,
cameras and exact GPU submissions into a second process that runs the
unchanged private Rust grid and compares every write. The combined evidence
records each successful K entry seen on their test threads. A second
executable injects a single early return in each lead binding. The
unchanged executable must pass and each injected one must fail a
comparison with Rust. Seeded native checks also generate one million
inputs per text reader, per wire read mode and for development edits.
The auxiliary wire example is added
only after the unchanged tests finish. See [research.md](research.md)
for measurement limits and [BLOCKERS.md](BLOCKERS.md) for the registration and paused-owner failures. Both are also checked
in the adapter workspace. The gate records those failures separately
from passing tests.

The default gate tests up to ten faults per compiler invocation. The original
suite runs unchanged. The extra tests clone the edited function and
each of its callers under distinct names, with one edit per copy.
Each edit has its own test that fails if every affected comparison
still passes. The receipt lists the affected tests for each fault.
Use `G3_BATCHED_FAULTS=0 ./check.sh` for a separate compiler invocation per mutation.

## Scaffolding

The shared schema has 705 lines. The values implementation has 586
and the sun implementation has 348. Local lights currently add 1,148.
Effects currently add 922.
Geometry currently adds 1,423.
Visibility currently adds 101.
Models currently adds 884.
Animation currently adds 846.
Sockets currently adds 398.
Maps currently adds 385.
Sky currently adds 525.
Atlas currently adds 389.
Producer currently adds 943.
The root, sun, cluster, effects, geometry, visibility, models, animation, sockets, maps, sky, atlas and producer oracles outside the adapters contain 8,284
Rust, 3,317 Python, 5,900 K and 126 JavaScript lines. The adapters contain
7,062 Rust and 1,573 Python lines including templates and observers.
The thirteen shell drivers have 101 lines. Scaffolding,
generated bindings, data and unchanged provider copies are excluded
from ported totals.
