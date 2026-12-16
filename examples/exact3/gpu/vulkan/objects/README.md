# Vulkan objects

This group owns the seven rows in [coverage.csv](coverage.csv). The table gives
the target interface, including crate-private items. The ledger distinguishes
implemented paths from pending integrations. The plan fixes the [exchange
records](../shared.lsrk) and [ownership boundaries](../PLAN.md).

| Rust item or family | K counterpart | State and release |
|---|---|---|
| resources::FxHasher, FxMap, FxSet | gv_objects_hash, GvObjectEntry tables | Each map owns its slots. No hash is an identity. |
| Objects, Object, Resources::{get,buffer,texture,view,sampler,shader,group_layout,group,pipeline_layout,pipeline,compute_pipeline} | gv_objects_storage, gv_objects_get, gv_objects_stage | Resolve staged before live by kind and index. The queue retains the live table. |
| GraphicsQueue::stage, Unstaged | gv_objects_stage, gv_objects_commit, gv_objects_abort, GvRetired | One frame owns new rows until acceptance. Preserve the earliest failed command and any loss. Reap displaced rows after completion. |
| Shader, probe, Launch, RUN | GvShaderEntry, gv_objects_register, gv_objects_entry, GvLaunch, workers | The shader registry retains verified modules, workers own launch and test probes. |
| TextureImage::{raw,allocated}, Texture::{range,new}, extent | GvTexture, gv_objects_texture | The texture holds the image and memory. Only ordinary images support transfer. |
| View::{new,new_mip,attachment,mip_size} | GvView, gv_objects_view, gv_objects_mip | Each view has a distinct device identity and owns its sampled and optional separate attachment handles. |
| Sampler, GroupLayout, SampledImage, Group, PipelineLayout | gv_objects_sampler, gv_objects_binding, GvGroup | A group owns its pool. A pipeline layout retains group layouts. Binding metadata refers to the texture index. |
| Pipeline::groups, ComputeState::groups, Prepared, Pending, Feedback::read, finish_pipelines, stage_made | GvPipeline, GvPreparedJob, GvCompileTurn, gv_objects_minimum_span, gv_objects_pipeline, gv_objects_schedule, gv_objects_complete, gv_objects_batch, gv_objects_feedback | The worker must retain layout and minimums across the call. Resolve results in command order even after a failure. |
| legacy::PassKey::{pipeline,alone,make}, Passes::{begin,pass,framebuffer} | GvPassKey, GvEncoderLease, gv_objects_recording, gv_objects_return_encoder, gv_objects_pass, gv_objects_render_pass | Temporary compatibility passes belong to the warming job. Cache misses belong to the recording frame. |
| ViewId, BOUND, Cache::{counts,commit,evict,retire}, evict | GvPassCacheRow, gv_objects_live, gv_objects_cache, gv_objects_trim, gv_objects_evict | Invalidate by view identity. Respect pending serials and break ties in key order. |
| ffi::MemoryPools, Memory, Destroy::destroy, Owned::{new,drop}, Image::raw, Context::{allocate,buffer,image} | gv_objects_memory, GvObject | The resource retains its device. Release a bound handle before its storage. The host dispatches native calls. |
| Context::{view,framebuffer,sampler,pipeline_layout,shader,descriptor_pool,set_layout,descriptor_set}, Descriptor | gv_objects_create, gv_objects_binding | The owner adopts successful creations. Descriptor sets borrow pool lifetime. |
| has_lazily_allocated_memory, select_lazily_allocated_type, LazyMemory, TransientImage::raw, Context::transient_image | gv_objects_lazy, gv_objects_transient, gv_objects_memory, gv_objects_refusal, GvTransientAllocation | Dedicated or ordinary lazy allocation belongs to the image. No device-local fallback. |
| Context::render_pass | gv_objects_render_pass, gv_objects_create | K selects the constructor and materializes attachment and reference data. Host lends scratch pointers for one call. |
| repair_tests and lifetimes | Rust corpus and group oracle | The full assertions require queue, worker and driver effects. |

## Running the checks

Use the port environment and set RUST_TREE to the pinned Exact3 tree.
Run `./check.sh` to build the K modules, compare the pinned fixtures,
replay the recorded loans, verify mutation receipts and exercise the
Rust overlay. The script writes evidence.json. It checks that both
suites agree, including the known Vulkan failure. Inspect
`integration.commands` and `integration.rung3` for the actual outcomes.
Run `./check.sh test` for the differential checks alone and
`./check.sh bench` for machine-readable resource key samples.

## Remaining responsibilities

The installed overlay lends opaque storage to K for live and staged
object keys and the pass cache. Native owners stay in vectors at the
positions K returns. Pipeline minimums are ordered K results, exposed
at the two preflight readers through borrowing iterators. Live command
decoding, shader verification, resource payload construction, encoder
recording, allocator calls and submission still require their providers.
The transient loan records loss and idle state for its own operation.
The device owner retains the generation-wide context across requests.
[NOTES.md](NOTES.md) documents the request layouts and remaining provider
work. [research.md](research.md) records the measurements.

The group contains 1,494 lines of production K. Scaffolding consists of
1,935 lines of Rust fixtures, 517 lines of Rust adapter controls, 32 lines
of Rust benchmarking code, 1,143 lines of K drivers and guards and 304
lines of runner scripts including check.sh. The overlay and its checks
add 593 lines of Rust fragments and 390 lines of Python. The five boundary
probes and compiler reproducer add 77 lines of K and a 38-line Python
runner. These counts exclude generated code, Rust bodies inserted at test
time, shared runners, vector data and mutation receipts. Only the Rust file
ledger counts toward coverage.
