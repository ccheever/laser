# Sky

The renderer owns the handles and borrows K's command results. The adapter
keeps an owner token and the low byte of the previous command word. K decides
which payload, replacement, removal and draw operations follow.

| Rust surface | K counterpart | Remaining owner |
|---|---|---|
| lib.rs exports, sky_list, vortex_list | Fixed source order in order | Rust types and components macros |
| StormSky, from_lighting, validate, encode | sky_light, sky_validate, sky_encode | Caller lends 37 floats in shader order including two reserved lanes. K emits the 256-byte payload |
| VolumetricSky, Default, new | Zero initial state | Host holds owner, pipeline, triangle and payload handles |
| Producer.register | sky_shader, sky_register | K assembles shader text, version and vertices. Registrar binds typed resources |
| Producer.sync, until, report, draw | sky_sync, sky_until, sky_draw | Renderer executes commands, report has no body |
| VolumetricVortex and Default | sky_vortex_default | Eight vec4 rows in field order from origin_base_r to haze_colour_enable |
| VolumetricVortex.validate, Effect.parameters | sky_vortex_validate, sky_parameters | K refuses before publication. Post consumes the rows |
| Effect.NAME, DEPTH, GLOBALS, TIME, STEPS, WGSL, FIELDS | sky_effect, sky_label, sky_pass, sky_read and verbatim vortex.wgsl | The bridge materializes the Rust constants and binds opaque and interpolating enum variants |
| Data and components derives | No K registry | Core owns type registration and codecs |

## Reproduction

Source the lane environment and export RUST_TREE pointing to the pinned
Exact3 checkout. Run ./check.sh to rebuild and write evidence.json.
./check.sh test replays the library suite without Rust. ./check.sh bench
prints seven paired samples. The build uses the environment's pinned
compiler and offline locked Cargo. Intermediates stay in the target tree.

Scaffolding counts are physical lines. The oracle and benchmark use 318
Rust lines and 191 Python and JavaScript lines. The adapter uses 203
Python lines including the staged Rust replacements, and 61 Rust lines
in the constant emitter and bypass probe. The original tests, staged copies, generated bindings
and vendored code are excluded. None of the scaffolding counts as K.
