# Vulkan objects

This group owns the seven rows in [coverage.csv](coverage.csv). The table gives
the target interface, including crate-private items. The ledger distinguishes
implemented paths from pending integrations. The plan fixes the [exchange
records](../shared.lsrk) and [ownership boundaries](../PLAN.md).

| Rust item or family | K counterpart | State and release |
|---|---|---|
| resources::FxHasher, FxMap, FxSet | gv_objects_hash, GvObjectEntry tables | Each map owns its slots. No hash is an identity. |
| Objects, Object, Resources::{get,buffer,texture,view,sampler,shader,group_layout,group,pipeline_layout,pipeline,compute_pipeline} | gv_objects_get, gv_objects_stage | Resolve staged before live by kind and index. The queue retains the live table. |
| GraphicsQueue::stage, Unstaged | gv_objects_stage, gv_objects_commit, gv_objects_abort, GvRetired | One frame owns new rows until acceptance. Preserve the earliest failed command and any loss. Reap displaced rows after completion. |
| Shader, probe, Launch, RUN | GvShaderEntry, GvLaunch, workers | The shader registry retains verified modules, workers own launch and test probes. |
| TextureImage::{raw,allocated}, Texture::{range,new}, extent | GvTexture, gv_objects_texture | The texture holds the image and memory. Only ordinary images support transfer. |
| View::{new,new_mip,attachment,mip_size} | GvView, gv_objects_view, gv_objects_mip | Each view has a distinct device identity and owns its sampled and optional separate attachment handles. |
| Sampler, GroupLayout, SampledImage, Group, PipelineLayout | gv_objects_sampler, gv_objects_binding, GvGroup | A group owns its pool. A pipeline layout retains group layouts. Binding metadata refers to the texture index. |
| Pipeline::groups, ComputeState::groups, Prepared, Pending, Feedback::read, finish_pipelines, stage_made | GvPipeline, GvPreparedJob, gv_objects_batch, gv_objects_feedback | A waiting job retains layout and minimums. Resolve results in command order even after a failure. |
| legacy::PassKey::{pipeline,alone,make}, Passes::{begin,pass,framebuffer} | GvPassKey, gv_objects_pass, gv_objects_render_pass | Temporary compatibility passes belong to the warming job. Cache misses belong to the recording frame. |
| ViewId, BOUND, Cache::{counts,commit,evict,retire}, evict | GvPassCacheRow, gv_objects_cache, gv_pass_evict, gv_objects_evict | Invalidate by view identity. Respect pending serials and break ties in key order. |
| ffi::MemoryPools, Memory, Destroy::destroy, Owned::{new,drop}, Image::raw, Context::{allocate,buffer,image} | gv_objects_memory, GvObject | The resource retains its device. Release a bound handle before its storage. The host dispatches native calls. |
| Context::{view,framebuffer,sampler,pipeline_layout,shader,descriptor_pool,set_layout,descriptor_set}, Descriptor | gv_objects_create, gv_objects_binding | The owner adopts successful creations. Descriptor sets borrow pool lifetime. |
| has_lazily_allocated_memory, select_lazily_allocated_type, LazyMemory, TransientImage::raw, Context::transient_image | gv_objects_lazy, gv_objects_memory, GvTransientAllocation | Dedicated or ordinary lazy allocation belongs to the image. No device-local fallback. |
| Context::render_pass | gv_objects_render_pass | K selects the constructor and materializes attachment and reference data. Host lends scratch pointers for one call. |
| repair_tests and lifetimes | Rust corpus and group oracle | The full assertions require queue, worker and driver effects. |

Run `./check.sh` with the port environment and RUST_TREE pointing at the
reference checkout. Run `./check.sh bench` for paired raw samples. See
[research.md](research.md) for what the checks establish.
