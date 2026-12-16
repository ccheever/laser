# Shared types owned outside Metal

These are requests for public K interfaces. Do not redeclare another
crate's types in Metal. Row totals overlap. Each line count comes from
the coverage tables and measures whole Rust files.

| Owner and types | K operation needed | Waiting rows | Lines |
|---|---|---|---:|
| exact-gpu-device — Frame and Command reader | Stable borrowed command walk with typed create, bind, draw, transfer and presentation payloads and an arena span per byte range. | gpu/metal/src/lib.rs, gpu/metal/src/validate.rs, gpu/metal/src/resources.rs, gpu/metal/src/transfer.rs, gpu/metal/src/render.rs, gpu/metal/src/compute.rs, gpu/metal/src/indirect.rs, gpu/metal/src/ffi/encode.rs | 4500 |
| exact-gpu-device — ResourceTable, ValidationView, Device, Capabilities | Expose the live preflight loan and its lifetime, generation checks and continuation into commit or rollback. Share the handle used by gd_inspect with the Metal visitor. | gpu/metal/src/lib.rs, gpu/metal/src/validate.rs, gpu/metal/src/resources.rs, gpu/metal/src/frame_executor.rs | 3551 |
| exact-gpu-device — Descriptor and binding access | Lend the published descriptor and binding rows while visiting an existing command. Preserve generation, mip range, vertex layout and sample count. | gpu/metal/src/resources.rs, gpu/metal/src/validate.rs, gpu/metal/src/render.rs, gpu/metal/src/compute.rs, gpu/metal/src/transfer.rs, gpu/metal/src/archive.rs, gpu/metal/src/indirect.rs, gpu/metal/src/surface.rs | 4188 |
| exact-gpu-device — Reply, ReplyBody, SubmissionId, ReadbackId, Refusal | Publish ordered completion and refusal records, including exact diagnostic and owned byte spans. | gpu/metal/src/lib.rs, gpu/metal/src/transfer.rs, gpu/metal/src/frame_executor.rs | 3597 |
| exact-gpu-device — FrameExecutor, Wait, SurfaceId, AdapterIdentity | Share the executor command discriminants, surface identity and binding and adapter identity fields. Do not truncate either registry word. | gpu/metal/src/frame_executor.rs, gpu/metal/src/lib.rs, gpu/metal/src/pacing.rs, gpu/metal/src/host.rs, gpu/metal/src/surface.rs, gpu/metal/src/window.rs | 4390 |
| exact-gpu-manifest — BakedMetalVariant, MetalStageSlots, MetalTarget | Expose a validated persistent variant and stage lookup by shader, entry, stage and layout digest. Keep its library, workgroup dimensions and binding slots available after verification. | gpu/metal/src/lib.rs, gpu/metal/src/validate.rs, gpu/metal/src/resources.rs, gpu/metal/src/archive.rs, gpu/metal/src/compute.rs, gpu/metal/src/render.rs | 3340 |
| exact-gpu-device — ShaderReflection | Lend reflection entries and resource minimum sizes for variant matching and invalidation. | gpu/metal/src/lib.rs, gpu/metal/src/validate.rs, gpu/metal/src/resources.rs | 2338 |

## Available providers

The [device records](vendor/device/shared/) now include GdHandle,
GdHandles, GdShaderKey, GdStream, GdByteRange, GdRect, typed descriptors and
binding rows. These files are copied unchanged from gpu/device/shared.
Their stream API writes all 41 command variants. The shared consumer
in [device_tests.lsrk](shared/device_tests.lsrk) passes a shader key
from this writer into the Metal library lookup. The joined graph also
imports GdRect directly. The [copy operation](shared/gm_copy.lsrk)
borrows the validated rectangle for a single blit. The host still
projects that rectangle from a Rust command. Existing commands require
a read-side visitor and the original transaction.

The unchanged [device table](vendor/device/table.lsrk) and
[view](vendor/device/view.lsrk) provide word-based operations including
gd_init, gd_commit, gd_cancel and gd_inspect. The [manifest entry](vendor/manifest/api.lsrk)
accepts bytes through gm_call. Both providers assemble their own source
graphs. The requests above concern cross-module typed loans into Metal.
Their existing wire operations remain the owners of the corresponding
formats. The host still supplies the typed objects on unported paths.

Apple SDK types from objc2, block2, dispatch2, Core Foundation, Quartz
Core, Metal, MPS and raw-window-metal require retained native handles
and callback registration on the owning thread. They have no Exact3
K type provider. Only their token, operation and completion can be shared.
