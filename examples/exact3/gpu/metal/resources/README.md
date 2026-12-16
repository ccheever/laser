# Metal resources and indexed indirect passes

The interface below covers the two sibling modules, including their internal
public fields. The [coverage table](coverage.csv) tracks what is linked.
Shared provider names refer to the [Metal graph](../PLAN.md).

| Rust item | K counterpart | Owner and lifetime |
|---|---|---|
| FxHasher, write, write_u32, finish | gm_resources_bytes, gm_resources_word, returned u64 | K mixes the previous word with wrapping arithmetic. The caller stores the result. |
| Map, Resources.live and .staged | GmDirectory, gm_directory_edit, gm_directory_next, gm_object_resolve | K owns key storage, growth, traversal and staged precedence. The device holds parallel retains. |
| Resources.buffer, texture, view_data, view, sampler, shader, group, pipeline, compute_pipeline | gm_object_resolve, gm_resources_object, GmObject | Each accessor lends the typed payload in the returned slot. A view lends its raw texture. |
| Object, TextureData (raw, desc, levels), ViewData (raw, texture, base_mip, mip_count, transient) | GmObject, gm_texture_open, gm_texture_end, gm_resources_project_view, GmView | Texture descriptors and native objects travel together. The staging owner holds them through refusal or publication. |
| Bound, GroupEntries | GmBound, GmGroupEntries, gm_resources_group, gm_resources_bind, gm_resources_bound | K orders entries by binding. The group retains the selected buffer range, texture view or sampler. |
| Pipeline (state, depth, desc, stages, minimums), ComputeState (state, slots, workgroup_size, minimums) | GmPipeline, gm_resources_publish, gm_resources_library, gm_resources_compute, gm_resources_minima, GmComputeState | Each pipeline owns its retained state and validated binding information. The device owns the library registry. |
| StagedResources.objects and .archive, MetalDevice.stage | GmStaged, gm_resources_key, gm_resources_collect, gm_resources_stage, gm_resources_charge, gm_resources_flush, gm_resources_commit, gm_resources_abort | K chooses flushes, allocation failure and staging. Queue acceptance transfers objects to live slots and descriptors to the archive. Queue retirement owns destroyed objects until completion. |
| PreparedPipeline, PipelineBatch, insert_pipeline, finish_pipelines | GmPrepared, GmPipelineWork, gm_resources_work, gm_resources_batch, gm_signal_open, gm_signal_finish | K selects serial or parallel creation, drains issued work and keeps the earliest error. Each receiver owns one outstanding result. |
| sampler, prepare_pipeline, samples, pixel_format, compare, factor, blend_op, primitive | gm_resources_prepare, gm_resources_slots, gm_resources_sampler, gm_resources_mask, gm_resources_depth, gm_resources_enum | K selects SDK values. Each descriptor lives through the corresponding native call. |
| INDIRECT_ARGS_BYTES, PassIndirect.buffer, base_offset, count | gm_resources_reserve, GmIndirect | Each record occupies 20 bytes. Transfers retain scratch until flight completion. The render pass borrows the selected range. |
| IndirectClamp.pipeline | GmClamp, gm_flight_cache, gm_indirect_pipeline | Cache a successful load on the device. A failed load leaves it empty. |
| IndirectClamp.acquire, recycle, clear, idle_bytes | gm_flight_acquire, gm_flight_recycle, gm_resources_pool, gm_flight_clear, gm_account_reply | K chooses each loan, eviction and release. The host retains buffers and reports allocated sizes. Clearing idle buffers preserves the pipeline. |
| prepare_pass, count_indexed_indirect, index_bytes, ClampParams | gm_flight_scan, gm_flight_open, gm_flight_reply, gm_flight_commands, gm_flight_failure, gm_indirect_step, gm_resources_limit | K scans a pass, computes the cursor and each clamp dispatch. Native owns the encoder scope and executes the bundled shader. |

Run `./check.sh` with the environment in [PORTING.md](../../../PORTING.md).
The benchmark is `./check.sh bench`. The primary workload is hashing
128-byte resource keys, alternating optimized Rust and K on the same buffer
and seed. Compare final words, allocation counts and paired elapsed times.
The comparison includes the foreign call. It makes no claim about frame time.

## Boundary

The resource group imports the shared schema, row and arena operations
from the lead. The adapter projects the device library keys in registry
order. K checks exact and fallback matches. It also reduces reflected
minima into ordered GmMinimum rows and constructs complete archive keys.
The descriptor collection keeps its retains in K-selected insertion order.
GmPrepared and GmPipelineWork are valid for one batch. The host owns
pending receivers, typed descriptor and stage values, the original device
registry, error payloads and native library handles. Staging still asks
the upstream Rust types for stage lookup and vertex layout digests.
[NOTES.md](NOTES.md) lists the missing operations for the lead.

The indirect adapter projects Rust commands in 256-entry stack windows.
GmResourceScan keeps 64-bit totals and the absolute position between
requests. GmTransferBatch owns the reservation cursor. A GmClamp and
four length/count words determine every acquire and recycle. Native
storage holds the retain corresponding to each K token. The host
executes the SDK operations, invokes the bundled Metal shader and
observes rustc's configured overflow behavior at the boundary signaled
by K. The native group owns encoder exception handling. The queue and
memory adapters supply the shared K counters and accounting walk.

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
binding in a separate build. The two indirect error messages have a separate control against the original Rust literals. The hash trait has a dedicated test because
the live K directory no longer needs a Rust hasher. Other hosts replay
the Apple fixtures and explicitly skip SDK observations and integration.
Use the pins and tools from the lane environment. Set RUST_TREE to the
Exact3 checkout when running outside a lane.

The original two sweeps run with `./check.sh sweep`. For the additional
modules use `./check.sh sweep-tables`, `./check.sh sweep-flight` and
`./check.sh sweep-effects`. Each command preserves the exit status from
kmutate. [Equivalent changes](mutation-survivors.tsv) are recorded
separately. The default check also injects targeted faults. Each must
fail at least one test after all three builds ran. Use `./check.sh record`
only when updating the reference vectors.

Scaffolding comprises 887 Rust lines of observations, mocks and benchmark
code and 535 Rust lines of adapter fragments. The 189-line overlay also
contains inline replacements and bypass controls. The parent owns shared
adapter fragments and the group driver. Generated bindings are build
output. None of these lines count as K coverage.
