# Producer and registration

Run `./check.sh` with the lane environment or the variables in PORTING.md.
It verifies this group's inventory and snapshot, replays 2,276 Rust vectors
and stages a disposable production join. `./check.sh bench` prints timing
and process memory samples for mip offsets. `./check.sh sweep` refreshes
the recorded kmutate results when their inputs change. See
[the handoff](NOTES.md) for provider staging and the line-count convention.

The stock and integrated runs include the original render-core and 2d
tests. On a machine missing Bun the checker compares the exact failed
case and error with stock and records an integration attempt. It awards
no rung 3 for this outcome. A different failure stops the check.
The local replay uses the parent group's Rust and K tooling in scratch. The
harness extracts the original decisions in scratch, with local
containers for fields the selected methods read. The Draw refusal
fixture replaces divergent panics with the corresponding branch
numbers. The integration uses the original refusal functions. The
slice bounds, stale epoch, bypass flag and cache combinations also
exercise private preconditions. No shader text or time splice code
is linked by the baked shader probe.

The root patches the producer API in a disposable workspace. The
host passes capabilities and identity into a two-word registration
lease. K selects the slot and reports stale access. The host keeps
the lifetime-bound mutable borrow. The data and callback boundaries
are listed for each source in coverage.csv.

## Shared registration

The header in [shared/registered.lsrk](../shared/registered.lsrk)
owns the renderer and slot identity and five registration options.
The renderer stores a separate [uniform state](../shared/binding.lsrk)
for all admitted producers. The first time request enables an extra
16 bytes in the shared writer. Only a requesting producer gets
the additional shader field and selection words. A failed admission
cannot change the writer. Rebuilding a device retains it.

The Rust glue holds the records returned by K, converts strings and
forwards the completed bytes to the GPU. It has no stored time
callback. The registration harness checks that suppressing the K
operations fails and that five valid but incorrect results also
fail the unmodified displayed_tick test.

## Public interface and ownership

See coverage.csv for verified paths and remaining host work. The renderer owns the session and all persistent registration storage.
The host lends the renderer exclusively during registration and owns foreign
Rust objects until their last callback. K never retains a reference to them.

