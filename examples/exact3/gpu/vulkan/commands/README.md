# Vulkan command recording

This group owns the eleven paths in [coverage.csv](coverage.csv). The table
gives the target interface, including restricted Rust exports. The ledger
tracks which parts have executable evidence. The driver owns execution.
Handles cross the boundary as opaque u64 values. The queue retains backing
objects and lends admitted command data through recording.

| Rust module and items | K counterpart | State and lifetime |
|---|---|---|
| encode · Work, classify, records_after_skipped_acquires | GvWork, gv_classify, gv_commands_classify | A caller lends one command at a time for lazy classification or the complete span for classification plus skipped acquire and target checks |
| encode · UPLOAD_RUN, Recording, new, run, access, transfers, present_held | GvRecording, gv_commands_frame, gv_commands_minimums, gv_commands_handoff, gv_commands_image, gv_record_step, gv_commands_upload | One private recording owns ordered effects, upload regions and leases until abort or transfer to flight. Access owns hazards, belt and query storage |
| encode · zero_compressed_block | gv_commands_zero | Two immutable little-endian words per format |
| render · pass | gv_commands_scopes, gv_commands_render, gv_commands_legacy, gv_commands_viewport | A pass owns changed bindings, layout, dynamic constants, draws and counters. Objects lends attachment and pipeline data |
| compute · pass | gv_commands_compute, gv_commands_minimums | One pass owns descriptor and pipeline state and requests hazard operations from access before each dispatch |
| ffi/commands · SharedPool, new, handle, PoolCache, InFlight, (), DedicatedPools, take, hold, recycle, destroy_cached | gv_commands_pool, GvEncoderLease | Context keeps shared cache, paced queue keeps dedicated pairs. Each encoder takes one loan until drop |
| ffi/commands · Context::command_pool_info, begin, destroy_cached_commands, Encoder, cmd, cx, OwnedEncoder, commands, Drop | gv_commands_encoder, gv_commands_retire, gv_commands_session | K requests creation, allocation, reset, begin and release. A flight holds a submitted encoder through completion |
| ffi/compute · Context::compute_pipeline, Encoder::bind_compute_pipeline, bind_compute_group, dispatch, dispatch_indirect | gv_commands_pipeline, gv_commands_compute | Publish success or destroy failed non-null pipeline. Dispatch borrows bound sets and native buffers |
| ffi/encode · Encoder::barrier, zero_buffer, zero_image, start_pass, start_legacy_pass, end_pass, viewport, blend_constants, scissor, bind_pipeline, bind_set, bind_vertex, bind_index | gv_commands_graphics, gv_commands_barriers, gv_commands_native, gv_commands_render | K selects call and arguments from profile and pass. Host dispatch borrows the encoder |
| ffi/copies · Encoder::copy_buffer, write_image, read_image, blit_window, copy_image, draw, draw_indexed, draw_indirect | gv_commands_regions, gv_commands_native, gv_commands_render | K owns lowering and range arithmetic. Vulkan borrows region and draw arguments synchronously |
| ffi/borrowed · VulkanDevice::submit_to_image, drain_images, Target, draw | gv_commands_borrowed, gv_commands_classify, gv_record_step, gv_commands_view_retire | K holds destination views through the completed queue prefix. Lender retains the image even on failure |
| tests/support/draw_states · SHADER, WIDTH, DENSE, SPARSE, GROUPS, SMALL, launch_in, pipeline, group, vertices, instances, narrow, wide, draw, indexed, indirect, start, frame, launch, changes, Change, Invalid, name, change, pass, refusal, invalid | Rust fixture → gv_commands_render | Test owns the generated frames. Admission owns validation of invalid draws |
| tests/support/tests · clear, ffi/borrowed/tests · source | Rust fixtures → gv_commands_frame, gv_commands_scopes, gv_commands_classify | Oracle owns the frame and the driver pixel check |

Run `./check.sh` with the port environment and RUST_TREE pointing to
the pinned Rust checkout. `./check.sh bench` measures alternating pairs
of optimized viewport conversions with identical six-word inputs and
outputs. Report raw samples and process peak resident size. No parity
claim follows from this microbenchmark.

