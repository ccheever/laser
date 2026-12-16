# gpu/device K for other crates

The files under `shared/` are published. A published function keeps its
name, parameters and meaning; a published record keeps its name, field
names, field order and widths. A change is a new function or a new
record. Copy the files you need unchanged into your crate, keeping them
beside each other (each imports the one above it):

| File | Imports | Vendor it for |
|---|---|---|
| `shared/handle.lsrk` | nothing | Handle |
| `shared/shader_key.lsrk` | `handle.lsrk` | ShaderKey |
| `shared/command.lsrk` | `handle.lsrk`, `shader_key.lsrk` | Command |

Import each record you name from the file that defines it. None of these
files needs Rust or the rest of this crate. `shared/check.sh` checks them
from a separate consumer: the tests in `shared/tests` on native -O3,
ASan/UBSan, Pilot and Wasm, Lean on native64 and wasm32, and
`shared/probe.rs` against the stock `exact_gpu_device` crate. Its output
is `shared/evidence.json`.

## Handle (`shared/handle.lsrk`)

`GdHandle(kind, index, generation)` is Rust's `Handle<K>`: the wire pair
plus K as its `Kind` tag (0 Buffer, 1 Texture, 2 TextureView, 3 Sampler,
4 ShaderModule, 5 BindGroupLayout, 6 BindGroup, 7 PipelineLayout,
8 RenderPipeline, 9 ComputePipeline). All fields are u32.

A handle table is a `GdHandles(generation, next, used, staged)` header
and caller-lent `GdHandleSlot(state, kind, index, value)` rows. It gives
the device validator's answer for every handle, including inside a frame
that is still being written. Codes:
- 38: stale generation on use.
- 39: unknown, never created, or destroyed.
- 40: stale generation on create.
- 41: duplicate or retired.
- 112: the rows are full. Grow them and retry.

