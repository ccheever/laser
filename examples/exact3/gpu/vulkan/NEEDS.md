# Vulkan dependencies on other owners

Counts are the physical sizes of the affected Rust files. Entries overlap.
Paths are relative to gpu/vulkan. The frozen Vulkan records carry local
handles or scalar projections. They do not define these upstream types.
A byte or word interface can serve a caller today without providing a
retained, cross-module K object.

| Owner | Upstream Rust item | Published interface and remaining request | Waiting files | Lines |
|---|---|---|---|---:|
| gpu/device | ValidationView, ResourceTable, ResourceChanges | GdHandles now stages, commits and cancels generation-checked handles. gd_inspect and gd_changes_equal expose a borrowed view. Vulkan now accepts generation-scoped descriptor, group, mip and minimum spans in [validation_view](shared/validation_view.lsrk). Need their live contents and original per-read errors through submission. | `src/preflight.rs`, `src/preflight/pipelines.rs`, `src/lib.rs`, `src/resources.rs` | 3,126 |
| gpu/device | Frame, Command, PresentTarget, SubmissionId | GdStream now writes all 41 commands and GdPresent carries the presentation fields. Need an immutable reader by command index that exposes tag, typed operands, descriptor and byte spans without advancing the caller. Carry submission identities and descriptor changes through acceptance. | `src/preflight.rs`, `src/encode.rs`, `src/render.rs`, `src/lib.rs`, `src/ffi/borrowed.rs`, `src/present.rs`, `src/resources.rs` | 5,190 |
| gpu/device | Size, Format, TextureUsage, SampleCount | GdTextureDesc, GdColorTarget and GdPresent now carry device wire tags. gd_rows, gd_pixel and gd_bytes supply footprint decisions. Use the published records for those inputs. | `src/host.rs`, `src/preflight.rs`, `src/preflight/limits.rs`, `src/preflight/pipelines.rs`, `src/resources.rs`, `src/transfer.rs`, `src/present.rs` | 3,977 |
| gpu/device | Reply, ReplyBody, Refusal, ReadbackId | Vulkan preserves full-width IDs in [flight_loans](shared/flight_loans.lsrk). Need typed reply construction with borrowed payload and ordered readback publication. | `src/generation.rs`, `src/lib.rs`, `src/transfer.rs`, `src/present.rs` | 2,612 |
| gpu/device | ShaderKey, ShaderEntryReflection, BindingLayout | GdShaderKey, GdShaderModules and GdBindingLayout now supply live module lookup and binding rows. Need entry reflection and minimum sizes over the lifetime of the resource. | `src/resources.rs`, `src/preflight.rs`, `src/preflight/pipelines.rs`, `src/preflight/limits.rs`, `src/resources/warm.rs` | 2,814 |
| gpu/manifest | BakedVulkanShader | gm_call and gm_sha256 supply byte-oriented validation and hashing. Need retained verified module words, layout and entry projections by key. | `src/host.rs`, `src/resources.rs`, `src/lib.rs`, `src/preflight/limits.rs` | 2,743 |
| gpu/measurements | admission judge, processor records | Need a K writer and judge for the reference record grammar and findings. The Rust reader still checks stored records. | `tests/support/processor.rs`, `examples/reading/run.rs` | 2,042 |

The device rows above were updated at [cfe368932f](../device/EXPORTS.md).
The [Vulkan consumer](oracle/device_rows.lsrk) shows generation checks,
texture and shader creation, staged cancellation and lookup. The row
for texture descriptors is satisfied and retained to direct its callers.

The manifest vendor still includes base/001/text.lsrk. Please refresh
that nested dependency in gpu/manifest when moving to snapshot 007.
Vulkan copies the published peer unchanged. Its production graph uses
only the manifest space constant and hash code. Neither reads text.lsrk.

ash, gpu-allocator, rustix and the window system provide foreign handles,
device queries, thread wakes and OS operations. K stores only opaque
identities here. No Exact3 lane is being asked to define those native APIs.