## Running the checks

Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR,
RUST_TREE, K_PIN and EXACT3_PIN from the port environment. The default
command checks the classifier, zero blocks and viewport through the
lead's harness. It then builds the remaining exports in join.txt with
the same Rust comparison and Laser replay, verifies each mutation
campaign, builds the published manifests and compares stock with
adapter runs. Each run uses a private copy under CARGO_TARGET_DIR.
The primary vectors belong to the combined oracle. The extended
vectors exercise the additional entry points and K admission.

- `./check.sh` writes [evidence.json](evidence.json). Inspect
  `integration` for actual Cargo outcomes. An identical ASTC failure
  about the absent validation layer is recorded and allowed by the
  comparison. It prevents rung 3. Other failures stop the comparison.
- `./check.sh test` reruns just the extended differential and replay.
  `./check.sh record` regenerates its vectors from Rust after a
  deliberate change to the oracle.
- `./check.sh joined` rebuilds the published graph in scratch and
  replays the saved words against native64 and wasm32. The default
  check also executes this replay and records [joined.json](oracle/joined.json).
- `./check.sh bench` prints raw viewport timings. Linux also reports
  process peak resident size. See [research.md](research.md).

The generated checker uses fixed seeds and actual Rust function bodies.
It instruments the generated native binding immediately after the foreign
call. For each export it substitutes the correct Rust result once per
comparison and requires a missing-call diagnostic. These controls cover
the differential interface. The live adapter reports its own reached
subset separately. Arithmetic NaNs compare by class and every other
float compares by bits. The snapshot check compares the shared radix
file to the newest published contents at run time.

## Boundaries

The production files take borrowed u64 word spans. Command indexes,
counts and device IDs must fit u32. Handles, offsets and serials retain
all 64 bits. Inputs come from admitted frames with live descriptors.
The caller discards an unpublished plan if the return code is 3 and
retries with a larger loan. Status 2 is a refusal and 4 means stale.
Streaming classification returns 1 when iteration should stop. The
original three exports retain their lead-defined short-input results.

A pass contains a twelve-word header followed by seven-word rows.
The input end and output event count occupy words zero and one.
The render walk receives pipeline and binding metadata. The scopes
walk resolves unsorted view loans, sampled reads and per-group
dependencies. Word 8 counts view rows and word 9 optionally points
to the draw span. The combined walk emits the draw trace after the
default scissor and before ending the pass. Compute uses the same event width.
Compute word 8 pins the registry generation. On a descriptor failure,
status 4 leaves its first error token in word 9. In a group row, words
4 and 5 carry the descriptor generation and error. The last word of
each dependency row is its read error. The live adapter takes an
already admitted pass, whose dependencies have no pending read errors.
The separate minimums reader needs the earlier immutable binding rows.

The frame planner takes a
thirteen-word header, unsorted picture rows and command rows, each
twelve words, and emits four-word events. K builds a sorted GvPictureEntry arena
and retains acquisition ordinals. GvSurfaceEntry holds the logical
readback extent and indexes full-width GvReadbackSlot IDs. It scans for matching
pass ends and consecutive writes. The optional length hint is checked
when present. A value of u32::MAX skips the hint.

Frame word 2 identifies a failed command. Word 3 is the error token.
A missing attachment view produces 1 and a nonfilterable borrowed
source produces 2. Words 4, 5 and 12 supply a failed operation, its
provider token and its command index for reconstructing the prefix.
Word 6 tracks drawer allocation, 7 counts retained leases, 8 and 9
describe the borrowed target and filterability, 10 enables timestamps
and 11 counts pictures. The frame trace is private. A failure prefix
is for cleanup and diagnosis only. It must never be executed twice.

The minimums reader takes a pinned registry generation, a pipeline
descriptor, a pass slot directory, bindings and sorted minimums. An
error token in word 8 is the first failure in lookup order. The
handoff reader consumes a 32-word header and 12 words per staging
chunk. It checks the complete pool identity at retirement, projects
the timestamp query pair limit, and separates returned chunks from
retained reads. The query fixture offers one free pool per call.

### Request numbers

