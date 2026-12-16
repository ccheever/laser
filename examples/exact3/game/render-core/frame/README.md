# Frame, schedule validation and look reports

The [group plan](../PLAN.md) assigns state and publication. This is the
interface inventory at the Exact3 pin. Names in the tables are destinations,
including unimplemented operations. [Coverage](coverage.csv) records actual
ownership by Rust file. The joined module provides the public facade.
Rust retains the non-exhaustive types, feature gates, trait implementations,
and compile-fail examples. No separate state belongs to lib.rs.

## Public facade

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

## Frame operations

| Rust method | K operation | Owner / source |
|---|---|---|
| `LookReport::virtual_rect` | `rc_look_report_virtual_rect` | frame / frame/report.rs |
| `Placed::layer` | `rc_placed_layer` | frame / report.rs |
| `Placed::new` | `rc_placed_new` | frame / report.rs |
| `Placed::tint` | `rc_placed_tint` | frame / report.rs |
| `Posed::bone` | `rc_posed_bone` | frame / report.rs |
| `Posed::pair` | `rc_posed_pair` | frame / report.rs |
| `Renderer::frame` | `rc_renderer_frame` | frame / frame.rs |
| `Renderer::frame_scheduled` | `rc_renderer_frame_scheduled` | frame / frame.rs |
| `Renderer::report` | `rc_renderer_report` | frame / frame/report.rs |
| `Renderer::report_scheduled` | `rc_renderer_report_scheduled` | frame / frame/report.rs |
| `Renderer::retire` | `rc_renderer_retire` | frame / frame/report.rs |
| `Renderer::retire_resized_view_target` | `rc_renderer_retire_resized_view_target` | frame / frame/report.rs |
| `Renderer::retire_view_target` | `rc_renderer_retire_view_target` | frame / frame/report.rs |
| `Renderer::wants_frame` | `rc_renderer_wants_frame` | frame / frame/report.rs |
| `Reported::capacity` | `rc_reported_capacity` | frame / report.rs |
| `Reported::each` | `rc_reported_each` | frame / report.rs |
| `Reported::each_effect` | `rc_reported_each_effect` | frame / report.rs |
| `Reported::each_many` | `rc_reported_each_many` | frame / report.rs |
| `Reported::frame_time` | `rc_reported_frame_time` | frame / report.rs |
| `Reported::phase` | `rc_reported_phase` | frame / report.rs |
| `Reported::reject` | `rc_reported_reject` | frame / report.rs |
| `Reported::tick` | `rc_reported_tick` | frame / report.rs |
| `Reported::view` | `rc_reported_view` | frame / report.rs |

| Internal Rust item or loan | K representation and owner |
|---|---|
| Writer::push, arena, write, upload, destroy | RcWriter command and byte prefixes belong to the unpublished frame. Device retains typed resources. |
| Gpu::key, whole, extent | RcTargetKey, buffer binding and RcExtent borrow a device generation. |
| PlainFrame, PLAIN, Facts, Stamp | Renderer lends a seat, math, post policy and immutable pass schedule. The seat publishes RcStamp and its arena high water after present. |
| Plan, CheckedBatch::emits, has_draws | Frame owns RcPlan subranges and temporary batches. The producer owns its draw callback. |
| depth_ops, check_depth | rc_depth_ops and rc_depth_live borrow schedule identity flags. |
| check_colour_reads, Renderer::plan | Frame validates target lifetimes, pipeline matches and read order before upload. |
| ParticlePlace | RcParticlePlace belongs to the report, keyed by insertion position in seen. |
| Reported, Posed | Producers borrow one scope and the drawn mirror prefix. The store owns poses, owners and payload bytes until the callback returns. |
| LookReport, Totals, Seen, Rejected, Capacity, EffectReport, ParameterReport | Report owns output rows and totals, released together. Producer returns projection and effect values. |

The frame never owns the simulation, a live device handle, a producer, or
an owner key. No borrowed address survives a call. Rust still supplies the
objects and callbacks where the provider has no K representation. The
existing ABI calls rc_virtual_rect, rc_report_tick, rc_report_bone,
rc_frame_wants and rc_retire_action implement parts of the named methods.

