# exact-game-render-core in Laser K

This is an experimental port at Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
Use [the inventory](inventory.csv) to locate each file's sole
coverage table. Schedule uses [coverage.csv](coverage.csv) and all
other groups use their own directory. The [report](REPORT.md) and
[blockers](BLOCKERS.md) distinguish integration coverage from K
ownership. This remains an experiment. Keep shipping Rust.

The [plan](PLAN.md) assigns publication and release for each
store. The renderer owns session roots, slots, pose generations and GPU
resources. Each producer store owns its records, payloads, clips and order.
The frame owns fit storage, commands and report until publication. Producers
borrow restricted views. A host owns Sim input and executes device commands.
Private invariants are checked on admission to the owning table. No borrowed
slice may outlive the call. A rejected edit leaves the previous root live.

See [the stable imports](EXPORTS.md), [group instructions](LEAD-NOTES.md),
[owner requests](NEEDS.md) and [ranked dependencies](SEAMS.tsv).
The baseline line counts in SEAMS.tsv overlap. The completed
time.rs row covers 53 lines. Admission, shader splicing, selection
and uniform encoding now read the K registration state.

The renderer holds the shared registration header, the deadline
chain and the ordered producer lookup table. Each Store holds its
payload leases. The renderer's device owns its generation, id
cursor, zero-base mode and scratch group prefix. The Rust adapter lends row storage and keeps external
producer objects, live owner references, device handles and the
typed command queue. See [the final checks](REPORT.md#current-result-on-compiler-3214567e)
for the boundaries exercised in unmodified tests.

The [shader stream trial](device/README.md#shader-command-stream)
links three unchanged GPU modules and compares each finished frame
against the Rust device encoder. The full suite includes the comparison.
Use `./check.sh bench` to repeat the three paired timing workloads.

## Ownership by group

| Group | Sources fully in K | Sources partially in K | Test files in scope |
|---|---:|---:|---:|
| [schedule](coverage.csv) | 2 | 0 | 2 |
| [values](values/coverage.csv) | 4 | 0 | 4 |
| [keys](keys/coverage.csv) | 1 | 3 | 5 |
| [storage](storage/coverage.csv) | 1 | 2 | 6 |
| [spatial](spatial/coverage.csv) | 2 | 2 | 6 |
| [assets](assets/coverage.csv) | 1 | 2 | 3 |
| [records](records/coverage.csv) | 0 | 4 | 6 |
| [producer](producer/coverage.csv) | 1 | 5 | 6 |
| [device](device/coverage.csv) | 5 | 2 | 6 |
| [arrival](arrival/coverage.csv) | 0 | 1 | 6 |
| [sync](sync/coverage.csv) | 0 | 4 | 8 |
| [passes](passes/coverage.csv) | 1 | 4 | 4 |
| [frame](frame/coverage.csv) | 0 | 5 | 13 |

The counts are by file. The keys group also has one untouched
source, baked.rs. Its two macros remain in Rust. The inventory
includes the terminal row. The keys and values ledgers use physical
line counts. The combined check verifies both against the same pin
and totals the inventory units once per path.
 For each partial row, read the notes for
the remaining host state and algorithms. The table below under
Public interface contract describes the design. The exported K
entry points actually in this build are the functions marked
@export_abi in the files listed by each sources.order. Each group
README describes the boundary exercised in its oracle.

The [values group](values/README.md) builds views and projections.
K also compares Place poses, checks fault membership and writes typed
receipt bytes. Its README lists the remaining host work and test sizes.
NaN output compares by class. Signed zeros and all other values are exact.

The lead owns [schedule](schedule/). K constructs passes, edits raw
colour words and borrowed ids, selects cameras and targets, validates
tile bounds, projects screen space and selects effect steps. K validates
the declarations before committing them. It validates each fit request
before writing a camera or appending a tile. Failure leaves the prior
fit visible. The caller supplies fixed storage and releases it with the
frame. The implementation stores no host pointer.

The caller supplies a declaration of 13 u32 words. Word 0 counts up to
four targets. Each triple is width, height and tiled flag. The camera
loan holds four rows of 17 words, presence followed by 16 raw components.
The tile loan starts with a count, then up to 64 rows of 21 words, target,
rectangle and 16 components. RcFrameAt describes the immutable frame
input. RcFitted and RcDepthTile describe views for the producer join.
The two implemented operations borrow the backing slices directly.
Registration and frame dispatch still supply the Rust input and storage.

| K operation | Success | Refusal |
|---|---|---|
| rc_scheduled_pass_step | 0 | 1 missing effect, 2 pipeline overflow |
| rc_screen_matrix | 0 | 1 short output, 258 invalid dimensions or scale |
| rc_depth_targets_new | 0 | 1 count, dimensions or flags, 2 tiled ordering, 3 short destination |
| rc_fitted_camera | 0 | 3 bad storage, 4 tiled or unknown target |
| rc_fitted_push_tile | 0 | 3 bad storage, 5 unknown or untiled target, 6 full, 7 invalid rectangle |

The adapter runs in a private copy of the pinned tree. It preserves the
Rust enums, public fields, static names, panic text and test files. It
translates calls to generated bindings. Only the original SCHEDULE constant
is evaluated once from K. The adapter's builders are runtime methods, so
external Rust callers constructing their own constants cannot use them
in constant expressions. The phases overlay lends storage and groups
each fitted pass's builder calls into rc_fitted_pass. Rust still orders
the passes, decides which tiles clear, and handles frame and target
lifetimes.

The lead also owns [storage](storage/README.md). K owns mirror growth
requests, fill, edits, dirty interval merging, replay, upload and retry.
The caller supplies backing buffers, transports callbacks and releases
the backing at drop. The current slice limit is u32::MAX bytes. The
order cursor asks Rust for individual immutable keys and directory
bounds. K chooses every probe and returns physical spans and prefixes.
K also chooses chunk ids, compares owner keys and plans edits, splits,
joins and rekeys. The Rust adapter moves opaque owners and borrows
adjacent entries selected by K. K updates sparse pose pages, converts isolated holes
to runs and manages first-fit allocation in a borrowed word array.
K also selects both generation destinations, reads pending endpoints
and sequences settlement. K owns page lookup, held ranges and scoped owner
buckets using the unchanged game-data AVL. Rust still provides
physical owner vectors and callback transport. K routes pose reads and writes. Passing
a surrounding suite gives no coverage credit to those implementations.

## Verification

Run from this directory. In a lane, source lane-env.sh first. Elsewhere
set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR,
EXACT3_PIN and LASER_PIN, plus
RUST_TREE pointing to the Exact3 root for checks involving Rust. Use
the pins in [evidence.json](evidence.json), the game's Rust toolchain
with cached dependencies, Python 3, Node and Bun 1.4.5. The
script prints the scratch directory containing logs and generated
bindings. Cargo runs locked and offline. In a coordinator environment
EXACT3_BASE supplies the default Rust tree. The probes check 98 record
copies and 196 short loans on each of the native and Wasm ABIs.
The [Wasm run](oracle/record-loans.json) checks all 484 field values,
destination guards and unchanged storage on refusal. A host without a
usable adapter records the named readbacks as skipped with zero replay
credit. The committed native run required actual device output.

Signed zeros, finite values and copied payloads are compared bitwise.
A NaN produced by floating arithmetic would be compared by class. No
current arithmetic output vector is NaN. A signaling NaN in the codec
and the raw matrices is a byte-preservation test.

| Command | Work |
|---|---|
| `./check.sh build` | Production join only, native release library and wasm32 with Lean, no tests or Rust tree needed |
| `./check.sh` | Check all 98 native imports, build the production join, run every landed group check, replay the schedule vectors, seed mutations and run the joined adapter suites. Write evidence.json on success |
| `./check.sh profile` | Count calls via instrumented bindings in a separate build of the hostless frame |
| `./check.sh bench` | Print raw rotated samples, equal-output checks and paired bootstrap intervals for builders, projection, fit, frame, deadline, payload, zero base and device workloads, five shared sections and storage |

The public oracle links the stock crate. Private oracles use
source excerpts from the pin with small carriers for the inputs.
The combined check builds the Rust overlay in a new Cargo target.
It checks the Rust test bytes, runs render-core and exact-game-2d,
and runs the selected post test. It separately runs the ignored
baked probe, counted fixtures, shelf laws and frame measurements.
A trace then records successful calls in unmodified test binaries.
Fresh processes return early at individual entries and must fail.
See [the required entry witnesses](oracle/adapter/required.tsv).
The combined evidence records group cases and the archive identity.
A group keeps its standalone evidence. The root evidence contains
the reruns under joined.rechecks and the results under each group
name. Only the lead's own device report is also refreshed locally.
The [binding probe](oracle/adapter/direct.rs) checks entries without
an original positive witness and the constant constructor. It runs
once for the answers and once per suppressed call. These checks
are counted separately from the original suites.

Use `python3 oracle/audit.py` from this directory to check the
committed ledgers, evidence, per-site mutation counts and survivor
explanations. The audit also checks shared source hashes, public
exports and original or direct calls that fail on bypass. The root
run executes directed faults. The recorded
kmutate samples are separate. For additional packet comparisons
run `python3 oracle/adapter/readbacks.py "$WORK"` with WORK set to
the printed scratch directory. This requires a usable GPU and
compares four counted packets and two particle packets against Rust.
For the separate seeded branch check run
`python3 oracle/adapter/model_mutation.py "$WORK"` on the same build.
`python3 oracle/repeat.py "$BENCH_WORK"` repeats the five integrated
workloads on the binaries produced by `./check.sh bench`.

## Scaffolding

Physical lines below count the handwritten harnesses, adapters,
tests, scripts and benchmarks. The adapter column includes Rust
adapter files and Python overlay generators containing Rust code.
Root includes schedule and the common drivers. Data files, provider
copies and generated build outputs earn no ownership credit.

| Group | Rust oracle and bench | Adapter | K replay | Other drivers |
|---|---:|---:|---:|---:|
| root | 2,148 | 1,288 | 2,965 | 2,486 |
| values | 537 | 406 | 367 | 361 |
| keys | 650 | 372 | 479 | 518 |
| storage | 470 | 1,293 | 1,065 | 469 |
| spatial | 634 | 48 | 86 | 11 |
| assets | 511 | 103 | 143 | 96 |
| records | 409 | 114 | 182 | 50 |
| producer | 313 | 277 | 132 | 94 |
| device | 648 | 1,251 | 1,172 | 134 |
| arrival | 138 | 55 | 51 | 46 |
| sync | 159 | 148 | 88 | 57 |
| passes | 277 | 109 | 102 | 56 |
| frame | 201 | 139 | 93 | 53 |
| Total | 7,095 | 5,603 | 6,925 | 4,431 |

## Public interface contract

The tables fix target names, including hidden API and the conditional
baked-shader and immediate-abort entries. They describe the intended join.
A declaration in [types.lsrk](types.lsrk) gives its layout only. The owner
column identifies the writer and Rust definition site. Inherent methods
are listed by their implementation file, including extensions of Renderer.
Trait-derived copy, comparison, hashing and formatting apply to the named
value. Implement comparisons on logical contents, excluding pointers and
padding. Batch and Draw each require their own equality operation. External
reexports keep the provider's semantics. Each Rc tag follows Rust declaration
order from zero unless specified by the schema.

| Rust export | K value or operation | Writer / source |
|---|---|---|
| `refusal` | `rc_refusal` | values / refusal.rs |
| `BoundId` | `RcBoundId` | spatial / spatial.rs |
| `Adding` | `RcAdding` | producer / adding.rs |
| `RetainedDraw` | `RcRetainedDraw` | arrival / arrival.rs |
| `ClipId` | `RcClipId` | records / clip.rs |
| `MAX_CLIPS` | `RC_MAX_CLIPS` | records / clip.rs |
| `Fitted` | `RcFitted` | schedule / depth_fit.rs |
| `FrameAt` | `RcFrameAt` | schedule / depth_fit.rs |
| `Filter` | `gd_filter tag` | gpu/device via lib.rs |
| `SampleCount` | `gd_sample_count tag` | gpu/device via lib.rs |
| `VertexFormat` | `gd_vertex_format tag` | gpu/device via lib.rs |
| `EffectReport` | `RcEffectReport` | frame / frame/report.rs |
| `LookReport` | `RcLookReport` | frame / frame/report.rs |
| `ParameterReport` | `RcParameterReport` | frame / frame/report.rs |
| `Totals` | `RcTotals` | frame / frame/report.rs |
| `FrameData` | `RcFrameData` | device / buffers.rs |
| `FramePosePair` | `RcFramePosePair` | device / buffers.rs |
| `HANDLE_BASE` | `RC_HANDLE_BASE` | device / gpu.rs |
| `LINEAR_FORMAT` | `RC_LINEAR_FORMAT` | device / gpu.rs |
| `MAX_READS` | `RC_MAX_READS` | device / gpu.rs |
| `TARGET_FORMAT` | `RC_TARGET_FORMAT` | device / gpu.rs |
| `PreparedKeys` | `RcPreparedKeys` | keys / keyed.rs |
| `text_key` | `rc_text_key` | keys / keys.rs |
| `text_digest` | `rc_text_digest` | keys / keys.rs |
| `Row` | `RcRow` | keys / keys.rs |
| `Selection` | `RcSelection` | keys / keys.rs |
| `ShaderKeys` | `RcShaderKeys` | keys / keys.rs |
| `TableBuilder` | `RcTableBuilder` | keys / keys.rs |
| `PIXEL_CLEAR` | `RC_PIXEL_CLEAR` | keys / keys.rs |
| `list` | `rc_list` | values / looks.rs |
| `Place` | `RcPlace` | values / looks.rs |
| `Batch` | `RcBatch` | passes / batch.rs |
| `Blend` | `RcBlend` | producer / producer.rs |
| `Changes` | `RcChanges` | producer / producer/sync.rs |
| `Draw` | `RcDraw` | producer / producer/sync.rs |
| `GeometryId` | `RcGeometryId` | producer / producer.rs |
| `OrderedChange` | `RcOrderedChange` | producer / producer/sync.rs |
| `Pass` | `RcPass` | passes / batch.rs |
| `PayloadId` | `RcPayloadId` | producer / producer.rs |
| `Pipeline` | `RcPipeline` | producer / producer.rs |
| `PipelineId` | `RcPipelineId` | producer / producer.rs |
| `PixelView` | `RcPixelView` | producer / producer.rs |
| `Placed` | `RcPlaced` | frame / report.rs |
| `PoseRange` | `RcPoseRange` | producer / producer.rs |
| `Posed` | `RcPosed` | frame / report.rs |
| `Producer` | `RcProducer` | producer / producer.rs |
| `Records` | `RcRecords` | producer / producer/sync.rs |
| `Registrar` | `RcRegistrar` | producer / producer/registrar.rs |
| `Rejected` | `RcRejected` | frame / report.rs |
| `Reported` | `RcReported` | frame / report.rs |
| `Role` | `RcRole` | producer / producer.rs |
| `Sampled` | `RcSampled` | producer / producer.rs |
| `Seen` | `RcSeen` | frame / report.rs |
| `StepPipeline` | `RcStepPipeline` | producer / producer.rs |
| `StepPipelines` | `RcStepPipelines` | producer / producer.rs |
| `INPUT_GROUP` | `RC_INPUT_GROUP` | producer / producer.rs |
| `PRODUCER_GROUP` | `RC_PRODUCER_GROUP` | producer / producer.rs |
| `Record` | `RcRecord` | records / records.rs |
| `RenderCounters` | `RcRenderCounters` | sync / renderer.rs |
| `RenderFault` | `RcRenderFault` | values / faults.rs |
| `Renderer` | `RcRenderer` | sync / renderer.rs |
| `Capacity` | `RcCapacity` | frame / report.rs |
| `PassCamera` | `RcPassCamera` | schedule / schedule.rs |
| `PassTarget` | `RcPassTarget` | schedule / schedule.rs |
| `ScheduledPass` | `RcScheduledPass` | schedule / schedule.rs |
| `SCHEDULE` | `rc_schedule` | schedule / schedule.rs |
| `Shader` | `RcShader` | keys / shader.rs |
| `FieldBlend` | `RcFieldBlend` | keys / snippet.rs |
| `ShaderSnippet` | `RcShaderSnippet` | keys / snippet.rs |
| `SnippetField` | `RcSnippetField` | keys / snippet.rs |
| `SnippetValue` | `RcParameterReport` | keys / snippet.rs |
| `ViewMath` | `RcViewMath` | values / view.rs |
| `ORTHOGRAPHIC_DEPTH` | `RC_ORTHOGRAPHIC_DEPTH` | values / view.rs |
| `shader_baked_or!` | `rc_shader_baked_or` | keys / baked.rs |
| `refusal::Argument` | `RcArgument` | values / refusal.rs via game data |
| `refusal::Refusal` | `RcRefusal` | values / refusal.rs via game data |
| `refusal::raised` | `rc_raised` | values / refusal.rs via game data |
| `refusal::raise_refusal` | `rc_raise_refusal` | values / refusal.rs via game data |

### Operations

| Rust method | K operation | Writer / source |
|---|---|---|
| `Adding::add` | `rc_adding_add` | producer / adding.rs |
| `Adding::capabilities` | `rc_adding_capabilities` | producer / adding.rs |
| `Adding::new` | `rc_adding_new` | producer / adding.rs |
| `Batch::base_vertex` | `rc_batch_base_vertex` | passes / batch.rs |
| `Batch::counted` | `rc_batch_counted` | passes / batch.rs |
| `Batch::eq` | `rc_batch_eq` | passes / batch.rs |
| `Batch::keys` | `rc_batch_keys` | passes / batch.rs |
| `Batch::new` | `rc_batch_new` | passes / batch.rs |
| `Batch::range` | `rc_batch_range` | passes / batch.rs |
| `Changes::arrival` | `rc_changes_arrival` | producer / producer/sync.rs |
| `Changes::breaks` | `rc_changes_breaks` | producer / producer/sync.rs |
| `Changes::changed_poses` | `rc_changes_changed_poses` | producer / producer/sync.rs |
| `Changes::of` | `rc_changes_of` | producer / producer/sync.rs |
| `Changes::ordered` | `rc_changes_ordered` | producer / producer/sync.rs |
| `Changes::pose` | `rc_changes_pose` | producer / producer/sync.rs |
| `Changes::previous_tick` | `rc_changes_previous_tick` | producer / producer/sync.rs |
| `Changes::restart` | `rc_changes_restart` | producer / producer/sync.rs |
| `Changes::starts_over` | `rc_changes_starts_over` | producer / producer/sync.rs |
| `Changes::tick` | `rc_changes_tick` | producer / producer/sync.rs |
| `Changes::translation` | `rc_changes_translation` | producer / producer/sync.rs |
| `ClipId::slot` | `rc_clip_id_slot` | records / clip.rs |
| `Draw::clip` | `rc_draw_clip` | producer / producer/sync.rs |
| `Draw::clip_id` | `rc_draw_clip_id` | producer / producer/sync.rs |
| `Draw::count` | `rc_draw_count` | producer / producer/sync.rs |
| `Draw::eq` | `rc_draw_eq` | producer / producer/sync.rs |
| `Draw::new` | `rc_draw_new` | producer / producer/sync.rs |
| `Draw::ordered_by_pose` | `rc_draw_ordered_by_pose` | producer / producer/sync.rs |
| `Draw::payload` | `rc_draw_payload` | producer / producer/sync.rs |
| `Draw::poses` | `rc_draw_poses` | producer / producer/sync.rs |
| `Draw::told_pose` | `rc_draw_told_pose` | producer / producer/sync.rs |
| `Draw::words` | `rc_draw_words` | producer / producer/sync.rs |
| `Fitted::camera` | `rc_fitted_camera` | schedule / depth_fit.rs |
| `Fitted::push_tile` | `rc_fitted_push_tile` | schedule / depth_fit.rs |
| `FrameData::fresh` | `rc_frame_data_fresh` | device / buffers.rs |
| `FrameData::moving` | `rc_frame_data_moving` | device / buffers.rs |
| `FrameData::pair` | `rc_frame_data_pair` | device / buffers.rs |
| `FrameData::records` | `rc_frame_data_records` | device / buffers.rs |
| `FrameData::retained_pair` | `rc_frame_data_retained_pair` | device / buffers.rs |
| `FrameData::write` | `rc_frame_data_write` | device / buffers.rs |
| `LookReport::virtual_rect` | `rc_look_report_virtual_rect` | frame / frame/report.rs |
| `OrderedChange::key` | `rc_ordered_change_key` | producer / producer/sync.rs |
| `OrderedChange::pair` | `rc_ordered_change_pair` | producer / producer/sync.rs |
| `Pass::draw` | `rc_pass_draw` | passes / batch.rs |
| `Pass::name` | `rc_pass_name` | passes / batch.rs |
| `Pass::post` | `rc_pass_post` | passes / batch.rs |
| `Pass::reads` | `rc_pass_reads` | passes / batch.rs |
| `Pass::records` | `rc_pass_records` | passes / batch.rs |
| `Pass::sort_key_prefixes` | `rc_pass_sort_key_prefixes` | records / records.rs |
| `Pass::step` | `rc_pass_step` | schedule / schedule.rs |
| `Pass::target` | `rc_pass_target` | passes / batch.rs |
| `Pass::view` | `rc_pass_view` | passes / batch.rs |
| `Pass::view_id` | `rc_pass_view_id` | passes / batch.rs |
| `Pass::view_pixels` | `rc_pass_view_pixels` | passes / batch.rs |
| `PayloadId::index` | `rc_payload_id_index` | producer / producer.rs |
| `PayloadId::is_empty` | `rc_payload_id_is_empty` | producer / producer.rs |
| `PayloadId::len` | `rc_payload_id_len` | producer / producer.rs |
| `Pipeline::back_to_front` | `rc_pipeline_back_to_front` | producer / producer.rs |
| `Pipeline::blend` | `rc_pipeline_blend` | producer / producer.rs |
| `Pipeline::cull_back` | `rc_pipeline_cull_back` | producer / producer.rs |
| `Pipeline::cull_front` | `rc_pipeline_cull_front` | producer / producer.rs |
| `Pipeline::depth_bias` | `rc_pipeline_depth_bias` | producer / producer.rs |
| `Pipeline::depth_write` | `rc_pipeline_depth_write` | producer / producer.rs |
| `Pipeline::fragment` | `rc_pipeline_fragment` | producer / producer.rs |
| `Pipeline::lazy` | `rc_pipeline_lazy` | producer / producer.rs |
| `Pipeline::linear` | `rc_pipeline_linear` | producer / producer.rs |
| `Pipeline::new` | `rc_pipeline_new` | producer / producer.rs |
| `Pipeline::procedural` | `rc_pipeline_procedural` | producer / producer.rs |
| `Pipeline::samples` | `rc_pipeline_samples` | producer / producer.rs |
| `Place::CLASS` | `rc_place_class` | values / looks.rs |
| `Place::ID` | `rc_place_id` | values / looks.rs |
| `Place::INDEX` | `rc_place_index` | values / looks.rs |
| `Place::LIST` | `rc_place_list` | values / looks.rs |
| `Place::LISTED` | `host type witness` | values / looks.rs |
| `Placed::layer` | `rc_placed_layer` | frame / report.rs |
| `Placed::new` | `rc_placed_new` | frame / report.rs |
| `Placed::tint` | `rc_placed_tint` | frame / report.rs |
| `PoseRange::is_empty` | `rc_pose_range_is_empty` | producer / producer.rs |
| `PoseRange::len` | `rc_pose_range_len` | producer / producer.rs |
| `PoseRange::slot` | `rc_pose_range_slot` | producer / producer.rs |
| `Posed::bone` | `rc_posed_bone` | frame / report.rs |
| `Posed::pair` | `rc_posed_pair` | frame / report.rs |
| `Producer::draw` | `rc_producer_draw` | producer / producer.rs |
| `Producer::fit` | `rc_producer_fit` | producer / producer.rs |
| `Producer::forget_view` | `rc_producer_forget_view` | producer / producer.rs |
| `Producer::frame` | `rc_producer_frame` | producer / producer.rs |
| `Producer::into_boxed` | `rc_producer_into_boxed` | producer / producer.rs |
| `Producer::layer` | `rc_producer_layer` | producer / producer.rs |
| `Producer::register` | `rc_producer_register` | producer / producer.rs |
| `Producer::report` | `rc_producer_report` | producer / producer.rs |
| `Producer::scene` | `rc_producer_scene` | producer / producer.rs |
| `Producer::schedule` | `rc_producer_schedule` | producer / producer.rs |
| `Producer::step_pipelines` | `rc_producer_step_pipelines` | producer / producer.rs |
| `Producer::sync` | `rc_producer_sync` | producer / producer.rs |
| `Producer::until` | `rc_producer_until` | producer / producer.rs |
| `Producer::view_moving` | `rc_producer_view_moving` | producer / producer.rs |
| `Records::alloc_clip` | `rc_records_alloc_clip` | records / clip.rs |
| `Records::bound` | `rc_records_bound` | spatial / spatial.rs |
| `Records::bound_part` | `rc_records_bound_part` | spatial / spatial.rs |
| `Records::cancel_wait` | `rc_records_cancel_wait` | arrival / arrival.rs |
| `Records::free_clip` | `rc_records_free_clip` | records / clip.rs |
| `Records::free_payload` | `rc_records_free_payload` | producer / producer/sync.rs |
| `Records::free_poses` | `rc_records_free_poses` | producer / producer/sync.rs |
| `Records::inspect_picture_records` | `rc_records_inspect_picture_records` | arrival / arrival.rs |
| `Records::payload` | `rc_records_payload` | producer / producer/sync.rs |
| `Records::payload_at` | `rc_records_payload_at` | producer / producer/sync.rs |
| `Records::payloads` | `rc_records_payloads` | producer / producer/sync.rs |
| `Records::pose` | `rc_records_pose` | producer / producer/sync.rs |
| `Records::poses` | `rc_records_poses` | producer / producer/sync.rs |
| `Records::record` | `rc_records_record` | producer / producer/sync.rs |
| `Records::remove` | `rc_records_remove` | producer / producer/sync.rs |
| `Records::set` | `rc_records_set` | producer / producer/sync.rs |
| `Records::set_bound` | `rc_records_set_bound` | spatial / spatial.rs |
| `Records::spatial_key` | `rc_records_spatial_key` | spatial / spatial.rs |
| `Records::update_clip` | `rc_records_update_clip` | records / clip.rs |
| `Records::update_payload` | `rc_records_update_payload` | producer / producer/sync.rs |
| `Records::vertices` | `rc_records_vertices` | producer / producer/sync.rs |
| `Records::view` | `rc_records_view` | producer / producer/sync.rs |
| `Records::wait_for_ready` | `rc_records_wait_for_ready` | arrival / arrival.rs |
| `Registrar::array` | `rc_registrar_array` | producer / producer/registrar.rs |
| `Registrar::back_to_front` | `rc_registrar_back_to_front` | producer / producer/registrar.rs |
| `Registrar::bound` | `rc_registrar_bound` | spatial / spatial.rs |
| `Registrar::clipping` | `rc_registrar_clipping` | producer / producer/registrar.rs |
| `Registrar::comparison_sampler` | `rc_registrar_comparison_sampler` | assets / registrar_samplers.rs |
| `Registrar::deadline` | `rc_registrar_deadline` | producer / producer/registrar.rs |
| `Registrar::depth_passes` | `rc_registrar_depth_passes` | producer / producer/registrar.rs |
| `Registrar::depth_targets` | `rc_registrar_depth_targets` | producer / producer/registrar.rs |
| `Registrar::displayed_tick` | `rc_registrar_displayed_tick` | producer / time.rs |
| `Registrar::frame_buffer` | `rc_registrar_frame_buffer` | device / buffers.rs |
| `Registrar::geometry` | `rc_registrar_geometry` | producer / producer/registrar.rs |
| `Registrar::geometry_capacity` | `rc_registrar_geometry_capacity` | arrival / arrival.rs |
| `Registrar::lit` | `rc_registrar_lit` | producer / producer/registrar.rs |
| `Registrar::look` | `rc_registrar_look` | producer / producer/registrar.rs |
| `Registrar::mip_array` | `rc_registrar_mip_array` | producer / producer/registrar.rs |
| `Registrar::mip_texture` | `rc_registrar_mip_texture` | producer / producer/registrar.rs |
| `Registrar::multi_post` | `rc_registrar_multi_post` | producer / producer/registrar.rs |
| `Registrar::name` | `rc_registrar_name` | producer / producer/registrar.rs |
| `Registrar::named_look` | `rc_registrar_named_look` | producer / producer/registrar.rs |
| `Registrar::passes` | `rc_registrar_passes` | producer / producer/registrar.rs |
| `Registrar::payload` | `rc_registrar_payload` | producer / producer/registrar.rs |
| `Registrar::payload_record` | `rc_registrar_payload_record` | arrival / arrival.rs |
| `Registrar::pending_pictures` | `rc_registrar_pending_pictures` | arrival / arrival.rs |
| `Registrar::pipeline` | `rc_registrar_pipeline` | producer / producer/registrar.rs |
| `Registrar::pipeline_for` | `rc_registrar_pipeline_for` | producer / producer/registrar.rs |
| `Registrar::pixel_view` | `rc_registrar_pixel_view` | producer / producer/registrar.rs |
| `Registrar::pose_order` | `rc_registrar_pose_order` | producer / producer/registrar.rs |
| `Registrar::pose_order_y` | `rc_registrar_pose_order_y` | producer / producer/registrar.rs |
| `Registrar::poses` | `rc_registrar_poses` | producer / producer/registrar.rs |
| `Registrar::post` | `rc_registrar_post` | producer / producer/registrar.rs |
| `Registrar::post_steps` | `rc_registrar_post_steps` | producer / producer/registrar.rs |
| `Registrar::records_selection` | `rc_registrar_records_selection` | producer / producer/registrar.rs |
| `Registrar::report_rejections` | `rc_registrar_report_rejections` | producer / producer/registrar.rs |
| `Registrar::sampler` | `rc_registrar_sampler` | assets / registrar_samplers.rs |
| `Registrar::sampler_address` | `rc_registrar_sampler_address` | assets / registrar_samplers.rs |
| `Registrar::sampler_anisotropic` | `rc_registrar_sampler_anisotropic` | assets / registrar_samplers.rs |
| `Registrar::scene_pipeline` | `rc_registrar_scene_pipeline` | producer / producer/registrar.rs |
| `Registrar::shader` | `rc_registrar_shader` | producer / producer/registrar.rs |
| `Registrar::shader_part` | `rc_registrar_shader_part` | producer / producer/registrar.rs |
| `Registrar::shader_part_named` | `rc_registrar_shader_part_named` | producer / producer/registrar.rs |
| `Registrar::spatial_cull` | `rc_registrar_spatial_cull` | spatial / spatial.rs |
| `Registrar::texture` | `rc_registrar_texture` | producer / producer/registrar.rs |
| `Renderer::add` | `rc_renderer_add` | sync / renderer.rs |
| `Renderer::advance` | `rc_renderer_advance` | sync / renderer/sync.rs |
| `Renderer::advance_around` | `rc_renderer_advance_around` | sync / renderer/sync.rs |
| `Renderer::asset_ready` | `rc_renderer_asset_ready` | arrival / arrival.rs |
| `Renderer::blended_work` | `rc_renderer_blended_work` | sync / renderer.rs |
| `Renderer::capabilities` | `rc_renderer_capabilities` | sync / renderer.rs |
| `Renderer::check_view_pixels` | `rc_renderer_check_view_pixels` | passes / pixel.rs |
| `Renderer::commit_shader_keys` | `rc_renderer_commit_shader_keys` | keys / keyed.rs |
| `Renderer::counters` | `rc_renderer_counters` | sync / renderer.rs |
| `Renderer::for_post` | `rc_renderer_for_post` | sync / renderer.rs |
| `Renderer::forget` | `rc_renderer_forget` | sync / renderer/sync.rs |
| `Renderer::forget_with_changes` | `rc_renderer_forget_with_changes` | sync / renderer/sync.rs |
| `Renderer::frame` | `rc_renderer_frame` | frame / frame.rs |
| `Renderer::frame_lit_scheduled` | `rc_renderer_frame_lit_scheduled` | passes / phases.rs |
| `Renderer::frame_scheduled` | `rc_renderer_frame_scheduled` | frame / frame.rs |
| `Renderer::inject` | `rc_renderer_inject` | sync / renderer.rs |
| `Renderer::install_shader_keys` | `rc_renderer_install_shader_keys` | sync / renderer.rs |
| `Renderer::keep_all` | `rc_renderer_keep_all` | spatial / spatial.rs |
| `Renderer::layer_bound` | `rc_renderer_layer_bound` | assets / layers.rs |
| `Renderer::layer_bound_now` | `rc_renderer_layer_bound_now` | assets / layers.rs |
| `Renderer::layer_queue_capacity` | `rc_renderer_layer_queue_capacity` | assets / layers.rs |
| `Renderer::lazy_pipeline_visits` | `rc_renderer_lazy_pipeline_visits` | device / gpu/pipelines.rs |
| `Renderer::light` | `rc_renderer_light` | sync / renderer.rs |
| `Renderer::lit` | `rc_renderer_lit` | sync / renderer.rs |
| `Renderer::materialize_pipelines` | `rc_renderer_materialize_pipelines` | keys / keyed.rs |
| `Renderer::msaa` | `rc_renderer_msaa` | sync / renderer.rs |
| `Renderer::msaa_encoded_probes` | `rc_renderer_msaa_encoded_probes` | device / gpu/msaa.rs |
| `Renderer::msaa_visits` | `rc_renderer_msaa_visits` | device / gpu/msaa.rs |
| `Renderer::new` | `rc_renderer_new` | sync / renderer.rs |
| `Renderer::pass_target_view` | `rc_renderer_pass_target_view` | passes / phases.rs |
| `Renderer::pending_buffers` | `rc_renderer_pending_buffers` | arrival / arrival.rs |
| `Renderer::pending_scopes` | `rc_renderer_pending_scopes` | arrival / arrival.rs |
| `Renderer::pipeline_hints` | `rc_renderer_pipeline_hints` | device / gpu/pipelines.rs |
| `Renderer::pixel_view` | `rc_renderer_pixel_view` | passes / pixel.rs |
| `Renderer::pixel_view_comparisons` | `rc_renderer_pixel_view_comparisons` | passes / pixel.rs |
| `Renderer::pixel_view_probes` | `rc_renderer_pixel_view_probes` | passes / pixel.rs |
| `Renderer::prepare_shader_keys` | `rc_renderer_prepare_shader_keys` | keys / keyed.rs |
| `Renderer::rebuild` | `rc_renderer_rebuild` | sync / renderer/sync.rs |
| `Renderer::rebuild_for` | `rc_renderer_rebuild_for` | device / gpu.rs |
| `Renderer::record_selections` | `rc_renderer_record_selections` | keys / keyed.rs |
| `Renderer::record_view_geometry` | `rc_renderer_record_view_geometry` | assets / records/geometry.rs |
| `Renderer::report` | `rc_renderer_report` | frame / frame/report.rs |
| `Renderer::report_scheduled` | `rc_renderer_report_scheduled` | frame / frame/report.rs |
| `Renderer::requires_pixel_clear` | `rc_renderer_requires_pixel_clear` | keys / keyed.rs |
| `Renderer::retire` | `rc_renderer_retire` | frame / frame/report.rs |
| `Renderer::retire_resized_view_target` | `rc_renderer_retire_resized_view_target` | frame / frame/report.rs |
| `Renderer::retire_view_target` | `rc_renderer_retire_view_target` | frame / frame/report.rs |
| `Renderer::seed_named_target_lookup` | `rc_renderer_seed_named_target_lookup` | device / gpu/named.rs |
| `Renderer::seed_sampling_group_lookup` | `rc_renderer_seed_sampling_group_lookup` | device / gpu/named.rs |
| `Renderer::seed_wait_snapshot` | `rc_renderer_seed_wait_snapshot` | arrival / arrival.rs |
| `Renderer::selections` | `rc_renderer_selections` | sync / renderer.rs |
| `Renderer::set_bounds` | `rc_renderer_set_bounds` | spatial / spatial.rs |
| `Renderer::set_target_format` | `rc_renderer_set_target_format` | sync / renderer.rs |
| `Renderer::set_zero_base_instance` | `rc_renderer_set_zero_base_instance` | sync / renderer.rs |
| `Renderer::shader_keys` | `rc_renderer_shader_keys` | sync / renderer.rs |
| `Renderer::shader_origin` | `rc_renderer_shader_origin` | keys / keyed.rs |
| `Renderer::shader_table` | `rc_renderer_shader_table` | sync / renderer.rs |
| `Renderer::shaders` | `rc_renderer_shaders` | sync / renderer.rs |
| `Renderer::single` | `rc_renderer_single` | assets / records/geometry.rs |
| `Renderer::sync` | `rc_renderer_sync` | sync / renderer/sync.rs |
| `Renderer::sync_view` | `rc_renderer_sync_view` | sync / renderer/world.rs |
| `Renderer::target_format` | `rc_renderer_target_format` | sync / renderer.rs |
| `Renderer::track_view_geometry` | `rc_renderer_track_view_geometry` | assets / records/geometry.rs |
| `Renderer::try_add` | `rc_renderer_try_add` | sync / renderer.rs |
| `Renderer::unlight` | `rc_renderer_unlight` | passes / lit.rs |
| `Renderer::unlit` | `rc_renderer_unlit` | passes / lit.rs |
| `Renderer::upload` | `rc_renderer_upload` | assets / layers.rs |
| `Renderer::view_epoch` | `rc_renderer_view_epoch` | sync / renderer/world.rs |
| `Renderer::view_matrix` | `rc_renderer_view_matrix` | passes / phases.rs |
| `Renderer::wants_frame` | `rc_renderer_wants_frame` | frame / frame/report.rs |
| `Renderer::write_indices` | `rc_renderer_write_indices` | arrival / arrival.rs |
| `Renderer::write_layer` | `rc_renderer_write_layer` | assets / layers.rs |
| `Renderer::write_layer_mip` | `rc_renderer_write_layer_mip` | assets / layers.rs |
| `Renderer::write_payload` | `rc_renderer_write_payload` | arrival / arrival.rs |
| `Renderer::write_vertices` | `rc_renderer_write_vertices` | arrival / arrival.rs |
| `Renderer::writing` | `rc_renderer_writing` | assets / layers.rs |
| `Reported::capacity` | `rc_reported_capacity` | frame / report.rs |
| `Reported::each` | `rc_reported_each` | frame / report.rs |
| `Reported::each_effect` | `rc_reported_each_effect` | frame / report.rs |
| `Reported::each_many` | `rc_reported_each_many` | frame / report.rs |
| `Reported::frame_time` | `rc_reported_frame_time` | frame / report.rs |
| `Reported::phase` | `rc_reported_phase` | frame / report.rs |
| `Reported::reject` | `rc_reported_reject` | frame / report.rs |
| `Reported::tick` | `rc_reported_tick` | frame / report.rs |
| `Reported::view` | `rc_reported_view` | frame / report.rs |
| `Row::new` | `rc_row_new` | keys / keys.rs |
| `ScheduledPass::camera` | `rc_scheduled_pass_camera` | schedule / schedule.rs |
| `ScheduledPass::clear` | `rc_scheduled_pass_clear` | schedule / schedule.rs |
| `ScheduledPass::clear_only` | `rc_scheduled_pass_clear_only` | schedule / schedule.rs |
| `ScheduledPass::color` | `rc_scheduled_pass_color` | schedule / schedule.rs |
| `ScheduledPass::color_only` | `rc_scheduled_pass_color_only` | schedule / schedule.rs |
| `ScheduledPass::depth_from` | `rc_scheduled_pass_depth_from` | schedule / schedule.rs |
| `ScheduledPass::depth_only` | `rc_scheduled_pass_depth_only` | schedule / schedule.rs |
| `ScheduledPass::effect` | `rc_scheduled_pass_effect` | schedule / schedule.rs |
| `ScheduledPass::effect_ordinal` | `rc_scheduled_pass_effect_ordinal` | schedule / schedule.rs |
| `ScheduledPass::encoded_only` | `rc_scheduled_pass_encoded_only` | schedule / schedule.rs |
| `ScheduledPass::named` | `rc_scheduled_pass_named` | schedule / schedule.rs |
| `ScheduledPass::reads` | `rc_scheduled_pass_reads` | schedule / schedule.rs |
| `ScheduledPass::screen` | `rc_scheduled_pass_screen` | schedule / schedule.rs |
| `ScheduledPass::step` | `rc_scheduled_pass_step` | schedule / schedule.rs |
| `ScheduledPass::target` | `rc_scheduled_pass_target` | schedule / schedule.rs |
| `ScheduledPass::tile` | `rc_scheduled_pass_tile` | schedule / schedule.rs |
| `Shader::assemble` | `rc_shader_assemble` | keys / shader.rs |
| `Shader::assemble_with_time` | `rc_shader_assemble_with_time` | keys / shader.rs |
| `Shader::line` | `rc_shader_line` | keys / shader.rs |
| `ShaderKeys::decode` | `rc_shader_keys_decode` | keys / keys.rs |
| `ShaderKeys::encode` | `rc_shader_keys_encode` | keys / keys.rs |
| `ShaderKeys::key` | `rc_shader_keys_key` | keys / keys.rs |
| `ShaderSnippet::assemble` | `rc_shader_snippet_assemble` | keys / snippet.rs |
| `ShaderSnippet::assemble_seeded` | `rc_shader_snippet_assemble_seeded` | keys / snippet.rs |
| `ShaderSnippet::blend` | `rc_shader_snippet_blend` | keys / snippet.rs |
| `ShaderSnippet::digest` | `rc_shader_snippet_digest` | keys / snippet.rs |
| `ShaderSnippet::fields` | `rc_shader_snippet_fields` | keys / snippet.rs |
| `ShaderSnippet::keyed` | `rc_shader_snippet_keyed` | keys / snippet.rs |
| `ShaderSnippet::module` | `rc_shader_snippet_module` | keys / snippet.rs |
| `ShaderSnippet::new` | `rc_shader_snippet_new` | keys / snippet.rs |
| `ShaderSnippet::pack` | `rc_shader_snippet_pack` | keys / snippet.rs |
| `ShaderSnippet::source` | `rc_shader_snippet_source` | keys / snippet.rs |
| `StepPipelines::insert` | `rc_step_pipelines_insert` | producer / producer.rs |
| `TableBuilder::insert` | `rc_table_builder_insert` | keys / keys.rs |
| `TableBuilder::merge` | `rc_table_builder_merge` | keys / keys.rs |
| `TableBuilder::table` | `rc_table_builder_table` | keys / keys.rs |
| `ViewMath::camera_translation` | `rc_view_build words 22..25` | values / view.rs |
| `ViewMath::matrix` | `rc_view_build words 0..16` | values / view.rs |
| `ViewMath::of` | `rc_view_build` | values / view.rs |
| `ViewMath::phase` | `RcViewMath.phase` | values / view.rs |
| `ViewMath::project` | `rc_view_project` | values / view.rs |
| `ViewMath::project_2d` | `rc_view_project` | values / view.rs |
| `ViewMath::project_2d_pair` | `rc_view_project` | values / view.rs |
| `ViewMath::size` | `RcViewMath.width / height` | values / view.rs |
| `ViewMath::snapping` | `rc_view_build word 25` | values / view.rs |
| `ViewMath::viewport` | `rc_view_build words 16..20` | values / view.rs |
| `Registrar::shader_baked` | `rc_registrar_shader_baked` | keys / baked.rs |

### Fields and alternatives

Field lists correspond positionally. A table index borrows the owning
row or span. Optional payloads include the presence flag in the schema.
Color and matrix values use raw words, tint and bars use packed RGBA8.
The complete payload layouts are in types.lsrk.

| Rust item | Rust fields or variants | K fields or tags |
|---|---|---|
| `Batch` | `pipeline, counted, geometry, range, base_vertex, keys` | pipeline, counted+repetitions, geometry, first+count, base_vertex, keys_start+keys_end |
| `Blend` | `Opaque` | tag 0 |
| `Blend` | `Alpha` | tag 1 |
| `Blend` | `Add` | tag 2 |
| `Capacity` | `producer, code, used, peak, capacity, refused` | producer, code, used, peak, capacity, refused |
| `Draw` | `sort, payload, words, poses, clip, ordered_by_pose` | sort, payload, words0+words1, poses, clip, flags bit 4 |
| `EffectReport` | `name, parameters` | name, parameters |
| `FieldBlend` | `Blend` | tag 0 |
| `FieldBlend` | `Step` | tag 1 |
| `FrameAt` | `view, camera, pixels, tick, phase` | view, camera, width+height, tick, phase |
| `LookReport` | `tick, phase, pixels, seen, particles, rejected` | tick, phase, width+height, seen, particles, rejected |
| `LookReport` | `capacities, effects, totals` | capacities, effects, totals |
| `ParameterReport` | `name, stepped, value` | name, stepped, v0..v3 |
| `PassCamera` | `View` | tag 0 |
| `PassCamera` | `Matrix` | tag 1 |
| `PassCamera` | `Screen` | tag 2 |
| `PassTarget` | `View` | tag 0 |
| `PassTarget` | `Depth` | tag 1 |
| `PassTarget` | `Color` | tag 2 |
| `PassTarget` | `Linear` | tag 3 |
| `Pipeline` | `role, vertex, fragment, layout, procedural, blend` | role, vertex, fragment, layout, procedural, blend |
| `Pipeline` | `depth_write, samples, linear, cull_back` | depth_write, samples+sample_count, linear, cull_back |
| `PixelView` | `virtual_size, integer_scale, bars, snapping` | width+height, integer_scale, bars, snapping |
| `Place` | `0` | pose |
| `Placed` | `rect, depth, layer, tint` | x+y+width+height, depth, layer, tint |
| `Posed` | `owner, record, payload, pose` | owner, record, payload, pose |
| `Record` | `pose, payload, words, poses, sort, clip` | pose, payload, words0+words1, poses, sort, clip |
| `Record` | `count` | count |
| `Rejected` | `owner, producer, overlay, reason` | owner, producer, overlay, reason |
| `RenderCounters` | `geometry_scope_probes, geometry_user_set_ops, geometry_user_visits, geometry_user_sets, forget_visits, target_visits` | geometry_scope_probes, geometry_user_set_ops, geometry_user_visits, geometry_user_sets0..1, forget_visits, target_visits |
| `RenderCounters` | `drawn_pose_admissions, arrival_work, bytes_uploaded, poses_written, pose_rows_visited, producer_pose_visits` | drawn_pose_admissions, arrival_work0..2, bytes_uploaded, poses_written, pose_rows_visited, producer_pose_visits |
| `RenderCounters` | `producer_pose_probes, order_keys_evaluated, order_entries_written, record_key_comparisons, record_uses_counted, pose_set_visits` | producer_pose_probes, order_keys_evaluated, order_entries_written, record_key_comparisons, record_uses_counted, pose_set_visits |
| `RenderCounters` | `pose_set_lookups, pose_mirror_writes, logical_pose_writes, free_run_steps, records_written, records_removed` | pose_set_lookups, pose_mirror_writes, logical_pose_writes, free_run_steps, records_written, records_removed |
| `RenderCounters` | `payloads_written, payloads_live, frame_bytes, arenas_grown, draws, passes` | payloads_written, payloads_live, frame_bytes, arenas_grown, draws, passes |
| `RenderCounters` | `named_targets_made, named_targets_released, named_targets_visited, sampling_group_comparisons, layer_bytes` | named_targets_made, named_targets_released, named_targets_visited, sampling_group_comparisons0..1, layer_bytes |
| `RenderFault` | `ArrivalOwnProducerOnly` | tag 1 |
| `RenderFault` | `ArrivalIdleScan` | tag 2 |
| `RenderFault` | `ArrivalReadsWorld` | tag 3 |
| `RenderFault` | `ArrivalWaitRetained` | tag 4 |
| `RenderFault` | `CountPlanningScan` | tag 5 |
| `RenderFault` | `BreakNotifiesEveryPose` | tag 6 |
| `RenderFault` | `ValidateDeclinedCount` | tag 7 |
| `RenderFault` | `UploadWhole` | tag 8 |
| `RenderFault` | `StalePose` | tag 9 |
| `RenderFault` | `InstanceTakesEntitySlot` | tag 10 |
| `RenderFault` | `OverlayOfEveryView` | tag 11 |
| `RenderFault` | `AddressInFrame` | tag 12 |
| `RenderFault` | `Unsorted` | tag 13 |
| `RenderFault` | `RebuildKeepsHandles` | tag 14 |
| `RenderFault` | `KeepsRemovedPose` | tag 15 |
| `RenderFault` | `CountsPresents` | tag 16 |
| `RenderFault` | `AdvanceUnread` | tag 17 |
| `RenderFault` | `AllViewsOne` | tag 18 |
| `RenderFault` | `RetireKeeps` | tag 19 |
| `RenderFault` | `OrderToItsEnd` | tag 20 |
| `RenderFault` | `OverlayReadWhole` | tag 21 |
| `RenderFault` | `PassFromViewCamera` | tag 22 |
| `RenderFault` | `DepthOnlyDry` | tag 23 |
| `RenderFault` | `DepthUntested` | tag 24 |
| `RenderFault` | `LinearBreakSearch` | tag 25 |
| `RenderFault` | `BlendIgnored` | tag 26 |
| `RenderFault` | `OwnPosesSnap` | tag 27 |
| `RenderFault` | `ViewsRunOnce` | tag 28 |
| `RenderFault` | `ForgetKeeps` | tag 29 |
| `RenderFault` | `ViewMirrored` | tag 30 |
| `RenderFault` | `SharedDepth` | tag 31 |
| `RenderFault` | `ReadsTwoMatrices` | tag 32 |
| `RenderFault` | `PassNamesIgnored` | tag 33 |
| `RenderFault` | `ReportFixedSchedule` | tag 34 |
| `RenderFault` | `UncheckedAllocation` | tag 35 |
| `RenderFault` | `SharedAsleep` | tag 36 |
| `RenderFault` | `RemovedSpans` | tag 37 |
| `RenderFault` | `PayloadNotUploaded` | tag 38 |
| `RenderFault` | `FrameWhole` | tag 39 |
| `RenderFault` | `PrepareBeforeCheck` | tag 40 |
| `RenderFault` | `TargetAliases` | tag 41 |
| `RenderFault` | `OverlayWakesAll` | tag 42 |
| `RenderFault` | `TieBySlot` | tag 43 |
| `RenderFault` | `PoseScan` | tag 44 |
| `RenderFault` | `AddAlphaChanges` | tag 45 |
| `RenderFault` | `PhysicalPoseComparison` | tag 46 |
| `RenderFault` | `SharedPoseList` | tag 47 |
| `RenderFault` | `ProbeEveryMover` | tag 48 |
| `RenderFault` | `AllocatingPoseSets` | tag 49 |
| `RenderFault` | `EvaluatePoseBeforeLook` | tag 50 |
| `RenderFault` | `DensePoseSets` | tag 51 |
| `RenderFault` | `ScanFreeRuns` | tag 52 |
| `RenderFault` | `AllocateSort` | tag 53 |
| `RenderFault` | `PoseRunSlotBySlot` | tag 54 |
| `RenderFault` | `OmitMapWriteLookups` | tag 55 |
| `RenderFault` | `ExtraPoseLookup` | tag 56 |
| `RenderFault` | `PoseRunRepeatsFirst` | tag 57 |
| `RenderFault` | `SearchChangedLook` | tag 58 |
| `RenderFault` | `RecordKeySearch` | tag 59 |
| `RenderFault` | `RenameUnchanged` | tag 60 |
| `RenderFault` | `PixelOptionsAsleep` | tag 61 |
| `RenderFault` | `KeysFromMap` | tag 62 |
| `RenderFault` | `ArenaUnreserved` | tag 63 |
| `RenderFault` | `ArenaShared` | tag 64 |
| `RenderFault` | `PostSkipped` | tag 65 |
| `RenderFault` | `PostReversed` | tag 66 |
| `RenderFault` | `PostTargetsEveryFrame` | tag 67 |
| `RenderFault` | `PostAlwaysWantsFrame` | tag 68 |
| `RenderFault` | `PostSweepEveryFrame` | tag 69 |
| `RenderFault` | `PostInputsAllocateBeforeCompare` | tag 70 |
| `RenderFault` | `CachedOwnerPose` | tag 71 |
| `RenderFault` | `PoseUploadPerRow` | tag 72 |
| `RenderFault` | `PosePresencePerRow` | tag 73 |
| `RenderFault` | `PoseAllocatorPerRow` | tag 74 |
| `RenderFault` | `PoseOrderEveryMove` | tag 75 |
| `RenderFault` | `UncountedPoseAbsences` | tag 76 |
| `RenderFault` | `UncountedPoseReads` | tag 77 |
| `RenderFault` | `PoseDenseAllPresent` | tag 78 |
| `RenderFault` | `StaleOwnerGeneration` | tag 79 |
| `RenderFault` | `LayerWriteWhole` | tag 80 |
| `RenderFault` | `RebuildAsksNobody` | tag 81 |
| `RenderFault` | `LayerEpochStill` | tag 82 |
| `RenderFault` | `LayerRowFirst` | tag 83 |
| `RenderFault` | `LayerQueueShrinks` | tag 84 |
| `RenderFault` | `RebuildWholeRows` | tag 85 |
| `RenderFault` | `BlendedUnsorted` | tag 86 |
| `RenderFault` | `BlendedEachFrame` | tag 87 |
| `RenderFault` | `BlendedSpansCloned` | tag 88 |
| `RenderFault` | `BlendedKeptAcrossWrap` | tag 89 |
| `RenderFault` | `BlendedWrapEachFrame` | tag 90 |
| `RenderFault` | `RekeyUnrevised` | tag 91 |
| `RenderFault` | `RevisionNearItsLimit` | tag 92 |
| `RenderFault` | `BreakMarksOnly` | tag 93 |
| `RenderFault` | `BreakSecondTraversal` | tag 94 |
| `RenderFault` | `OverlayKeepsHistory` | tag 95 |
| `RenderFault` | `RetainedMirrorTails` | tag 96 |
| `RenderFault` | `FrameBufferShared` | tag 97 |
| `RenderFault` | `FramePoseNowOnly` | tag 98 |
| `RenderFault` | `FramePoseRaw` | tag 99 |
| `RenderFault` | `FrameMotionIgnored` | tag 100 |
| `RenderFault` | `UnlitDropped` | tag 101 |
| `RenderFault` | `LitPostUnchecked` | tag 102 |
| `RenderFault` | `TextForKeys` | tag 103 |
| `RenderFault` | `CameraCullsShadows` | tag 104 |
| `RenderFault` | `BlendedStorageTie` | tag 105 |
| `RenderFault` | `CullCurrentCellOnly` | tag 106 |
| `RenderFault` | `ScanGeometryScopes` | tag 107 |
| `RenderFault` | `GeometryUserSet` | tag 108 |
| `RenderFault` | `GeometryUsersRebuilt` | tag 109 |
| `RenderFault` | `GeometryUserSetKept` | tag 110 |
| `RenderFault` | `ForgetWalksPeers` | tag 111 |
| `RenderFault` | `MsaaKeptBySize` | tag 112 |
| `RenderFault` | `MsaaDepthKept` | tag 113 |
| `RenderFault` | `MsaaScansViews` | tag 114 |
| `RenderFault` | `LazyPipelineScan` | tag 115 |
| `RenderFault` | `TrackingLeftToHost` | tag 116 |
| `RenderFault` | `TrackingFromEveryGeometry` | tag 117 |
| `RenderFault` | `RetargetInPlace` | tag 118 |
| `RenderFault` | `EncodedPassRescanned` | tag 119 |
| `RenderFault` | `ScheduledSkipsDepthMerge` | tag 120 |
| `RenderFault` | `TileViewportSkipped` | tag 121 |
| `RenderFault` | `AtlasClearsEveryTile` | tag 122 |
| `RenderFault` | `HudUsesViewCamera` | tag 123 |
| `RenderFault` | `HudTestsDepth` | tag 124 |
| `RenderFault` | `HudIgnoresClip` | tag 125 |
| `Role` | `Color` | tag 0 |
| `Role` | `DepthOnly` | tag 1 |
| `Row` | `key, text` | key, text |
| `Sampled` | `Color` | tag 0 |
| `Sampled` | `Depth` | tag 1 |
| `ScheduledPass` | `name, role, camera, target, clear_color, clear_depth` | name, role, camera+matrix, target+target_name+width+height, has_color+red+green+blue+alpha, clear_depth |
| `ScheduledPass` | `reads, depth_from, encoded_only, tile, clear_only` | reads+read_count, has_depth_from+depth_from+depth_name+depth_width+depth_height, encoded_only, has_tile+x+y+tile_width+tile_height, clear_only |
| `Seen` | `owner, producer, overlay, record, placed` | owner, producer, overlay, record, placed |
| `Selection` | `name, words` | name, words |
| `Shader` | `name, text` | name, text |
| `ShaderKeys` | `0` | root+count |
| `SnippetField` | `name, blend` | name, blend |
| `StepPipeline` | `color_only, filter_binding` | color_only, filter_binding |
| `Totals` | `records, draws, passes, bytes_uploaded` | records, draws, passes, bytes_uploaded |

## Mutation audit

Use the latest successful combined check's scratch folder to replay
the fault sample. Set WORK to the printed build directory, or for
storage use the directory printed at the start of WORK/storage.log.
From the crate directory, pass one implementation file to kmutate.
For example, the schedule probe uses the following command with the
absolute WORK directory inherited by child processes.

```sh
kmutate schedule/projection.lsrk --root . --jobs 1 --run 'python3 oracle/mutate.py schedule "$WORK"'
```

For other groups pass the group name as the first argument. WORK
is the first scratch directory from the corresponding group log.
Keep the same seed and 40 changes per file for comparison. The
ordinary combined check independently runs the directed mutations
with the replay backend selected by each oracle. See [the survivor log](mutation-survivors.tsv)
for every passing change and its equivalent behavior.

## Shader keys

See the [keys ledger](keys/coverage.csv) and [interface notes](keys/README.md).
The original native tests and the delivery object and golden-selection
probe use separate K joins. Shipping Rust remains the default.

## Full frame measurement

The bench mode also runs the release fault gate experiment in
[delivery.py](oracle/schedule/delivery.py) and restores the benchmark
overlay afterward. It builds a separate Rust query control and checks
all 128 single-bit inputs, 130 tag values and both switch settings.
See [the study](research.md#full-frame-timing-and-gate-experiment) for
the measured scope, raw samples and decision. The experiment never
changes a renderer used in correctness testing.

For the model-limit negative control run
`python3 oracle/adapter/model_mutation.py "$WORK"` after a root
check. The script builds a fresh scratch copy missing only the fault
switch in the joined K guard. It requires the seeded case to fail
at its catch_unwind assertion and the positive case to pass with
device output. The vendor source stays unchanged.

## Early returns

The integrated suite trace and [direct probes](oracle/adapter/direct.rs)
are separate. The former requires a failing positive test after
suppressing the successful K call. The latter covers binding entries
that the traced programs did not reach, including the default constant.
It uses the same K archive and generated binding with checked-in Rust
vectors for capabilities, layer bounds, lighting receipts and shader
origins. It also checks the membership and tile boundaries. After
the unmodified probe succeeds, each suppressed call must fail in its
own process. These probes add no original Rust test cases.