| Operation | Meaning |
|---|---|
| 1793 | AllocateCommand injection |
| 1794 | Create dedicated pool for a family |
| 1795 | Allocate one primary command buffer |
| 1796, 1797 | Reset dedicated pool or shared command buffer |
| 1798, 1799 | Begin injection or begin a one-time command buffer |
| 1800 | Destroy dedicated pool |
| 1801, 1802 | Create borrowed destination view or record its transition |
| 1803, 1804 | Draw to the view or destroy it |
| 1805 | Held view awaiting release, an internal suspension state |
| 1806 | Free one command buffer in the shared pool |

Graphics requests carry family, path, extension, encoder and six input
words. Words 10 to 20 hold the dispatch and arguments. Rendering info
is a synchronous foreign loan. The barrier path takes profile, extension,
encoder, buffer count, image count and the legacy provider result.
Its eight returned words precede the input rows. Buffer rows have nine
words, image rows fourteen, and output rows add the Vulkan type.

Copy requests carry family 7 to 11, profile, extension presence,
region count, encoder and both handles. Words 7 to 16 return the
operation, loader, layouts, filter, handles, region count and Vulkan
structure type. Input rows start at 17 and outputs follow the input.
Widths are 3 for buffers, 13 for buffer/image, 17 for image/image
and 6 for blit. Each output begins with the region structure type.
Legacy rows have type zero. Blits expand to two equal ten-word ends.
The host supplies the native pointers during the call.

A complete queue session takes mode, shared handle, family, generation,
input end, event count and outstanding count. Seven-word rows carry
action, loan index or flags, serial, failure point, pool reply, buffer
reply and returned buffer. Action 0 begins a loan. Action 1 retires
the indexed acquisition on completion, with the original pool identity
and dedicated bit in row words 4 and 5. Action 2 drains cached pools
and action 3 requests the context pool with the supplied flags. Events
carry operation, target, argument and outstanding count. The session
checks closed histories with supplied native replies. For live requests
use the individual begin continuation and retire on completion.

The encoder and borrowed view continuations check generation and ticket
before resuming. Keep the error payload through rollback. The retired
encoder uses generation and completed serial. The synchronous queue
adapter uses local stages 0 and 3 to open submission and drain, and
stages 1, 2, 4 and 5 for run, surface status, wait and reap.
Other numbers in private traces are local to the corresponding walker.
Device operations use device wire tags. See the Rust logging methods
in [frame.in](oracle/frame.in) and [scopes.in](oracle/scopes.in) for
the ordered access, transfer, timestamp and presentation arguments.

Borrowed stage 0 accepts either a presentation verdict or the command
count plus two at word 5, followed by command triples at word 11.
Stage 7 checks presentation alone. On a reap error word 1 holds the
raw result bits and word 2 holds the stable Completed point. K writes the complete error in the word 11 byte span.
Foreign run, wait and surface errors return unchanged. A 96-word
output accommodates every named result and any signed 32-bit fallback.

View retirement uses a count, completed serial and number released.
Fourteen-word rows contain serial, submission, descriptor, pool, source
view, destination view, framebuffer, held flag and six returned arguments.
Only the ordered completed prefix may be removed. The queue dispatches
the returned drops and retains the other rows. The caller's image is
never one of the returned release arguments.

## Ownership still outside this group

The shared GvWork and GvRecording are target exchange types. Current
entry points use projections and explicit continuation storage. Queue
and objects must lend resource records and keep the live device,
native pool handles, flight payloads and native error tokens. Access must
allocate and map the staging chunks, track subresources and publish
reads. Ash must bind the native structs and execute driver calls.
The K tests import the lead's slots, device geometry, flight and picture
records, view and encoder leases and the admission pass checks. No new dependency snapshot is
maintained here. See [NOTES.md](NOTES.md) for missing connections.

There are 1,984 production K lines. Scaffolding includes
2,301 Rust fixture lines, 352 generator lines, 243 adapter lines,
109 other Rust lines including the benchmark, 945 K guard lines,
565 Python lines, 24 JavaScript lines and 26 shell lines.
These counts exclude generated bindings, extractions, reproducers,
vectors, saved reports and the parent harness.
