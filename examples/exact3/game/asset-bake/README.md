# exact-game-asset-bake

This experimental port targets the native asset tool and its portable codecs.
[Coverage](coverage.csv) distinguishes implemented behavior from the design
below. The pinned Rust crate remains the reference.

The latest integrated run passed 113 active asset-bake tests and
211 scene-text tests, with 3 and 2 ignored respectively. The adapter
is mixed. K owns the passes listed below, while Rust still holds
independent payloads and coordinates several passes. The resulting
coverage is 24 of 46 rows at rung 2, with 9 complete source files.

## Interface and ownership

Paths in the first column include the public module or crate-root re-export.
The K names are the intended interface. Field lists stay in Rust order.
A variable-length field is a start and length into the enclosing owner's
storage. Each call borrows its input. K computes the required capacity and
commits an output length on success. After refusal the caller discards
unpublished output. Text is UTF-8, indices are u32 and byte totals are u64.

| Rust | K | State owner |
|---|---|---|
| Fault (id, message, nearest, fix), Refusal (file, line, fault), Display | AbFault, AbRefusal, ab_refusal | Bake collects ordered diagnostics and their text |
| nearest | ab_nearest | Search owns one edit-distance row and the current winner |
| Seed, Seeds, Seeds::seeded | AbSeed, ab_seeded | Caller supplies one test-only tag in enum order, zero for none |
| Inputs (root, files, declared, named, hz), Named (path, kind, file, line) | AbInputs, AbNamed | Caller retains source buffers and declaration order |
| Made (digest, source, clips, record), Memo | AbMade, AbMemo | Previous bake lends immutable records by input digest |
| Work (hashed, decoded, made), Baked (clips, records, made, catalogue, paths, facts, ledger, notes, memo, work), bake | AbWork, AbBaked, ab_bake | Bake charges work, validates memo hits and publishes one new result |
| Prepared (baked), Report (baked, written), prepare_dir, bake_dir | AbPrepared, AbReport, ab_directory | Directory session owns walk, reads, preparation and byte count |
| write_dir, write_dir_between | ab_publish | Publisher owns lock token, temporary names, interleave point, cleanup and release. Host executes individual operations |
| astc::encode_block_4x4, encode_image_4x4, encode_void_extent, decode_block_4x4_reference | ab_encode_block_4x4, ab_encode_image_4x4, ab_encode_void_extent, ab_decode_block_4x4_reference | Block codec owns endpoints, weights and block order |
| compress::ENCODER_VERSION, KTX2_MAGIC, encode_chain, ingest_ktx2 | AB_ENCODER_VERSION, AB_KTX2_MAGIC, ab_encode_chain, ab_ingest_ktx2 | Compressor owns level admission, order and payload |
| compress::astc_void_extent, encode_astc_4x4, encode_astc_8x8, encode_bc7_mode6 | ab_encode_void_extent, ab_compress_block | Compressor owns endpoint search, weights and packing |
| facts::ModelFacts (animated, bytes, vertices, triangles, parts, materials, nodes, pictures, clips, bounds_min, bounds_max, extents, foot_pivot_offset), baked_model_facts, model_facts, normalize_static_record | AbModelFacts, ab_baked_model_facts, ab_model_facts, ab_normalize_static_record | Geometry scan owns bounds and transformed copy |
| facts::FitContract (min_height_m, max_height_m, max_extent_m, max_triangles, max_foot_pivot_offset_m), check | AbFitContract, ab_fit and ab_fit_fault | Caller lends limits, checker accumulates faults |
| facts::WavFacts (rate, channels, frames, duration_seconds, peak, full_scale_samples, loop_seam_delta), wav_facts | AbWavFacts, ab_wav_facts | Sample scan owns extrema, seam and counters |
| gltf::BakedModel (record, pictures, clips), PictureSource (path, srgb), name, bake, bake_at | AbBakedModel, AbPictureSource, ab_picture_name, ab_gltf_bake, ab_gltf_bake_at | Model importer owns JSON, accessors, motion budget, output and references |
| inflate::adler32, zlib | ab_adler32, ab_zlib | Inflater owns bit position, Huffman tables, history and checksum |
| layout::BORDER, Plan (size, sampling, border, grid), plan | AB_BORDER, AbPlan, ab_plan | Planner validates cells before holding pixels |
| layout::Laid (size, sampling, border, grid, rects, pixels), lay | AbLaid, ab_lay | Sheet builder owns per-slot bleed and borders |
| layout::Item (group, class, size, handle), place | AbItem, ab_place | Packer owns shelves and layer counts |
| model_picture::bake, bake_encoded, bake_ktx2, bake_astc4x4, transcode_record_to_astc4x4 | ab_picture_bake (mode 0, 1 or 3), ab_transcode_record_to_astc4x4 | Mip builder owns chain and encoding selection |
| model_picture::build_dual_family_bundle, bake_dual_family | ab_dual_prepare, ga_encode_bundle, ga_bundle | Bundle writer owns variants and trailer |
| png::Image (width, height, rgba), crc32, size, decode, paeth | AbImage, ab_crc32, ab_size, ab_png_decode, ab_paeth | Decoder owns chunk offsets, palette, inflated rows and color conversion |
| settings::PictureEncodings (Rgba8, Single, Variants), resolved | AbPictureEncodings, ab_resolved | Resolver owns base choice and canonical remaining order |
| settings::Settings (grid, rects, aseprite, filter, whole, keepers, group, pack_pcm), SETTINGS, settings | AbSettings, ab_known, ab_settings | Sidecar reader owns tokens and line errors |
| settings::Manifest (layer, filter, pool, limit, delivered, groups, model_pictures), MANIFEST, manifest | AbManifest, ab_known, ab_settings (manifest) | Manifest reader owns defaults and budget rows |
| wav::Sound (rate, channels, samples), decode | AbSound, ab_wav_decode | Decoder owns chunk selection and interleaved PCM conversion |
| asset_bake_wasm example outputs, model_outputs, astc_z1_digest and model_digest main | ab_outputs, ab_model_outputs, ab_astc_z1_digest, ab_model_digest | Example driver owns generated inputs and digest |

