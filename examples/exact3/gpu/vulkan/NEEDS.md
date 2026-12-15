# Vulkan dependencies on other owners

Counts are the physical sizes of the affected Rust files. Entries overlap.
Paths are relative to gpu/vulkan. The frozen Vulkan records carry local
handles or scalar projections. They do not define these upstream types.
A byte or word interface can serve a caller today without providing a
retained, cross-module K object.

| Owner | Upstream Rust item | Published interface and remaining request | Waiting files | Lines |
|---|---|---|---|---:|
| gpu/device | ValidationView, ResourceTable, ResourceChanges | gd_inspect and gd_changes_equal expose a borrowed view. Need generation-checked lookup and commit of an owned table across preflight and submission. | `src/preflight.rs`, `src/preflight/pipelines.rs`, `src/lib.rs`, `src/resources.rs` | 3,126 |
| gpu/device | Frame, Command, PresentTarget, SubmissionId | Need an immutable typed command cursor with pass, resource and presentation operands. Keep the existing device wire tags. | `src/preflight.rs`, `src/encode.rs`, `src/render.rs`, `src/lib.rs`, `src/ffi/borrowed.rs`, `src/present.rs`, `src/resources.rs` | 5,190 |
| gpu/device | Size, Format, TextureUsage, SampleCount | gd_rows, gd_pixel and gd_bytes supply footprint decisions. Need importable texture and target descriptors with the same identities. | `src/host.rs`, `src/preflight.rs`, `src/preflight/limits.rs`, `src/preflight/pipelines.rs`, `src/resources.rs`, `src/transfer.rs`, `src/present.rs` | 3,977 |
| gpu/device | Reply, ReplyBody, Refusal, ReadbackId | Need typed reply construction with borrowed payload and ordered readback publication. | `src/generation.rs`, `src/lib.rs`, `src/transfer.rs`, `src/present.rs` | 2,612 |
| gpu/device | ShaderKey, ShaderEntryReflection, BindingLayout | Need keyed entry lookup, binding arrays and reflected minimum sizes in the resource lifetime. | `src/resources.rs`, `src/preflight.rs`, `src/preflight/pipelines.rs`, `src/preflight/limits.rs`, `src/resources/warm.rs` | 2,814 |
| gpu/manifest | BakedVulkanShader | gm_call and gm_sha256 supply byte-oriented validation and hashing. Need retained verified module words, layout and entry projections by key. | `src/host.rs`, `src/resources.rs`, `src/lib.rs`, `src/preflight/limits.rs` | 2,743 |
| gpu/measurements | admission judge, processor records | Need a K writer and judge for the reference record grammar and findings. The Rust reader still checks stored records. | `tests/support/processor.rs`, `examples/reading/run.rs` | 2,042 |

ash, gpu-allocator, rustix and the window system provide foreign handles,
device queries, thread wakes and OS operations. K stores only opaque
identities here. No Exact3 lane is being asked to define those native APIs.