| Function | Does |
|---|---|
| `gd_handle_new(kind, index, generation) -> GdHandle` | Makes a handle. Requires kind < 10. |
| `gd_handles_new(generation, first) -> GdHandles` | Makes an empty table for one device generation. Fresh indices start at `first`. |
| `gd_handles_rows(n) -> u64` | Gives the rows that hold `n` handles, live and retired together. |
| `gd_handle_take(edit t, kind, edit h) -> bool` | Gives the next fresh index, as the renderer's `Gpu::handle` does. Indices are never reused. Returns false once the u32 range is spent. |
| `gd_handle_check(t, rows, h) -> u32` | Returns 0 for a live handle, else 38 or 39. |
| `gd_handle_value(t, rows, h) -> u32` | Returns the caller's value stored with a live handle, or 0. |
| `gd_handle_creatable(t, rows, h) -> u32` | Returns 0 when `gd_handle_create` would succeed, else 40, 41 or 112. |
| `gd_handle_create(edit t, edit rows, h, value) -> u32` | Stages a creation in the open frame. Nothing changes unless it returns 0. |
| `gd_handle_release(edit t, edit rows, h) -> u32` | Stages `Destroy` and returns 0, or returns 38 or 39. Once committed, the index stays retired for the generation. |
| `gd_handle_replace(edit t, edit rows, old, new, value) -> u32` | Destroys `old` and then creates `new` of the same kind, as two commands. Returns the first refusal and changes nothing unless it returns 0. |
| `gd_handles_commit(edit t, edit rows) -> bool` | The device accepted the frame: its staged changes become permanent. |
| `gd_handles_cancel(edit t, edit rows) -> bool` | The frame was refused or abandoned: the table returns to its state before the frame. |
| `gd_handles_reset(edit t, edit rows, generation, first) -> bool` | Device lifetime ended (DeviceLost or a new adapter). Every old handle becomes stale (38) and every index is free again. |
| `gd_handles_grow(edit t, rows, edit into) -> bool` | Moves every row into larger rows, during a frame or between frames. Rows committed before the open frame move first, so cancelling the frame afterwards leaves every committed handle findable (fixed after the third audit's B1). |
| `gd_handle_same(a, b)`, `gd_handle_order(a, b) -> u32` | Equality, and Rust's derived order (index, then generation). The order returns 0 for less, 1 for equal, 2 for greater, and requires one kind. The probe compares both with Rust on 100,000 pairs. |
| `gd_handle_text(edit dst, code, h, generation, later) -> u32` | Writes Rust's reason text for a code. Set `later` when a later command in the same frame creates this kind and index; Rust then reports "use before creation". A shorter `dst` gets the bytes that fit and nothing past its end; the whole length is still returned. |
| `gd_handle_put_wire(edit dst, pos, h) -> u32` | Writes the 8 wire bytes and returns the end, or 0 when they do not fit. |

The probe drives this table and Rust's `validate` with the same random
creations, destructions, uses, replacements, commits, cancels and device
resets, growing the rows inside open frames. Both give the same verdict
and the same reason text at every step. It also runs 20,001 sessions of
the shape that found B1: rows start at 2 and grow to 2n+1 on 112, 1 to 6
committed creations, 1 to 8 staged ones, a cancel, then a use of every
index 0 to 63, each answered as Rust's validator answers.

## ShaderKey (`shared/shader_key.lsrk`)

`GdShaderKey(a, b, c, d)` holds Rust's `ShaderKey([u8; 32])` as four
little-endian u64 words: bytes 0 to 7 are `a`, and so on. A module table
`GdShaderModules(count, generation)` with caller-lent
`GdShaderModule(key, module)` rows maps each key to the shader module the
device made from it (`CreateBakedShaderModule`). Rows are sorted by key.

| Function | Does |
|---|---|
| `gd_shader_key_from(bytes) -> GdShaderKey` | Builds a key. Requires exactly 32 bytes. |
| `gd_shader_key_byte(key, i)`, `gd_shader_key_put(edit dst, pos, key) -> u32` | Reads one byte, or writes the 32 wire bytes (returns 0 when they do not fit). |
| `gd_shader_key_same(x, y)`, `gd_shader_key_order(x, y) -> u32` | Equality, and Rust's byte order (0 less, 1 equal, 2 greater). |
| `gd_shader_modules_new(generation)` | Makes an empty table. |
| `gd_shader_modules_bind(edit m, edit rows, key, module) -> u32` | Returns 0 when recorded or already recorded, 40 when `module` is from another generation, 41 when the key already names another module in this generation, and 112 when the rows are full. A row from an earlier generation is replaced. |
| `gd_shader_modules_find(m, rows, key) -> u32` | Returns the row plus one, or 0. |
| `gd_shader_modules_module(m, rows, t, slots, key, edit module) -> u32` | Gives the live module for a key. Liveness is checked in the handle table: 38 when the generations differ, 39 when the key has no module in this generation or the module was destroyed. |
| `gd_shader_modules_key(m, rows, i) -> GdShaderKey` | Gives row `i`'s key, in byte order. |
| `gd_shader_modules_rebuild(edit m, generation) -> bool` | Moves the table to the new device generation. Every key stays, in order, until its new module is bound. |

Stable selection on rebuild: after `gd_shader_modules_rebuild`, walk the
keys with `gd_shader_modules_key` from 0 to `count`. That is the order a
`BTreeMap<ShaderKey, _>` iterates in Rust. Bind each key's new module.

## Command (`shared/command.lsrk`)

A K-owned command stream: Rust's `Frame { commands, bytes }` as it is
being written, matching the renderer's `Writer`. The caller lends two byte
buffers for the life of the frame: `cmds` holds the encoded commands, and
`bytes` is the frame's byte arena. The `GdStream(commands, used, arena,
written, finished)` header records how much of each is in use.

- There is one push function per Rust command, `gd_cmd_<snake name>`, for
  all 41 commands. For example: `gd_cmd_create_buffer(edit s, edit cmds,
  h, desc: GdBufferDesc)`, `gd_cmd_set_bind_group(edit s, edit cmds,
  index, h)`, `gd_cmd_draw_indexed(edit s, edit cmds, indices: GdSpan,
  base_vertex: i32, instances: GdSpan)`, `gd_cmd_destroy(edit s, edit
  cmds, h)` (the kind comes from `h`).
- Descriptors are records, with the same field names as in Rust:
  - `GdBufferDesc`, `GdTextureDesc`, `GdSamplerDesc`
  - `GdByteRange`, `GdSpan`, `GdRect`, `GdViewport`, `GdBlendConstant`
  - `GdComputePipelineDesc`, `GdPipelineDesc`, `GdDepthState`,
    `GdStencilFace` (fields `on_fail`, `on_depth_fail`, `on_pass`)
  - `GdColorTarget`, `GdBlendComponent`, `GdDepthAttachment`, `GdPresent`
  - Enums are their wire tags. `SampleCount` is 1, 2 or 4. Scalars are
    f32 bits.
  - An `Option` is a `has_` flag next to its value.
- Rust vectors are row loans:
  - bind group layout entries `Slice[GdBindingLayout]`
  - bind group entries `Slice[GdBinding]`
  - pipeline layout groups and pass reads and writes `Slice[GdHandle]`
  - colour attachments `Slice[GdColorAttachment]`
  - pipeline vertex layouts `Slice[GdVertexLayout]`; each layout owns its
    next `attributes` rows of `Slice[GdVertexAttribute]`
  - colour targets `Slice[GdColorTarget]`
- Typed loans:
  - Each handle parameter requires the kind its Rust parameter names.
  - Each enum field requires a valid tag.
  - Rows that break either rule are refused with 114.
- `gd_stream_bytes(edit s, edit bytes, data, edit range)` is
  `Writer::arena`. `gd_stream_write(edit s, edit cmds, edit bytes, buffer,
  offset, data)` is `Writer::write`, including the `written` count and
  skipping empty data.
- `gd_stream_size(s)` gives the bytes of the finished frame.
  `gd_stream_finish(edit s, cmds, bytes, edit frame, live)` writes exactly
  what Rust's `encode` writes, or what `Frame::encode_live` writes when
  `live` is set. After finish, pushes return 115.
- Cancellation: a copy of the header is a mark.
  `gd_stream_rewind(edit s, mark)` drops the commands pushed since the
  mark, and `gd_stream_cancel(edit s)` drops everything.
- Push codes: 0 means written. Otherwise nothing changed: 112 means `cmds`
  is short (lend a larger copy and retry), 113 means the arena is short,
  114 means a row is invalid, and 115 means the stream is finished.
- Keep `cmds`, `bytes` and the header unchanged from finish until the
  device has the frame. Liveness belongs to the handle table:
  - check handles there (`gd_handle_check`) before pushing;
  - stage creations (`gd_handle_create`) and `Destroy` (`gd_handle_release`)
    there;
  - commit or cancel the table when the device accepts or refuses the
    frame.

The probe also tests every typed field at its boundary, 162 edges in
all: kinds, enum tags, `has_` flags and row fields. The last valid value
is written; the first invalid value is a precondition failure, or 114 in
a row, and leaves the stream unchanged.

The probe pushes Rust's whole frame corpus and 200,000 random commands
of all 41 variants. Each one fits a buffer of exactly its size and is
refused, with the stream unchanged, by a buffer one byte shorter. It also
writes 20,000 multi-command frames with arena bytes, writes and rewinds,
and checks that both encodings equal Rust's.
