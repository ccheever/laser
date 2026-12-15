# GPU device in Laser K

Experimental counterpart of exact-gpu-device at fa6a2bcc. The interface below
is the port plan. See coverage.csv for what actually runs. No change to the
shipping crate or its callers. The differential oracle is test scaffolding.

## Interface and ownership

Wire values are trees in K-managed word storage. The caller lends the storage
for the session, K allocates by u32 index and uses zero for absence. A field
is a scalar or an index, never a pointer into an earlier loan. Tags are the
Rust wire numbers. The schema gives the mapping for **every** variant and
public field in declaration order, including native-only choices. Use raw
u32 for Scalar bits and two little-endian words for u64. A stale generation
never identifies an object. A refused operation must leave publication intact.
Discard an unpublished job after a trap, including its unknown charge.

| Rust item (methods grouped under their type) | K counterpart | Owner |
|---|---|---|
| Handle<K>::new, Kind and Buffer, Texture, TextureView, Sampler, ShaderModule, BindGroupLayout, BindGroup, PipelineLayout, RenderPipeline, ComputePipeline | gd_handle, gd_Kind, index and generation with kind from schema | Client selects index, table enforces lifetime |
| Scalar::new, value | raw u32 bits, gd_finite and numeric predicates | Frame |
| BufferUsage, TextureUsage, Capabilities, all flag constants, contains, BitOr, Capability, has | schema flags, gd_contains, bitwise OR, gd_has | Client or device |
| Format::bytes_per_pixel, block_size, bytes_per_block, is_compressed, required_capability, row_bytes, block_rows | gd_pixel, gd_block, gd_bytes, gd_compressed, gd_cap, gd_row, gd_rows | Pure |
| SampleCount, VertexStep, VertexFormat, Topology, Cull, FrontFace, IndexFormat, Compare, StencilOp, BlendFactor, BlendOp, AddressMode, Filter, Stages, BindingKind, ColorLoad, DepthLoad, Store | gd_ schema choices of the same name | Frame |
| Size, ByteRange, Span, BufferDesc, TextureDesc, SamplerDesc, VertexAttribute, VertexLayout, BlendComponent, BlendState, ColorTarget, BlendConstant, StencilFace, StencilState, DepthState | gd_ schema records of the same name | Frame, retained descriptors after commit |
| BlendState::reads_constant, StencilState::default | gd_reads_constant, gd_default_stencil | Pure |
| BindingLayout, BindingResource, Binding, PipelineDesc, ComputePipelineDesc, ComputePassDesc, ColorAttachment, DepthAttachment, PassDesc, Viewport, Rect | gd_ schema records and choices | Frame and committed table |
| AdapterIdentity, CompletedImage, SurfaceId, Presentation, PresentTarget, ReadbackId | schema records and choices, u32 surface, u64 readback | Client, table holds attachments and adapter |
| ShaderKey, ShaderBindingReflection, ShaderEntryReflection, ShaderReflection | gd_ShaderKey and corresponding gd_ records | Bundle |
| Command (all 41), Frame, picture | gd_Command, gd_Frame, gd_picture | Frame, recorder retains accepted frames |
| DecodeError, encode, decode, Frame::encode_live, decode_live | gd_error, gd_encode, gd_decode with mode | Codec owns cursor, output length and checksum |
| Refusal, SubmissionId, Reply, ReplyBody (all ten), presentation_outcome | gd_ records and choices, u64 id, gd_outcome | Recorder until poll, then caller |
| encode_replies, decode_replies, reply_schema, reply_examples, frame_schema, frame_corpus, bin/frames | reply codec mode, gd_schema, gd_examples, gd_corpus | K produces bytes, host owns paths and process launch |
| SurfaceState, Event, Action, Lifecycle::new, state, generation, may_submit, apply | gd_Life, event and action tags, gd_life, gd_active, gd_apply | Lifecycle owns attachment, independent idle flags and generation |
| FrameExecutor::Binding, wait, updates, poll_by, expires, visible, rate, register, end_generation, close_retained_generation, recover | gd_ executor requests, gd_Wait | Executor owns clocks, binding and device replacement |
| Wait, TargetKind, NoticeWake::with_signal, bind, arm, interrupted, frame_thread, replies_ready, take_feedback, signal | gd_Wait, gd_Wake and epoch operations | Shared wake owns epoch and feedback, host owns thread and callback |
| ResourceTable::new, generation, capabilities, reset, with_adapter, attach, detach, commit | gd_init, table header, gd_reset, gd_adapter, gd_surface, gd_commit | Session owns keys and retirements until reset, attachments survive reset |
| ResourceChanges, entries_visited, entries_kept, equality | transaction delta, visit and cache counters | Validator until commit or rollback |
| arena, create_key, validate, validate_whole, validate_native, validate_native_whole | gd_range, gd_kind and handle index, gd_validate with run and native modes | One frame borrows the base, stages changes and reports first indexed refusal |
| ValidationView::texture, attachment, attachment_size, layout, bindings, group, compute_group, view_mip, drawing | staged lookup, view and pass inspection | Borrowed for a command, executor owns preflight |
| Device::capabilities, generation, compiles_source, submit, poll, Submissions::submit | header, gd_submit, gd_poll, gd_next | Client allocates ids, device queues replies |
| Recorder::new, with_adapter, attach, set_visible, has_replies, frames | gd_init, gd_adapter, gd_surface, visibility and queue headers | Recorder owns accepted history and pending replies |
