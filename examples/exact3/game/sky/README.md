# Sky

The renderer owns the handles and borrows K's command results. The adapter
keeps an owner token and the generated SkyState. K decides
which payload, replacement, removal and draw operations follow.

| Rust surface | K counterpart | Remaining owner |
|---|---|---|
| lib.rs exports, sky_list, vortex_list | Fixed source order in order | Rust types and components macros |
| StormSky, from_lighting, validate, encode | sky_light, sky_validate, sky_error, sky_pack | Caller lends 37 floats in shader order including two reserved lanes. K emits the 256-byte payload |
| VolumetricSky, Default, new | Zero initial state | Host holds owner, pipeline, triangle and payload handles |
| Producer.register | sky_shader, sky_register | K assembles shader text, version and vertices. Registrar binds typed resources |
| Producer.sync, until, report, draw | sky_change, sky_until, sky_draw | Renderer executes commands, report has no body |
| VolumetricVortex and Default | sky_vortex_default | Eight vec4 rows in field order from origin_base_r to haze_colour_enable |
| VolumetricVortex.validate, Effect.parameters | sky_vortex_validate, effect_refusal, effect_rows | K refuses before publication. Post consumes the rows |
| Effect.NAME, DEPTH, GLOBALS, TIME, STEPS, WGSL, FIELDS | sky_effect, sky_label, sky_pass, sky_read and verbatim vortex.wgsl | The bridge materializes the Rust constants and binds opaque and interpolating enum variants |
| Data and components derives | No K registry | Core owns type registration and codecs |

## Reproduction

Source the lane environment and export RUST_TREE pointing to the pinned
Exact3 checkout. Run ./check.sh to rebuild and write evidence.json.
./check.sh test replays the library suite without Rust. ./check.sh bench
prints seven paired samples. The build uses the environment's pinned
compiler and offline locked Cargo. Intermediates stay in the target tree.

## Adapter audit

The harness contains 452 Rust lines and 368 Python and JavaScript lines.
The adapter contains 61 Rust lines and 301 Python lines, including staged
Rust snippets. Counts exclude generated bindings and staged copies.

The check recompiles every entry with the original Rust answer using
rustc metadata builds. It compares each staged body and its K calls
against oracle/adapter/inventory.json. It separately checks a discarded
result edit against the same source gate and runs one linked bypass.
Evidence lists the methods and the number rejected. The gate detects
changes to the reviewed bodies. A matching digest alone cannot show a
method was exercised on every path.
