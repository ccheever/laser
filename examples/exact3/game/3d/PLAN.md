# Game 3D handoff

[GROUPS.tsv](GROUPS.tsv) assigns all 142 Rust paths, 37,373 physical
lines. [inventory.csv](inventory.csv) gives counts and kinds. One writer
per directory. The lead owns the root, vendor and integration. The current
assignment is the state in GROUPS.tsv. All 13 implementation directories
exist. Earlier lead reservations are historical. See the
[import table](EXPORTS.md#imports-by-group) before staging a caller.
Each other writer puts sources, sources.order, oracle, check.sh,
coverage.csv, evidence.json, README.md and research.md under its group.
Use a group NOTES.md for requests to the lead. Only the owning group
claims a path, including tests and macro-generated methods. Root coverage
is the values group. Every other group keeps its own ledger. Readers may borrow all Rust test fixtures.
Keep test sources unmodified. The table below is also the join order.
All groups can start now by harvesting their own reference inputs and
replaying typed rows. The needs column gives prerequisites for joining
live implementations. A replay fixture grants no provider coverage.

## Shared wire format

[shared/types.lsrk](shared/types.lsrk) holds the original schema, frozen at 9ec12ed12, SHA-256
`a8554a6b0ed1e11a251645767d45c769cc68e98d27e10aa93a603a1a45d67520`.
The original root path links to this file. Only the lead changes it. It remains the sole declaration site
for the 91 original records. Stage the file unchanged alongside a native consumer and use
`from "types.lsrk" import G3Material, G3Override`. The native import
probe constructs and reads 91 records, 502 fields. Prefix functions g3_,
tests test_g3_, constants G3_, records G3 and private helpers by group.
No duplicate names. Keep checked constructors and mutable owner internals
private. Validate all incoming tags, spans, slots, session and generation
against the actual owner before use. An imported value grants no authority.

Records use fixed-width integer fields. Floats travel as raw u32 words
in declaration order, flags are 0 or 1. Operations use typed f32 locals
and contraction off. Counts and indices are u32, byte totals, work and ticks
u64. A span indexes a separately lent bank, a plural field such as parts
indexes a G3Span in its owner's bank. Matrix words are column order as at
the Rust boundary, palette rows use the original 48-byte encoding.
A key includes overlay presence, view, an interned complete core Owner
and part. World ignores view. String spans address validated UTF-8 bytes.
Never retain a borrowed pointer. Optional rows use explicit presence or
a mask, otherwise reserve 0xffffffff for absence. Sum tags follow zero-based
Rust declaration order or explicit discriminants, with variant data alongside.
Override mask bits 0 to 7 select base, metallic, roughness, clearcoat,
translucency, pattern scale, pattern strength and emission. CutOut uses
alpha tag 1 and cutoff. Other modes ignore cutoff. Rigid and animated
modes are 0 and 1. Development seeds have no release effect.

With 335a4d45 and 3214567e, import the shared records directly from types.lsrk in
each consumer. A sibling can edit a record and an output slice in the
same call. The gate exercises all 502 fields in all 91 records with
both a returned copy and a mutable loan. Stage the material and override
encoders as siblings for direct K callers, as in oracle/modules.py.
Keep private helper functions and private provider rows such as GMV3
with their implementations. Keep the integer transport layout frozen.
Join only the required
vendor units in provider order, types.lsrk
once, groups in table order, then test suffix. Strip resolved imports only
in scratch. Reuse existing dependency schemas unchanged. Use indices
into provider rows for a model, pose, clip, renderer, device or asset.
Check each standalone group against the matching provider snapshot.

## Shared state on update 6

The [seam ledger](SEAMS.tsv) orders the migrations by physical lines.
It lists overlapping rows for the palette book and the active index.
The [stable imports](EXPORTS.md) describe three additional records,
one per module under shared/. Each has a single declaration. Do not
copy or redeclare the original schema. Stage types.lsrk alongside
the modules in shared/sources.order. Import each type directly from
its defining file. The combined build includes each module once,
before the groups. Animation also lists the shared search helper in
its isolated provider manifest.

The model owner lends a private work delta until a pass commits.
The palette owner grants synchronous edits to its nested readout and
retains both socket sizes across counter resets. The active index
publishes the two sorted buffer lengths only after a successful edit.
Sockets may query the published prefix while holding the palette loan.
None of these calls retains a pointer. The session releases all backing
storage at drop. The renderer and core retain their own opaque IDs.

Run ./shared/check.sh to test the genuine sibling imports. The root
gate also exercises the same comparisons in the joined library and
tests the unchanged Rust clients with individual calls suppressed.
See [NEEDS.md](NEEDS.md) for the external ownership boundary.

## Combined gate

For the fleet build, run `./check.sh build`. This composes all published
groups, checks the join against GROUPS.tsv, verifies native64 and wasm32
with Lean, then produces `libg3.a` and `g3.wasm` in scratch. Freestanding
Wasm requires bulk memory for overlapping copies. The build stops before
assembling test inputs, exercising sibling imports or running Cargo.

Use the root check.sh. It runs each landed check in the published order,
then builds and verifies one native and one Wasm production unit.
Each group lists implementation files in sources.order and any K units
to draw provider definitions from in providers.order. Paths are relative
to the group. Include neither the frozen schema nor test suffixes.
The original 91 records in types.lsrk all passed
the import experiment. Each value crossed into a sibling module that
incremented its own copy of every field and returned the record. The
caller checked all 502 original and returned fields on all four builds. The graph in oracle/modules.py shows a
cross-module call with the imported records. The same graph constructs
a G3Shadows in values/lib.lsrk, sets the high filter limit and sends
both quality levels to sun/shadow_quality.lsrk using record imports. The graph imports both encoders and checks exact and short output spans.
The aggregate library and its private test suffix share a generated unit. See LEAD-NOTES.md for coordination.

## Ownership and release

* A G3Solids session owns its configuration, registered materials, shapes,
  draw tables, optional features and view fits. Validate shape, light,
  material, capability and view invariants before committing changes.
  Registration lends the renderer a checked pipeline and geometry plan.
  The renderer owns installed resources and records. Keep shared material
  payloads alive across users, release per-owner overrides when replaced
  or cleared. A view forget retires only that view's caches and references.
  Closing the producer releases children before the backing stores.
* Asset sessions own catalogue bytes, pool reservations, model tables,
  placeholders, waiting scopes and references held by attached producers.
  Arrival retains its asset session. It validates records, charges bounded
  whole blocks or vertices, tracks resident layers and stages replacements.
  Publish ready models and bound edits only after all writes succeed.
  Drop pending buffers on cancel. Preserve completed writes for retry.
* Palettes own instance slots, free list, paired clocks, rest and sampled
  rows, playing/deadline sets, dirty view generations and upload staging.
  The socket owner borrows pose rows, owns host indices, child lists and
  invalidations and removes dangling edges on retirement. Lamps consume
  socket results and own grids. Atlas fitting publishes tile descriptors
  before light packing. Effects, particles and glow own their respective
  rows and deadlines, dropping them on removal and view retirement.
* Each owner reserves capacity before editing a published index. K decides
  placement and reuse, even where a caller supplies storage. G3Progress
  reports status (0 done, 1 refused, 2 capacity, 3 cancelled, 4 pending),
  detail, completed work and remaining credit. Charge attempted work as in
  the reference. Preserve committed prefixes. Discard trapped scratch with
  unknown charge. No retries from a trapped cursor.
* Renderer calls are K operations. For external effects issue G3Request
  with serial, generation, op (1 read, 2 write, 3 submit, 4 release),
  target, byte offset and buffer span. A shim executes only that request.
  Accept one matching G3Completion with status and returned span, reject
  stale replies. Keep the session and loan live until completion, unwind
  unpublished reservations in reverse order on cancellation. The host
  owns OS handles and actual GPU execution. Device-only tests must report
  unavailable hardware. No simulation state is saved by this crate.

## Interfaces in dependency order

Owner and scratch loans are implicit below. Group prefixes qualify private
names. The public surface is indexed in README.md. Feature configuration
is implemented in the Rust file's group, with feature-specific operations
dispatched on data rows to break callback cycles.

| Writer | Lines | Input and published K operations |
|---|---:|---|
| values | 820 | g3_material_new, g3_override_apply and g3_encode turn G3Material and G3Override into a checked 128-byte payload. g3_check_sun, g3_check_fill, g3_check_environment validate looks. g3_keep counts and fills shader text. g3_override_encode and g3_override_read own the canonical save layout. |
| geometry | 2680 | g3_shape_* emit G3Vertex and local index spans, G3Bounds or a typed refusal. g3_shape_try_heightfield_bounds takes ordered height samples. |
| clusters | 3386 | g3_lamp_illuminance and g3_spot_illuminance sample incident rays. g3_grid_update consumes camera, posed G3LampRow and tile rows and publishes changed light and cell runs plus G3ClusterWork. |
| sky | 1937 | g3_lighting_* publishes ordered global looks. g3_environment_map_from_bytes returns validated image and SH spans. g3_bounce_sync and g3_cloud_sync emit payload edits and deadlines. |
| effects | 3017 | g3_effects_sync and g3_glow_words consume tracks and emit edits and deadlines. g3_particles_3d_sync/register/draw validate emitter rows, publish 160-byte payloads and ordered batches. |
| sun | 2143 | g3_cascade_fit borrows G3Shadows, 16 camera and direction words, flag bits and room, and writes 48 matrix words. The producer publishes G3Fit. g3_sun_plan writes triples of registration commands. g3_shadow_receiver_wgsl builds receiver text. |
| visibility | 1631 | g3_culling_put maps shape and part bounds to record order. g3_panes_declare consumes material class and handedness, publishes pass indices and shader changes. |
| atlas | 1826 | g3_local_shadows_fit ranks posed lights and publishes G3ShadowTile, dropped counts and pending atlas writes. Input poses include resolved socket rows. |
| models | 4822 | g3_model_assets_group, g3_model_arrival_record and g3_model_arrival_step publish G3Progress, residency and bounds. g3_models_sync emits part, waiting and fallback rows. |
| maps | 3041 | g3_model_draw_register, draw, report and layer consume installed pools and part rows, publish pipeline, sampler, batch and report spans. |
| animation | 3976 | g3_clock_pair_turn, g3_animation_sync and g3_animation_frame consume clips and changed models, publish pose rows, dirty runs, deadlines and G3AnimationWork. |
| sockets | 2974 | g3_socket_sync and g3_socket_frame consume G3AtJoint, host changes and sampled node rows. Publish matrices or hidden reasons to reports, culling and lamps. |
| producer | 5120 | g3_solids_new/register/sync/fit/frame/draw/report/forget_view/layer own dispatch, payload users and retirement. Consume ordered G3Delta rows and publish renderer operations. Own suite wiring and retained shader fixtures. |

Run the portable and integrated gates in [PORTING.md](../../PORTING.md).
Compare unmodified exact-game-3d and a dependent on a scratch adapter
overlay. Keep the real renderer and asset paths visible in the report.
Measure matched release work before optimization. The experiment makes
no shipping replacement decision.