## Differential and integration

With the lane environment sourced, run `./check.sh` here. It checks
the group, calls the production join and overlay in scratch, runs
render-core, 2d and scenario, and verifies the cached mutation sweep.
When the lead sets `RC_JOIN_CHECK=1`, the shared driver supplies the
integrated check. Use `./check.sh sweep` for changes to the nine
sources.order files or their bound inputs. Use `./check.sh sweep NAME`
for one changed contract consumer, where NAME is state, reporting,
planning or payloads. The check verifies the unchanged caches. Use
`./check.sh build` for Lean verification with no Rust tree and
`./check.sh bench` for the release depth scan. Build artifacts live
under CARGO_TARGET_DIR and LASER_CACHE_DIR. Set RUST_TREE to the
pinned checkout outside the lane environment.

The oracle runs the original depth
operations, shared-depth validation, multisample selection, settled
condition, arena append, draw builder and virtual rectangle. It
also checks compositional laws for the typed adapter decisions.
The 972 depth schedules cover five consecutive load, clear or
absent states with each seed and named-target combination. Each
schedule checks every position. A separate 648 rows cover shared
attachment lifetimes, invalidation and dimension mismatches.

The host lends the result of attachment identity comparisons for
one schedule. K determines the load and store from those flags.
The scratch is 32 stack bytes for a short schedule. Longer schedules
borrow a heap vector with one byte per pass. A stamp holds epochs,
settled bit and target index. The host retains the surface or texture
tag. The adapter lends initialized space for K to fill and retains
the Rust device command list until submission.

The crate's Rust docs include intentionally noncompiling examples.
The facade preserves those API boundaries. The suite's registration
test asks Bun about source paths. It provides no renderer input.

## Implemented boundaries

* K initializes the placement and edits the raw tint and layer. The
  report cursor asks for a length, draw or report, then charges K
  totals. The callback and output owners remain in Rust.
* K validates targets and live colours, allocates a private colour
  arena and releases it on return. The adapter interns target names
  and lends the pass and read rows. Scope and batch lifetimes still
  belong to the producer and store.
* Admission checks, dispatch flags, dimension selection, the four
  read matrices and all base uniform bytes run in K. The shared K
  writer charges uploads. The host still allocates typed commands
  and owns the frame until submission. The shared seat generation
  follows sync reservation, publication and unwind. The K hook state
  holds the registration decisions through presentation.
* The companion build stages unchanged imports and combines the local
  consumer functions in one root. The Linux link step uses nm and ar to
  leave the storage objects in the production join. It exports the following calls.
  See [NOTES.md](NOTES.md) for missing provider operations.

| Rust caller | K consumer in contracts |
|---|---|
| Writer::arena, push, write and upload | rc_frame_reserve |
| Renderer::seat, read, drop guard and removal | rc_frame_take, rc_frame_publish, rc_frame_visible, rc_frame_forget |
| Renderer registration and dispatch | rc_frame_install_post, rc_frame_install_layers, rc_frame_actions |
| Renderer::report and report_scheduled | rc_frame_report_open |
| Plan, has_draws and pipeline input preparation | rc_frame_batch, rc_frame_plan_draws, rc_frame_prepare, rc_frame_inputs |
| Reported::each, each_effect and each_many | rc_frame_payload |

The standalone check compares failed test names, package counts and
skip notices against stock Rust whenever hardware is missing. Both
Cargo statuses and the whole-suite result remain in [evidence](evidence.json).
For every local K entry the integration check requires a passing case
to fail separately on a skipped call and a changed successful reply.
It records cases with only pre-device execution separately. The
standalone probe also checks both faults on the new bindings.
The [report](REPORT.md) distinguishes
the integrated slices from the missing GPU evidence.

## Scaffolding size

Excluding fixtures, logs and generated bindings, the local Rust
adapter templates total 339 lines. Overlay preparation and contract
linking add 335 Python lines. The reference, probe and benchmark total
348 Rust lines. Extraction, integration, mutation, test and memory
drivers add 682 Python lines. The K tests total 530 lines. The check
script adds 25 lines. These exclude the lead's harness and the
362 lines of production K plus 178 lines of contract consumers.
