# Game post

The interface below separates K behavior from the remaining Rust bridge. See coverage.csv for the
evidence actually obtained. The prefix for K functions is gp_. Effect values
use declaration order and raw u32 lanes (binary32 bits, integers, or packed
little-endian RGBA). Static strings are borrowed UTF-8.

| Rust surface | K counterpart and ownership |
| --- | --- |
| ParameterKind (Blend, Step), SnippetField (name, blend) | gp_field metadata, borrowed by render-core |
| Parameters::default, f32, vec3, colour, step, vec4 | gp_parameter and gp_append write four lanes per field, gp_pack uses rc_snippet_pack for the two generations and step mask |
| Effect (NAME, DEPTH, SCENE_COVERAGE, GLOBALS, TIME, STEPS, WGSL, FIELDS, parameters) | gp_effect, gp_field, GP_*_SOURCE, gp_encode and gp_parameter. The game supplies custom look data and shader definitions |
| ViewPost::post | GP_CHANNEL names the channel. Rust requests ordered publication from ViewTick |
| EffectStep (fragment, reads, target, level, filtered, blend), EffectSteps (single, vertex, steps) | gp_step describes immutable variants, gp_validate, gp_variant and gp_expand plan registration and passes |
| Vignette (strength, radius, softness, colour), list, default, subtle, cinematic | gp_values effect 0 |
| Grade (exposure, contrast, saturation, lift, gain), grade_list, default, exposed, daylight, golden_hour, twilight, night | gp_values effect 1 |
| ToneCurve (None, Reinhard, Filmic), default, map | gp_tone with discriminants 0, 1, 2 |
| ToneMap (curve), tone_map_list, default, filmic, reinhard | gp_values effect 2 |
| Outline (width, colour, threshold), outline_list, default | gp_values effect 3 |
| AerialPerspective (sun_dir_mie_g, sun_colour_strength, haze_colour_density, shadow_haze_falloff, height_range, shafts, shaft_samples), aerial_list, default | gp_values effect 4 |
| AgX (exposure, contrast, saturation), agx_list, default, punchy, map_rgb | gp_values effect 5, gp_agx |
| AmbientOcclusion (intensity, radius, bias, samples), ao_list, default, low, medium, high | gp_values effect 6 |
| Bloom (threshold, intensity, radius), bloom_list, default, subtle, lanterns | gp_values effect 7 |
| ContactShadows (sun_direction, max_distance, thickness, strength, fade_start, fade_end, steps), contact_shadows_list, default, sun, max_distance, thickness, strength, fade, steps | gp_values effect 8, gp_contact edits owned lanes |
| LookPreset (ao, contact_shadows, grade, bloom, tone_map, vignette), daylight, golden_hour, twilight, night, ao, without_ao, contact_shadows, without_contact_shadows, bloom, without_bloom, without_vignette, apply_builtins, apply | gp_preset, gp_edit, gp_apply own optional membership, values and emission order |
| PostSeed (TransfersDropped, NarrowTargets, Unscoped, DepthRequirementIgnored, ProducerChoosesDepth, PayloadFreeSkipped, PayloadCopied, TimeDeadlineDropped, SingleFallbackDropsDepth), Post::seeded | Rust selects debug seeds and supplies flags to gp_register, gp_draw, gp_depth, gp_until, gp_schedule and gp_change |
| Post::new, default, builtins, lit, effect, declare, registered, post! | GpStore.declare retains effect descriptors. GpStore.mode selects the producer type and time registration. Rust binds the open Effect trait, component types and renderer handles. |
| Post Producer::into_boxed, step_pipelines, register, scene, sync, schedule, draw, view_moving, until, forget_view, report | GpStore owns views, sorted active packets, transition and transfer flags, automatic tone, deadlines, depth, coverage, schedule keys and retirement. gp_register, gp_stage, gp_baked_numbered, gp_schedule, gp_pass and gp_draw plan host operations. rc_scope owns token storage. gp_blend preserves NaN payloads for reports. Rust issues renderer calls and holds opaque resources. |
| scene_scale_list, scene_scale, ScaledScene::default, Producer::register, sync, schedule, draw, forget_view, report | gp_scale, gp_scale_order, gp_scaled and GpStore.set_scale, scale_pass and forget_scale own validation, sizes and view cache. Rust publishes passes, registers geometry, draws and reports |
| lit_wasm::lit_frames | gp_frames length framing, fixture and device encoder external |

