# Metal resources and indexed indirect passes

The interface below covers the two sibling modules, including their internal
public fields. The [coverage table](coverage.csv) tracks what is linked.
Shared provider names refer to the [Metal graph](../PLAN.md).

| Rust item | K counterpart | Owner and lifetime |
|---|---|---|
| FxHasher, write, write_u32, finish | gm_resources_bytes, gm_resources_word, returned u64 | K mixes the previous word with wrapping arithmetic. The caller stores the result. |
| Map, Resources.live and .staged | GmDirectory, gm_directory_edit, gm_directory_next, gm_object_resolve | K owns key storage, growth, traversal and staged precedence. The device holds parallel retains. |
| Resources.buffer, texture, view_data, view, sampler, shader, group, pipeline, compute_pipeline | gm_object_resolve, GmObject | Each accessor lends the typed payload in the returned slot. A view lends its raw texture. |
| Object, TextureData (raw, desc, levels), ViewData (raw, texture, base_mip, mip_count, transient) | GmObject, gm_texture_open, gm_texture_end, gm_resources_view, GmView | Texture descriptors and native objects travel together. The staging owner holds them through refusal or publication. |
| Bound, GroupEntries | GmBound, GmGroupEntries, gm_resources_bind, gm_resources_bound | K orders entries by binding. The group retains the selected buffer range, texture view or sampler. |
| Pipeline (state, depth, desc, stages, minimums), ComputeState (state, slots, workgroup_size, minimums) | GmPipeline, gm_resources_pipeline, gm_resources_fallback, GmComputeState | Each pipeline owns its retained state and validated binding information. The device owns the library registry. |
| StagedResources.objects and .archive, MetalDevice.stage | GmStaged, gm_resources_stage, gm_resources_charge, gm_resources_flush, gm_resources_commit, gm_resources_abort | K chooses flushes, allocation failure and staging. Queue acceptance transfers objects to live slots and descriptors to the archive. Queue retirement owns destroyed objects until completion. |
| PreparedPipeline, PipelineBatch, insert_pipeline, finish_pipelines | GmPrepared, GmPipelineWork, gm_resources_batch | K selects serial or parallel creation, drains issued work and keeps the earliest error. Each receiver owns one outstanding result. |
| sampler, prepare_pipeline, samples, pixel_format, compare, factor, blend_op, primitive | gm_resources_prepare, gm_resources_slots, gm_resources_sampler, gm_resources_mask, gm_resources_depth, gm_resources_enum | K selects SDK values. Each descriptor lives through the corresponding native call. |
| INDIRECT_ARGS_BYTES, PassIndirect.buffer, base_offset, count | gm_resources_reserve, GmIndirect | Each record occupies 20 bytes. Transfers retain scratch until flight completion. The render pass borrows the selected range. |
| IndirectClamp.pipeline | GmClamp, gm_indirect_pipeline | Cache a successful load on the device. A failed load leaves it empty. |
| IndirectClamp.acquire, recycle, clear, idle_bytes | gm_indirect_acquire, gm_indirect_recycle, gm_resources_pool, gm_indirect_clear, gm_account_reply | K chooses each loan, eviction and release. The host retains buffers and reports allocated sizes. Clearing idle buffers preserves the pipeline. |
| prepare_pass, count_indexed_indirect, index_bytes, ClampParams | gm_indirect_count, gm_indirect_open, gm_indirect_reply, gm_resources_reserve, gm_indirect_step, gm_resources_limit | K scans a pass, computes the cursor and each clamp dispatch. Native owns the encoder scope and executes the bundled shader. |

Run `./check.sh` with the environment in [PORTING.md](../../../PORTING.md).
The benchmark is `./check.sh bench`. The primary workload is hashing
128-byte resource keys, alternating optimized Rust and K on the same buffer
and seed. Compare final words, allocation counts and paired elapsed times.
The comparison includes the foreign call. It makes no claim about frame time.

## Boundary

The Rust adapter translates commands, carries retained Metal values and
makes the requested SDK calls. Its map contains opaque parallel storage.
K selects the slots and exchanges their GmObject rows. The device's
library and validation maps, descriptor payloads, slot lists, minimum
tables and archive entry payloads remain Rust-owned. GmGroupEntries,
GmPrepared, GmPipelineWork, GmStaged, GmComputeState and GmClamp are
the common exchange schema. The native build uses typed retains and
call-local scalar storage for these owners. Some schema rows are only
used by the lead's internal K graph. See [NOTES.md](NOTES.md).

The clamp request uses the resources group's 1792 base. Each successful
reply consumes its local ticket. The synchronous encoder loan ends before
the call returns. The host supplies no borrowed bytes across an SDK
callback. Device failure releases or quarantines the native scope through
the native group.

| Operation | Effect |
|---|---|
| 1793 | Acquire scratch and retain it in transfers |
| 1794 | Publish the cursor and borrow or load the pipeline |
| 1795 | Open one untimed compute encoder |
| 1796 | Set pipeline and destination |
| 1797 | Visit the command at the requested position |
| 1798 | Bind source, copy clamp parameters and dispatch one thread |
| 1799 | End the encoder and release its loan |

## Reproduction

The default check harvests the two upstream suites in scratch, checks
committed vectors, runs Lean, three native/Pilot arms, wasm32 and seeded
mutations, then links the combined Metal archive. On macOS it also runs
Metal and painter before testing early returns at each local adapter
binding in a separate build. The hash trait has a dedicated test because
the live K directory no longer needs a Rust hasher. Other hosts replay
the Apple fixtures and explicitly skip SDK observations and integration.
Use the pins and tools from the lane environment. Set RUST_TREE to the
Exact3 checkout when running outside a lane.

Run `./check.sh sweep` for the two supplemental kmutate sweeps. The
[exception table](mutation-survivors.tsv) explains the one equivalent
change. The sweep preserves kmutate’s nonzero exit for this result. The default gate separately requires each targeted mutation to
fail a running test. Use `./check.sh record` only to harvest new oracles.

Scaffolding comprises 678 lines of Rust observations, mocks and benchmark
code and 399 lines of Rust adapter fragments. The 154-line overlay also
contains inline replacements and bypass controls. The parent owns shared
adapter fragments and the group driver. Generated bindings are build
output. None of these lines count as K coverage.
