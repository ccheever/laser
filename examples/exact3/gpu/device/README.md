# GPU device in Laser K

This experimental port of exact-gpu-device at fa6a2bcc leaves shipping
Rust unchanged. See [coverage](coverage.csv), [evidence](evidence.json),
the [audit response](AUDIT-RESPONSE.md) and [research](research.md).

## Reproduce

Run from the crate directory or invoke the script by path. Provide
`LASER`, `LASER_LEAN_CHECK`, `CARGO_TARGET_DIR` and `LASER_CACHE_DIR`.
For a packaged compiler outside a Git checkout, set `K_PIN` to its build
revision. For differential checks also supply `RUST_TREE` (the Exact3
checkout root), `EXACT3_PIN`, Rust 1.100.1, the offline Cargo cache, Bun
1.4.5 on PATH, Clang, Python 3 and Node.

```bash
./check.sh build
./check.sh
```

The first command joins the committed K in sources.order and verifies
and builds it without the Rust tree. The second runs the full comparison.
The runner writes into `$CARGO_TARGET_DIR/device-audit`, including
`evidence.json`. The checked-in copy is a snapshot of a successful run.
It compares regenerated vectors, sessions and schemas byte for byte
with the compressed files in oracle/committed. The evidence includes
the compiler revision and binary hash, the output of rustc --version
and the reference revision. Cached passing three-arm batches depend on
the compiler revision and complete generated test source, including the
inputs and expected answers. Use an empty target directory for a fresh run.

Three stages answer the porting rules directly:

- `oracle/base.py` (R13) compares each file under `vendor/base/` with
  `../../base/snapshot/*` in the same checkout, prints the snapshots it
  equals and fails unless it equals the newest one that publishes it.
  It runs in `./check.sh build` too.
- `oracle/fuzz.rs` (R11) generates a million seeded inputs for each codec
  entry point (`decode`, `Frame::decode_live`, `decode_replies`) by
  editing valid frames, live frames and reply batches (byte overwrites,
  32- and 64-bit edge values at any offset, truncation, insertion,
  deletion, splices, trailing bytes, mostly resealed). Rust and K must
  agree on every result and refusal text, and the first difference is
  printed. `FUZZ_PER_MODE` lowers the count for a quick run.
- `oracle/adapter/bypass.py` (R9) builds a canary copy of the K interface
  in which one K function's result, chosen at run time, is perturbed.
  For each K function in `oracle/adapter/entries.txt` (exactly the set
  the generated adapter calls) the adapted crate must change a result:
  the native traces in `oracle/native.rs` differ from stock Rust, or an
  integrated test fails. An adapter entry that returned early or
  answered from Rust fails this stage. Each entry that fills a byte
  buffer (`gd_poll`'s frames, `gd_reason`'s text and seven more) is a
  second canary, `NAME:out`, in which every byte K wrote is flipped, so
  an adapter that calls K but uses Rust's own data is seen too.
- The stock suites are the control (WORKAROUNDS item 7): check.sh does
  not stop on a stock failure, and evidence.py requires every integrated
  test to have the stock outcome, by name. A test that fails in both
  (`generated_frames_are_current_and_stale_seeds_fail` without `bun` on
  the PATH, for example) is recorded, not hidden.
- `oracle/large.rs` (R12) validates three 300 MB frames, built once
  against the stock crate and once against the adapted one, with equal
  output required. The adapter's old word estimate (16 words a byte)
  passed `u32::MAX` there and panicked; the image now grows from the
  measured need (at most 1.34 words a byte to decode) and never past
  `u32::MAX` words. It runs in `oracle/adapter/native.sh`.
- `oracle/sweeps.py` checks `mutation-sweeps.tsv`, the kmutate sweeps
  recorded with hashes of the swept file and of everything the sweep
  command read, and the compiler pin. A row whose hashes or pin no longer
  hold fails the check; that file is swept again rather than its count
  replayed.
- `shared/check.sh` checks the K forms published for other crates
  (EXPORTS.md: Handle, Command and ShaderKey), using a separate consumer
  that imports them. It runs their tests on every native arm and in
  Wasm, verifies each file under Lean, and runs `shared/probe.rs`. The
  probe compares the handle table with Rust's validator, the command
  stream with Rust's `encode` and `encode_live`, and key order with
  Rust's. It takes the stock rlib and its dependencies' directories from
  cargo's JSON messages, and checks that the generated pushes in
  `shared/command.lsrk` are what `shared/gen_commands.py` writes.
  check.sh runs this stage last, and evidence.json records it under
  `published`.

Scalars are raw `u32` bits throughout and the device does no float
arithmetic, so there is no NaN result to compare by class (R4); every
value is compared bit for bit.

The 16 validation vectors over 10,000 bytes (37209, 57154–57159,
57187–57190 and 57202–57206) each run whole, unreduced, as their own
three-arm `laser test` job (`oracle/arms.py large`), with a word loan
sized from native replay. `large.json` and `evidence.json` list every
vector Pilot ran whole with its byte and word sizes. Each job has a
600-second limit by default (`LARGE_SECONDS=0` removes it). A timeout or
failure is recorded for that vector, the remaining jobs still run, and
the evidence step fails. Only passing jobs are cached.