The Rust component list and Data derives bridge game-core type registration.
The game owns input values. No shader or parameter reference should outlive
its owner. A forgotten post view drains payloads on its next sync.

## Running

Export LASER, LASER_LEAN_CHECK, K_PIN, EXACT3_PIN, RUST_TREE,
LASER_CACHE_DIR and CARGO_TARGET_DIR. Use the reference Rust toolchain
and the workspace Bun on PATH or set BUN to its executable. The full
run uses Python 3, Node, rustc and offline Cargo. It emits its scratch
directory first. Reports there are evidence.json and cases.json. The
tracked copies are snapshots taken after a successful archived run.

* `./check.sh build` needs no Exact3 tree. It compiles the portable K,
  the owner and the stage module, including the native owner smoke test.
* `./check.sh differential` also runs the Rust and K comparisons, seeded
  faults and record checks. `./check.sh` adds integration with exact-game-sky.
* `./check.sh bench` reports alternating paired Filmic samples.

Use `python3 oracle/audit/sweep.py payload` only for a changed module
among builtins, agx, presets and payload. It records up to 40 faults from
two jobs with a wasm replay before the three test arms. The ordinary check
uses `oracle/audit/verify.py` to check the recorded inputs. Equivalent edits
are listed in mutation-survivors.tsv. The former owner and types runs
used an earlier version of the shared payload helpers and are retained as
historical measurements. The initial sample is also historical. The blend
and pass command sweeps are checked separately against their own hashes.

Arithmetic comparisons treat NaNs as a class and preserve signed zeros.
Packed words, command streams and shader text are byte comparisons.
AgX follows Rust libm. Host results are recorded separately. The host
uses only issued Owner and PayloadId pairs to service the active list.
The native session drops all K arenas together.

## Scaffolding

The top-level oracle Rust programs total 757 lines. The adapter generator,
scripts and Rust bridge total 836 lines plus a 245-line schema and an
independent source manifest. These exclude generated bindings and the
copied Rust workspace.
No scaffolding is ported source. The portable library joins the modules
named by `modules` with the shared code in oracle/join.sh. Catalog literals supply static ABI names. The stage
library imports vendored snapshot 007 number and fields. The native
owner imports the public records from types.lsrk. The build joins private
scale, transition and schedule helpers into the owner entry module.
The device example compares every framed byte and leaves pointer export
and device encoding to its caller.

The stock planning observer adds a crate-root reader and a scale setter
to a disposable source copy. No existing Rust function changes there.
Its 1,280 pass lists and 192 scale and cache decisions are compared with
the integrated adapter and replayed against the portable schedule and
scale kernels. The standard Cargo run leaves trace output disabled.
A separate run enables the generated bindings' per-thread return markers
and includes the ignored cases. Test locations come from libtest JSON.
A successful test without a marker is insufficient to claim K replay.

## Evidence boundaries

The combined check first runs 711 numeric, metadata and declaration
vectors and 1,472 plans. It also checks the example, stage text, owner
and renderer-only fixtures. The full run adds the two Cargo packages,
then repeats them with ignored tests enabled. K call observations are in
oracle/cases.json. See coverage.csv before using a result as evidence
for a whole Rust file. Integrated partial rows cover only the K decisions
listed there. The registration checker, build-product inspections and
a Rust source scan are host controls.

oracle/renderer.py extracts the original renderer-only expressions.
Its Rust source is generated in the build directory. The separate
oracle/vendor sources are used only for the three corresponding K replays.
The three new sweeps hash their own inputs. Repeat the affected sweep
if those inputs change.


## Update 7 comparison

The check runs a seeded native generator against stock Rust for packing,
blending, publication, settling, shader scope, stage text, pipeline names
and frame lengths. The typed observer changes each field in turn. It
prints raw words from the original Parameters and the K slot writer.
Source checks run before compiling an adapter. They compare a reviewed
manifest with the generated modules and attempt two substitutions per
changed Rust function. The separate executable tone bypass remains in
the check. Source substitutions do not measure runtime behavior.

### Typed schedule output

The pass command in passes.lsrk uses a one-row mutable slice of GpPass.
K chooses the source, read count, target kind, destination, ordinal and
clear flag. The generated Rust record is the only adapter definition.
The stock observer prints each effect destination, including the
viewport. Run `python3 oracle/pass_sweep.py save` only when the pass
source or its test inputs change. Check the fingerprint with
`python3 oracle/pass_sweep.py`.
