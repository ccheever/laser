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
| Pipeline (state, depth, desc, stages, minimums), ComputeState (state, slots, workgroup_size, minimums) | GmPipeline, gm_resources_reply, gm_resources_choose, gm_resources_library, gm_resources_compute, gm_resources_minima, GmComputeState | Each pipeline owns its retained state and validated binding information. The device owns the library registry. |
| StagedResources.objects and .archive, MetalDevice.stage | GmStaged, gm_resources_key_part, gm_resources_probe, gm_resources_admit, gm_resources_width, gm_resources_stage, gm_resources_charge, gm_resources_flush, gm_resources_commit, gm_resources_abort | K chooses flushes, allocation failure and staging. Queue acceptance transfers objects to live slots and descriptors to the archive. Queue retirement owns destroyed objects until completion. |
| PreparedPipeline, PipelineBatch, insert_pipeline, finish_pipelines | GmPrepared, GmPipelineWork, gm_resources_enqueue, gm_resources_begin, gm_resources_work, gm_resources_batch, gm_signal_open, gm_signal_finish | K selects serial or parallel creation, drains issued work and keeps the earliest error. Each receiver owns one outstanding result. |
| sampler, prepare_pipeline, samples, pixel_format, compare, factor, blend_op, primitive | gm_resources_digest, gm_resources_probe, gm_resources_reason, gm_resources_prepare, gm_resources_slots, gm_resources_sampler, gm_resources_mask, gm_resources_depth, gm_resources_enum | K selects SDK values. Each descriptor lives through the corresponding native call. |
| INDIRECT_ARGS_BYTES, PassIndirect.buffer, base_offset, count | gm_resources_reserve, GmIndirect | Each record occupies 20 bytes. Transfers retain scratch until flight completion. The render pass borrows the selected range. |
| IndirectClamp.pipeline | GmClamp, gm_flight_cache, gm_indirect_pipeline | Cache a successful load on the device. A failed load leaves it empty. |
| IndirectClamp.acquire, recycle, clear, idle_bytes | gm_flight_acquire, gm_flight_recycle, gm_resources_pool, gm_flight_clear, gm_account_reply | K chooses each loan, eviction and release. The host retains buffers and reports allocated sizes. Clearing idle buffers preserves the pipeline. |
| prepare_pass, count_indexed_indirect, index_bytes, ClampParams | gm_flight_scan, gm_flight_open, gm_flight_reply, gm_flight_commands, gm_flight_failure, gm_indirect_step, gm_resources_limit | K scans a pass, computes the cursor and each clamp dispatch. Native owns the encoder scope and executes the bundled shader. |

Run `./check.sh` from this directory or invoke the script by path. The
full comparison needs the toolchain environment in
[PORTING.md](../../../PORTING.md), both pins, and `RUST_TREE` pointing to
the Exact3 checkout. Set `CARGO_TARGET_DIR` and `LASER_CACHE_DIR` to
writable scratch directories. The check uses a temporary output directory
if none is supplied. It prints the report path on success. On macOS an
explicit `SDKROOT` takes priority over SDK discovery with xcrun.

```sh
./check.sh
env -u RUST_TREE ./check.sh build
env -u RUST_TREE ./check.sh replay
```

The fresh report is `$CARGO_TARGET_DIR/metal_resources/evidence.json`.
All source generation, observations, Cargo overlays and the common
driver's interim report run in scratch. The tracked report is a snapshot
of a reviewed run. No default or record action updates it automatically.
The driver checks its Laser version against the environment, obtains
the Rust version from rustc and validates file counts and unique ownership.
A non-Apple run lists the skipped SDK and native steps and reports at most
rung 2 for that execution.

The benchmark is `./check.sh bench`. The primary workload is hashing
128-byte resource keys, alternating optimized Rust and K on the same buffer
and seed. Compare final words, allocation counts and paired elapsed times.
The comparison includes the foreign call. It makes no claim about frame time.

## Boundary

K owns the pending prefix of eight GmPipelineWork and GmPrepared
rows. The host retains the descriptor and receiver at the chosen index.
K consumes validation minima through the shared directory and looks up
shader keys in windows of 64 registered pairs. It hashes vertex layouts
through a 104-byte continuation and searches the slot list followed by
reflection. Names and ordered archive keys cross the ABI in chunks.
K refuses a command index or an individual count above u32::MAX before
writing it into a narrow field. For command admission, draining pending
work comes first and an injected allocation failure precedes the width
error. The private frame ordinal in Rust can truncate outside this range.
This is an explicit adapter limit on the partial row. K emits the
diagnostics except foreign SDK errors.
The queue still supplies Rust registration payloads, descriptors and
stage values. [NOTES.md](NOTES.md) describes the remaining interface.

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
committed vectors, runs Lean, three native/Pilot arms and wasm32 and links
the combined Metal archive. macOS also runs Metal and Painter. For each
direct binding it requires a successful K return in a passing test, rejects
the same passing test run on the stock implementation without a K return,
and checks an injected early return causes the named test to fail.
The two overlaid Rust files have reviewed digests so discarding an answer
after calling K also changes a checked input. Recheck those files before
updating oracle/adapter-digests.json. Other hosts replay the Apple fixtures
and skip SDK observations and integration. Use the lane environment and set
RUST_TREE to the Exact3 checkout outside a lane.

The check verifies the original input hashes and results in
oracle/sweeps.json. The [replay lock](oracle/replay-lock.json) binds
that record to the integrated vendor inventory and generator. The
generated resource test program must match the original bytes before
any recorded refusal is credited. Keep the historical record intact
when reviewing a vendor or generator change.
Run only the changed provider with `./check.sh sweep-registry`, replacing
registry with resources, plan, tables, flight or effects as needed. The
fast command runs the fixed wasm32 vectors. The native suite runs only for
survivors. Preserve the raw TSV from the printed target directory and review
each survivor before refreshing its input hashes. The [equivalence
table](mutation-survivors.tsv) covers the unchanged sweeps.
Use `./check.sh record` for candidate reference observations under
`$CARGO_TARGET_DIR/metal_resources/recorded`. Review any changed
vectors and sweep their providers before updating the recorded hashes.

The runtime inventory distinguishes direct binding controls from K
helpers reachable through those calls. It does not infer branch coverage
from static reachability. The original packed gm_resources_collect has
rung 2 evidence. gm_resources_probe performs live archive insertion.
The group exposes no K floating-point parameters or arithmetic. A vertex
format is an integer tag.

There are 1,026 Rust lines of observations, mocks and benchmarks, 657
lines of adapter fragments and 1,150 Python lines including the 205-line
overlay. The wasm32 runner has 69 lines. The sweep driver has 30 lines
and check.sh has 51. The lead owns shared adapter fragments and the
group driver. Generated bindings are build output. These lines do not contribute
to K coverage.