`./check.sh bench` runs the paired decode workload. For the separate
mutation sweep, from this directory run the following for each source,
then record it in the ledger (`trial.py` is already the cheapest stage
that refuses: recorded vectors, no Rust build).

```bash
kmutate view.lsrk --root . --run 'python3 -B oracle/trial.py' --max 40 --jobs 2 --seed 9 --out view.tsv
python3 oracle/sweeps.py record view.lsrk 9 view.tsv - 'python3 -B oracle/trial.py'
# a published file: the K tests first, then the probe against the stock rlib
(cd shared && kmutate handle.lsrk --root . --fast 'python3 -B check.py tests' --run "python3 -B check.py trial $RLIB" --max 40 --jobs 2 --seed 8 --out handle.tsv)
```

The trial reads the copy's sources.order, builds with forced checks,
runs the direct tests and compares against committed answers: vectors,
sessions, schemas, corpus and the Rust native example sets
(`oracle/committed/native-examples.xz`). Consecutive validation cases
with identical bases may share a committed setup. Survivors judged
equivalent are listed with a reason in mutation-survivors.tsv. The full
runner also repeats the 28 original and 13 audit mutations.

`tests/squeeze.lsrk` is generated by `oracle/squeeze.py` from committed
vectors; regenerate it after changing those vectors.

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
| Handle<K>::new, Kind and Buffer, Texture, TextureView, Sampler, ShaderModule, BindGroupLayout, BindGroup, PipelineLayout, RenderPipeline, ComputePipeline | gd_handle, gd_Kind, index and generation with kind from schema; for other crates `GdHandle` and the handle table in shared/handle.lsrk | Client selects index, table enforces lifetime |
| Scalar::new, value | raw u32 bits, gd_finite and numeric predicates | Frame |
| BufferUsage, TextureUsage, Capabilities, all flag constants, contains, BitOr, Capability, has | schema flags, gd_contains, bitwise OR, gd_has | Client or device |
| Format::bytes_per_pixel, block_size, bytes_per_block, is_compressed, required_capability, row_bytes, block_rows | gd_pixel, gd_block, gd_bytes, gd_compressed, gd_cap, gd_row, gd_rows | Pure |
| SampleCount, VertexStep, VertexFormat, Topology, Cull, FrontFace, IndexFormat, Compare, StencilOp, BlendFactor, BlendOp, AddressMode, Filter, Stages, BindingKind, ColorLoad, DepthLoad, Store | gd_ schema choices of the same name | Frame |
| Size, ByteRange, Span, BufferDesc, TextureDesc, SamplerDesc, VertexAttribute, VertexLayout, BlendComponent, BlendState, ColorTarget, BlendConstant, StencilFace, StencilState, DepthState | gd_ schema records of the same name | Frame, retained descriptors after commit |
| BlendState::reads_constant, StencilState::default | gd_blend, gd_stencil and gd_default_stencil | Pure |
| BindingLayout, BindingResource, Binding, PipelineDesc, ComputePipelineDesc, ComputePassDesc, ColorAttachment, DepthAttachment, PassDesc, Viewport, Rect | gd_ schema records and choices | Frame and committed table |
| AdapterIdentity, CompletedImage, SurfaceId, Presentation, PresentTarget, ReadbackId | schema records and choices, u32 surface, u64 readback | Client, table holds attachments and adapter |
| ShaderKey, ShaderBindingReflection, ShaderEntryReflection, ShaderReflection | gd_ShaderKey and corresponding gd_ records; for other crates `GdShaderKey` and the module table in shared/shader_key.lsrk | Bundle |
| Command (all 41), Frame, picture | gd_Command, gd_Frame, gd_picture; for other crates the `GdStream` pushes in shared/command.lsrk | Frame, recorder retains accepted frames; a GdStream's caller owns its command and arena loans until submission |
| DecodeError, encode, decode, Frame::encode_live, decode_live | gd_error, gd_encode, gd_decode with mode | Codec owns cursor, output length and checksum |
| Refusal, SubmissionId, Reply, ReplyBody (all ten), presentation_outcome | gd_ records and choices, u64 id, gd_outcome | Recorder until poll, then caller |
| encode_replies, decode_replies, reply_schema, reply_examples, frame_schema, frame_corpus, bin/frames | reply codec mode, gd_schema, gd_example, gd_corpus, gd_files | K produces bytes, host owns paths and process launch |
| SurfaceState, Event, Action, Lifecycle::new, state, generation, may_submit, apply | gd_Life, event and action tags, gd_life, gd_active, gd_apply | Lifecycle owns attachment, independent idle flags and generation |
| FrameExecutor::Binding, wait, updates, poll_by, expires, visible, rate, register, end_generation, close_retained_generation, recover | Rust only | Executor owns clocks, binding, waits, deadlines and device replacement |
| Wait, TargetKind, NoticeWake::with_signal, bind, arm, interrupted, frame_thread, replies_ready, take_feedback, signal | Wait and TargetKind remain Rust, gd_Wake and gd_notice handle notifications | Shared wake owns epoch and feedback, host owns thread and callback |
| ResourceTable::new, generation, capabilities, reset, with_adapter, attach, detach, commit | gd_init, table header, gd_reset, gd_adapter, gd_surface, gd_commit | Session owns keys and retirements until reset, attachments survive reset |
| ResourceChanges, entries_visited, entries_kept, equality | transaction delta, visit and cache counters, gd_changes_equal | Validator until commit or rollback |
| arena, create_key, validate, validate_whole, validate_native, validate_native_whole | gd_arena, gd_kind and handle index, gd_validate with run and native modes | One frame borrows the base, stages changes and reports first indexed refusal |
| ValidationView::texture, attachment, attachment_size, layout, bindings, group, compute_group, view_mip, drawing | gd_begin, gd_step, gd_inspect, gd_preflight_error | Borrowed for a command, executor owns preflight |
| Device::capabilities, generation, compiles_source, submit, poll, Submissions::submit | Device trait stays in Rust. Recorder uses header, gd_submit and gd_poll. gd_next increments IDs, gd_submit_next combines these for the recorder | Rust dispatches generic submissions and answers compiles_source |
| Recorder::new, with_adapter, attach, set_visible, has_replies, frames | gd_init, gd_adapter, gd_surface, gd_visible, gd_frame and queue headers | Recorder owns accepted history and pending replies |