| Rust surface | K counterpart and publication |
|---|---|
| Adding, new, add, capabilities | RcAdding, rc_adding_new, rc_adding_add, rc_adding_capabilities. The lease issues an add request to Renderer. Only the session can publish the slot. |
| Producer, into_boxed, register, sync, scene, schedule, view_moving, forget_view, frame, fit, draw, report, layer, step_pipelines | Host trait and renderer callback loans. RcRegistrationState identifies the producer. The callbacks borrow schedule, frame, store and device state from their groups. No general K trait object. |
| Producer::until | RcProducerCalls and rc_deadline_first/resume. K owns selection, the producer supplies the deadline. |
| PixelView, StepPipeline, StepPipelines, insert, get | RcPixelView, RcStepPipeline and RcStepPipelines. rc_step_pipelines_insert and rc_step_pipelines_get manage dense requirements. Pixel projection belongs to passes. |
| Role (Color, DepthOnly), Blend (Opaque, Alpha, Add), Sampled (Color, Depth), PRODUCER_GROUP, INPUT_GROUP | Pipeline and sample tags in declaration order. Group constants 1 and 2. |
| Pipeline, new, procedural, back_to_front, lazy, linear, fragment, blend, depth_write | RcPipeline, rc_pipeline_new and rc_producer_option. K sets descriptor fields. Host supplies strings, layout handles and the editable public facade. |
| Pipeline::depth_bias, cull_back, cull_front, samples, cull_mode, writes_depth | rc_pipeline_bias, rc_pipeline_faces, rc_pipeline_sample, rc_cull_mode, rc_writes_depth. Samples refer to immutable texture names. |
| GeometryId, PipelineId, PayloadId (index, len, is_empty), PoseRange (slot, len, is_empty) | RcGeometryId, RcPipelineId, RcPayloadId, RcPoseRange. Plain projections. Only the issuing store can resolve a live generation. |
| Registrar, name, look, named_look, payload, shader, records_selection | RcRegistrar construction loan. Host retains names, shader, record flag, stride and look type bindings. rc_slot_bind publishes look routes. |
| Registrar::poses, report_rejections, pose_order, pose_order_y, deadline, displayed_tick | rc_registration_set and rc_hook_install. Host lends the order function. K publishes uniform state after admission. |
| Registrar::pixel_view, shader_part, shader_part_named | rc_producer_pixel sets RcPixelDeclaration. Renderer installs it with the external uniform writer. rc_part_words emits selection parts. Host retains names. |
| Registrar::texture, mip_texture, array, mip_array, geometry | rc_mip_texture, rc_register_array, rc_mip_offset, rc_layer_install, rc_geometry_shape and rc_geometry_issue. RcGeometry stores the element count and resource slots. rc_producer_upload and rc_array_measure replace the stored constructors and length callbacks. Host lends image and geometry bytes to the device. |
| Registrar::pipeline, pipeline_for, scene_pipeline, passes | rc_pipeline_register, rc_pipeline_stage, rc_pipeline_target, rc_producer_draws. RcSceneBook and RcScenePair own the sorted variant table. rc_scene_append and rc_scene_linear publish and find pairs. rc_next_mip computes each side for uploads. Host lends names and resources. |
| Registrar::depth_passes, depth_targets, back_to_front, clipping | Schedule's rc_depth_targets_new and host admission and clip hooks. |
| Registrar::post, lit, multi_post, post_steps | RcPassHooks, rc_post_install, rc_post_multi and rc_post_actions. Registered holds the K tags. The consumer resolves the selected functions. |
| Changes, arrival, tick, previous_tick, starts_over, restart, breaks, changed_poses | RcChanges and rc_changes_restart. Host lends tick metadata, lifetime, world observation and moved rows. |
| Changes::pose, translation, of, ordered, OrderedChange, key, pair | RcOrderedChange, RcLookRow, rc_pose_source, rc_look_row, rc_changes_of and rc_ordered_change_pair. Host lends typed LookChange, Owner, Pose and iterator results. |
| Draw, new, words, count, told_pose, ordered_by_pose, payload, poses, clip, clip_id, Eq | RcDraw, frame's rc_draw_new and rc_draw_words, rc_draw_check. RcDrawSubscription and rc_draw_subscribe own repetitions, pose notification and the request for seam installation. Host supplies typed ids, equality and the mutable store. |
| Records, view, payload, payloads, payload_at, update_payload, free_payload | RcRecords, rc_records_payloads, rc_records_release, rc_sized, rc_token_owner, rc_run_offset, rc_sync_payload, rc_sync_users and shared payload leases. Borrow storage from records, lifetime and user lists from the session. |
| Records::record, set, remove, poses, pose, free_poses, vertices | rc_records_poses, rc_draw_part, rc_draw_check, rc_vertices_range, rc_token_owner, rc_run_offset and rc_sync_geometry. Records, poses and geometry retain ownership during the edit loan. |
| LookRow::key, order, value and Rows::new, push | RcLookRow, rc_look_row, rc_slot_find, rc_row_extent, rc_loan_push, rc_rows_push, rc_loan_group and rc_loan_shrink. K owns routes and group ranges in a flat buffer. Session loans the change values through sync. |
| Uniform, Write, splice_time | RcUniformState, rc_displayed_tick and rc_splice_time. RcWriter reserves the uniform tail with rc_writer_buffer and charges its bytes. The GPU forwards the command. |
| Batch, Pass, Placed, Posed, Rejected, Reported, Seen, FrameAt, Fitted | Reexports only. See passes, frame and schedule. |

## Checks and scaffolding

The producer comparison checks each generated binding first with a
successful invocation and then with an early return. The direct program
also injects incorrect results for 24 operations, including lease, hook,
geometry, route, slot and uniform calls. The original cases in
`oracle/suite-replacements.tsv` must also reject each substitution
except rc_adding_capabilities, covered by the direct Rust vectors. The caller receipts in `oracle/callers.tsv` cover the adapter
functions in all six owned source files. An edit that preserves a call
but substitutes a Rust answer changes the caller and fails the source
check. Review any change to those functions before updating receipts.
The receipt comparison alone cannot prove that a result mattered.

With the environment in PORTING.md, `./check.sh` builds in a fresh
scratch directory. Setting RC_PRODUCER_TARGET explicitly reuses a Cargo
target for dependencies. Each overlay still has its own binding name
and recompiles the local crates. A fresh checkout needs no such setting.

| Scaffolding | Physical lines |
|---|---:|
| Rust reference / generated comparisons / benchmark | 411 / 86 / 79 |
| Rust method extraction in Python | 169 |
| Python prepare / registration / callback adapters | 173 / 70 / 62 |
| Python adapters under oracle/adapter | 342 |
| Rust templates / direct probes | 109 / 126 |
| K replay | 479 |
| Python check / compare / caller audit | 209 / 87 / 112 |
| Python sweep / module selection | 82 / 74 |

These lines earn no implementation credit. The parent supplies group.py,
join.py and the generic binding, tracing and overlay drivers.