The development tags follow the reference from DecodeAll through KeepersOnce.
No tag persists across calls. The fixture driver retains test assertions and
the operating system supplies filesystem results.

## Running the experiment

Set RUST_TREE to the Exact3 source root and supply EXACT3_PIN, K_PIN, LASER,
LASER_LEAN_CHECK, LASER_CACHE_DIR and CARGO_TARGET_DIR from the build
environment. Run `./check.sh` for fresh Rust vectors checked against the
committed corpus, K replay, Lean, wasm32 and mutation checks.
`./check.sh k` builds the library without Rust source. `./check.sh bench`
runs the paired checksum baseline. The harness uses a scratch directory
under CARGO_TARGET_DIR and prints its path.

The scratch adapter replaces WAV, ASTC, zlib, PNG, glTF JSON parsing
and document loading, nearest, place and wav_facts. The latest changes
also replace settings parsing, accessor operations, animation preflight,
compression, KTX2 admission, mip resampling, transcoding, layout,
model fit and normalization, directory traversal and publication. Rust supplies
storage, converts samples to i16 and exposes K tape offsets. See the
coverage table for the last fully measured subset. Run
`./check.sh portable` to harvest and produce portable evidence in
scratch. All adapter and oracle lines are excluded from ported code.
The adapter also delegates frame parsing and timing, key and memo
validation, material and node parsing, motion preflight and key times.
The interface table above describes the intended public surface.
The scratch model adapter calls K for mesh and primitive validation,
flattening, weight mapping, palette and pose data, keys and record writing.
The oracle provides the example input streams. See research.md for two
local substitutions needed to pass the compiler's proof checks.

The catalogue path uses ab_inventory, ab_place, ab_pools,
ab_assign_layers, ab_order_rows, ab_order_catalogue and the asset
catalogue writer. ab_ledger and ab_ledger_text charge and rank the
groups, ab_over_budget determines refusal, and ab_paths and ab_facts
write the side files. ab_dual_prepare computes the bundle storage
request and constructs both families. ga_encode_bundle and ga_bundle
write and read the wire image. All offsets refer to caller loans.