## Calling convention

The generated Rust module lives in `$CARGO_TARGET_DIR/device-audit/abi/device.rs`. Indices start at
zero and all storage loans to a call must be disjoint. Treat the words as
opaque across calls. Only use indices from the current image. Grow a short
loan by copying its prefix without shifting it. Drop the whole image to
release the session.

- Initialize a table once with gd_init on at least 386 words. Add surfaces
  and adapter identity before validation. Session words 5 and 6 report
  generation and capabilities. The table owns the live and retired keys.
  Descriptor storage lives until reset. Reset preserves current attachments.
- gd_validate checks one recorded frame. With runs enabled a repeated draw
  or bind reuses the saved answer. Use runs disabled for the whole check.
  Success stages one delta. Commit it once or cancel. Command errors report
  the first zero-based index in word 16 and text via gd_reason. Words
  17–18 and 19–20 hold visited and kept counts. Refusal rewinds allocation.
  Status 112 means exhausted storage and 113 indicates protocol misuse.
  Validation reports codec failures as 1000 plus the codec status.
- For native preflight call gd_begin with native enabled. Call gd_step
  once per command while word 45 equals 1. After each successful command,
  use gd_inspect only during that loan. Results in 60–62 are borrowed.
  A lookup error is in word 15. Read its reason and clear the error before
  continuing after a handled error. An executor refusal via gd_preflight_error
  rolls back on successful message transfer. A short loan can be retried.
  One final step checks closure and changes word 45 to 2 for commit.
- gd_submit commits accepted frames, queues refusals and records picture
  answers. Words 48 and 49 count frames and pending replies. gd_poll drains
  only on success. A zero status indicates successful processing, including
  a submission answered by a refusal. Retained history prevents a table
  reset. Pending replies grow down from the end of the image. Word 54
  counts their words and 55 marks the end. Growth preserves the old image
  and gd_alloc relocates the queue on first use. A successful poll
  releases all queue storage. Discarding the entire image releases
  accepted history too. gd_submit_next returns zero on failure or ID
  exhaustion. The Rust Submissions API panics on exhaustion.
- Codec modes 0, 1 and 2 mean recording, live frame and replies. The web
  flag selects browser variants and length rules independently of compiler
  target. gd_decode uses word 0 as allocation cursor and sets word 1 to
  the root. Start a standalone decode with zeroed storage. gd_encode
  publishes byte length in word 2 and scanned length in word 3. Use
  gd_error for decode status. Status 10 requests a larger loan.
- gd_files asks for operations 1 through 4 in order. gd_file_name supplies
  a path relative to ring. gd_file_bytes fills the three file loans.
  The host performs writes and launches Bun. Success, failure or cancellation
  advance the state to the next request or a terminal result.

## Adapter boundary

The adapter installs only in scratch. Public typed values are projections
of the K tree. Rust supplies trait dispatch, numeric bit casts, borrowed
slices and thread or process operations. The standalone validation adapter
imports the typed base each call and projects staged changes into the Rust
table interface. Standalone commit, reset, attach and detach remain Rust.
The persistent recorder keeps its K image and also holds a
Rust slice for frames(). Its projected values cost extra memory. Four Format
const methods become runtime calls in the adapter. Rust retains test-only
fault bodies, private wire construction helpers, and the original tests.
The shared wake uses a host mutex and K state. The original atomic
implementation remains a portability gap. The fixture binary is tested
through explicit file requests in scratch. Shipping code never calls K.