ab_admit_names processes declarations and scene handles in order,
using the same source index as the bake. ab_name_error emits messages
and fixes. ab_fact_for, ab_setting_for and ab_collisions report invalid
facts, settings and identifier conflicts. ab_schedule owns the ordered path queue, ab_shape
the layout key bytes, ab_work and ab_produced the per-bake work log.
ab_collect_clips decides clip sharing and conflict. ab_join_layers
decides which layer channels to take. ab_mesh_skins and ab_mesh_bindings
map geometry to the joint palette. ab_check_channel delegates the
per-key and cubic bounds to the vendored clips code.
ab_picture_bake sizes the decode buffers and builds the record in place
for RGBA. ab_restore requests memo and record reads. ab_timelines
selects sheet tag order. ab_member, ab_children and ab_scalar read
JSON offsets directly. ab_fit_fault writes fit diagnostics.

ab_make_pcm sizes and fills the sound record. ab_make_sheet sequences
PNG, sheet planning, bleed, placement and encoding. The scratch Rust
adapter supplies the buffers requested at each step.

ab_index_files and ab_file_slot index both raw files and assets.
ab_image_queue orders picture references. ab_mark_files and ab_notes
find unused files and render the notes. The geometry adapter uses
ab_model_open and ab_model_emit for storage, conversion and writing.

After preflight, ab_read_animation traverses each sampler and channel,
checks keys, extracts root motion and orders markers. The adapter
projects the resulting slots into private Clip and CurveKey objects.

ab_texture_fault supplies KTX2, chain and transcode refusal messages.
The 1919-vector suite at 2c61c77f0c passed on all three arms and
wasm32. See evidence.json for the joined library and test hashes.
The scratch adapter remains mixed. No rung 3 claim.

The adapter projects fully written tag and glTF clips from ab_tag_clip
and ab_motion_clip. ab_sprite_text, ab_layer_error, ab_tag_error and
ab_fact_error emit the corresponding refusal text. ab_variants produces
the common layer key and variant trailer rows. ab_commit_memo chooses
the successful update for each memo slot. The public Rust container
still holds the record loans and the bake driver dispatches subcalls.

ab_next_job requests model references, asset construction, picture
preparation and variant encoding, including refusal checkpoints.
ab_open_budget and ab_meter account for animation storage. The
layout and bundle shims use ab_layout_error and ab_bundle_error.
The native adapter still keeps typed settings, sheets, private rig
projections, public Rc and memo objects. It also produces some
diagnostic text and drives the transitions between these passes.

ab_import_action checks sidecars before a sheet is read. ab_bake_issue
writes setting, collision, reference and budget errors. ab_deliveries
returns over-budget rows in manifest order. Rust still supplies the
individual settings and handles the separately owned record payloads.

The integrated command runs stock test sources with Cargo offline,
locked and serial. For scene-text it sets the package's test opt-level
to 3, preserving debug assertions and the original timeout. Six
negative-control invocations suppress calls at the generated binding
boundary. They must fail with the sentinel error. Their intentional
failures are separate from the ordinary Cargo test counts.

Use `./check.sh internal` to run the two private checks alongside
their neighboring vectors. `./check.sh replay` runs the saved corpus
without the Rust source. For targeted kmutate runs set AB_GROUPS to
the group names recorded in oracle/mutations.tsv. The two internal
files use `./check.sh internal` directly. For picture_bake run
`./check.sh pictures` to check the loan and terminal block guards. The sample sizes, compiler
windows and follow-up tests are recorded separately from the 88
targeted mutations in the full check.

Use `./check.sh capacity` for the three private workspace and error
checks and their six negative controls. `./check.sh followup` also
checks all 30 possible operator positions on the selected historical
lines. The default check includes both. A deliberately changed
program is expected to fail. A rejected or invalidated test entry
cannot satisfy a negative control.

Scaffolding includes 2354 lines under oracle/adapter and 5347 lines directly under oracle.
