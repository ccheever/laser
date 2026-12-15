# Painter trial

These observations follow the commits in order. Later sections update
earlier ownership notes. See [the final file ledger](coverage.csv)
for current status.

All 26 tags including the operators in gpu_tests.rs agreed on both predicates.
The oracle uses the entire Rust enumeration in declaration order. The two
threshold mutations fail the same replay. No bounds or overflow obligations.
[Paired times](oracle/bench.csv) for 1.3 million unbounded calls after one warmup
give medians near 1.99 ms Rust and 3.10 ms K. The second Rust control
takes about 1.92 ms. Both predicates have zero heap and retained bytes and a
one-byte result. K includes a foreign call per tag. This microbenchmark
does not estimate frame cost or demonstrate replacement parity.

## Contours

The harness runs the six coverage fixtures against stock Rust with a local
interceptor around rasterize. It records the actual verb streams, matrices,
closure flags, points and credit. It also exercises both coordinate-box
regressions, finite and exhausted curves and seeded polylines. K allocates
depth-first work stacks and point buffers, clips in f64 with product residuals
and publishes only complete results. The host still converts Vecs and retries
a short output loan. The adapter runs from scratch/adapted, with the original
tests. The dependent's first doctest link missed the generated rlib directory.
The K workaround for the arena pop proof is in the lane blocker report.

## Stroke expansion

K owns deduplication, directions, joins, caps, winding correction, credit and
patch clipping. The adapter passes the user contours, style and transform.
54 additional cases cover all nine cap and join combinations with repeated
points, an antipodal turn, both closure modes and three allowances. Both
stroke seeds failed. All 51 dependent tests passed. Painter's six wgpu
failures also occur on stock Rust. This is partial integration evidence.
The device vendor is the available partial port. Keep joined geometry
sources because the updated sibling imports exclude f32 and nested records.

## Sparse coverage

K builds stable strip-local edges, cuts at crossings, integrates boundary
ramps, sorts events with a stable merge, and coalesces solid and masked
spans. The 30 Rust raster calls in coverage_oracle.rs matched every span
field and byte in all three arms. Release counters are zero, with debug
counters exercised separately by Cargo in the adapter. The adapter still
materializes Rust masks for later consumers. Sorting new edges by insertion
may be quadratic on descending inputs. This needs a separate timing study.

## Mask composition

The fractional 9 by 9 clip fixture caught seeding the ignored clip in
integration. Removing the rounding bias still passed for two half pixels.
An eighth-pixel offset exposed the difference. Keep both inputs. Rust
retains saved Rc states in the adapter, with K computing scissor detection,
crop, intersection and outside gaps. K also has a flat stack primitive.

## Shadow blur

K bounds the control hull, accounts for reachable offscreen pixels, rasterizes
the shifted contour and filters the image. Private reference functions are
compiled directly from the pinned Rust modules in the harness, alongside
the linked public API. The mask oracle compares small shadows at eight
deviations and the integration tests check edges and filter counts on
larger canvases. Sixteen charge comparisons include nonfinite inputs and
the two step-law sizes. A maximum u64 is the ABI refusal sentinel. Inputs
larger than a job's approved budget must never enter the filtering path.
The adapter still owns list-level admission.

## GPU blur

The tile planner writes ordered canvas, row, column and stripe copies and
saves. Tests compare all fields for the four private halo cases plus two
boundary cases, eleven weight arrays and two packed uniforms. The exponential
uses local range reduction and a polynomial. Matching the sampled f32 bits
does not establish rounding parity for every sigma. Rust still converts
straight tint and owns pipeline and frame commands. The six integration
failures precede GPU execution.

## EXGL

The harness intercepts both EXGL fixture functions and adds a v2 document,
invalid UTF-8 and 80 deterministic byte changes. All 318 calls matched on
optimized native, forced checks, Pilot and Wasm. Six seeded mistakes were
caught. Decoder scratch is unpublished on negative status. K handles
little-endian fields, versions, lengths, finite bits, source ranges and error
order. Base snapshot 001 supplies UTF-8 validation. The adapter converts
Rust strings and vectors. Whole documents are bounded by u32 loan lengths.

## Frames and replies

The engine oracle runs a copy of the stock modules with a private observer
added. It compares all WGSL bytes, instance layout, offsets and four instance
records, then snapshots the painter across submissions, backpressure, trim,
loss, rejection, embedded reply, rebind and reset. The first 161 vectors
and 16 mutations passed. K owns the word representation and transitions.
The adapter copies the fields to and from the original structure on each
operation. It still retains diagnostics, unrelated reply objects, device
handles, batches and the executor loop. This separation is expensive.
The WGSL files are the pinned shader data, including the painter prefix
extracted from shaders.rs and its destination suffix. The K build embeds
the bytes and concatenates the two parts. The adapter exposes the original
string constants at compile time for Rust callers.

## Shelf placement and ink

K owns shelf sizing, search, last-use ordering, flight pins, rebind, reset,
eviction, placement, staging charges and padded uploads. Five bank traces
of 52 steps include the 64-pixel unit case. Ten bitmap cases include short
and excess pixel buffers. Reversing the age comparison initially survived.
The trace now fills three equal shelves, touches the middle and forces
replacement. The bank uses linear key search and compaction instead of the
Rust hash map. The host still lends storage and retains the dual bank
container, pending upload queue, raster callback and Arc pixel cache.
60 more comparisons check RGBA byte order, premultiplication, clamping,
floored ink and straight blur tint. Checked u64 multiplication initially
failed the Wasm link with undefined symbol __multi3. A prechecked binary
product in K works on both targets.

## Destination reads and saved clips

28 copy fixtures check span splitting, stable row order, per-chunk cost,
exact box placement and grouping, per-pixel shading, fractional erase and
addition and all three refusal counters. The replay compares span metadata
including byte lengths. The bridge borrows the corresponding byte ranges
from the original spans. K computes the source index and range. The
adapter keeps the VecDeque of batch objects, the Rust error strings and
fragment names. The first combined link failed with duplicate symbols
laser_gp_capacity and laser_gp_fits. Scope these two helpers to the copy
library at join time. Separating the comparison of batches from the cutting
of spans resolved a Lean cutpoint failure in the test fixture.

The K clip stack owns full snapshots with a length trailer. Saving a large
mask now copies it. The original shared an Rc. Saved states are tested
across six transitions and the reverse sequence, including scissor over
mask and fractional intersections. The adapter holds the public mirror and
lends storage to K. In addition to the routine Cargo suites the adapter
runs all seven ignored hourly tests serially.

## Paths, turns and list replay

The path trial grew to 336 geometry comparisons. Rounded corners include
reflected boxes, signed zeros, invalid radii and common scaling. The
antipodal arc uses a direct private Rust oracle. The reduction in turn.lsrk
comes from examples/exact3/game/math/turn.lsrk with local names and shared
records moved to types.lsrk. The old polynomials disagreed on 1,324 of
100,000 generated bit patterns. Host sincosf coefficients brought the
mismatch count to zero on the finite values in five million generated
patterns on this Linux host. The smaller committed suite retains sample
misses. Other libm implementations may differ. The workaround note about
constant promotion led to binding f32 factors locally before arithmetic.

K appends owned variable-length command records, walks them and checks
command admission. Rust still retains the public Vec and dynamic shader
objects. The engine oracle checks list prefixes, coverage runs, blend
selection and refusal. The browser-shaped device test drives 64 and 1,024
rows. Its K replay uses the stripe width, coverage cost, hold schedule and
submission logic to check all five counters. The unmodified adapter tests
also exercise both deliberately broken drivers.

## Integration limits

The stock and adapter Linux runs fail six times at
`tests/glyph_and_blur.rs:136:88`. Representative output follows.

```
called `Result::unwrap()` on an `Err` value: "no adapter; fix: install a GPU driver: No suitable graphics adapter found; noop support not compiled in, vulkan drivers/libraries could not be loaded, metal support not compiled in, dx12 support not compiled in, gl support not compiled in, webgpu support not compiled in"
```

The unavailable Metal executor and shader baking also exclude the Mac-only
tests from this run. Keep those rows below replayed. Device absence says
nothing about pixel parity or about the remaining Rust orchestration.

[Process peaks](oracle/memory.csv) from separate Linux runs of the paired
binary were 2,772 KiB for the Rust sweep and 2,776 KiB for K. These include
runtime, shared code and page rounding. A four-KiB difference here is not
evidence of an extra allocation in the K predicate.

## Resources, passes and positioned glyphs

The command oracle calls stock setup for base, destination, glyph and blur
resources, including both target formats, the flight slot bind groups and
release masks. It compares all 37 pipeline descriptors including their
entry point bytes. bindings.lsrk uses the copied device schema constants.
The pass observer feeds the stock encoder's own pass loop with step inputs
and compares commands and resulting pipeline masks. K schedules lazy
creation, pass boundaries, copies, scissor and constant state, and both
blur axes. The Rust device owns the actual GPU handles.

The geometry replay now has 384 cases. The new ones include positioning,
bearings, repeated keys, bitmaps with missing bytes, decorations and
sparse clip masks. K uses local pixel floor and round helpers. The native
adapter also runs the private repeated-glyph test with 4,096 occurrences.
The test requires one rasterization and one shared pixel buffer.

The additional wire check serializes each frame with the pinned Rust
device codec, prefixes its length, and compares the entire stream for two
independent builds. It uses all 61 calls from scenes and base, plus 11
calls constructed with the glyph and blur fixtures, against the same
synthetic rasterizers. These are fresh painter sessions with immediate
successful completion replies. This measures neither shader execution nor
image equality, memory caps on Metal, nor the timing of a real device.
The integration suites separately test delayed retirements. See
[evidence.json](evidence.json) for the per-scene lengths and hashes.

## Device driver and list bridge

The adapter packs all nine kinds of command into the K list. K advances
over the records and selects admission, empty-path skips, group barriers
and refusals. Rust still holds the original list for its dynamic objects
and dispatches geometry requests. The production raster lookup now uses
K key slots indexing a flat loan of optional shared bitmaps, including
failed rasterizations. A private test accepts HashMap and keeps a map
conversion at the test boundary. The glyph and blur queues now use flat
slots with a consuming K cursor. This retains slot storage after a pop.

The driver adds 134 vectors and 18 negative controls. Checks include
turns, shader availability, texture pitches, partial coverage rows,
both uniform buffer offsets, tile and mask limits, continuation widths,
RGBA samples and signed zero in blend constants. K owns frame byte range
publication, using the executor's loan. The adapter resizes and zeroes
that loan before each append. Admission also copies the command payloads.
These costs are absent from the predicate timing. The device callbacks
and dynamic shaders remain Rust. The six integration failures and the
wire match are unchanged after installing these transitions.

## Batch producer

The native encoder body now calls the loan bridge. gp_work chooses the
next span, glyph, tile, batch release or flush. It owns copy group
admission, span continuation, atlas offsets and staging limits.
gp_placed picks the glyph pipeline and packed origin, and gp_pair builds
the two blur uniforms. The driver join scopes shared helpers from
encode.lsrk and gpu_blur.lsrk to avoid static archive symbol collisions.
A mutable take or tail yielded an immutable slice. I copied one 64-word
temporary per axis into the final loan.

Twelve more comparisons inspect stock instance fields, texture pipeline
selection and the full two 512-byte pairs with and without masking.
All four extra negative controls were caught. After replacing the
encoder the native wire matches and the Cargo outcomes are unchanged.
The step and output vectors and lifetime of the input batch objects are
still in Rust. This is a material remaining ownership cost.

## Upload queue and remaining boundaries

K selects the bank for direct cache hits. A queue of seven-word upload
records owns a read cursor, count and the used prefix of a padded byte
slab. Push checks both loans before publication. Drain returns ranges in
order and resets the header after the last record. The queue retains its
backing capacity. The adapter still makes a temporary padded bitmap and
copies bytes out to the public Vec. Ten stock traces include repeated
keys, both formats, callback misses, empty drain and clear before drain.

The four partial rows all exchange Rust-owned objects. The unmodified
API exposes the PaintList Vec and the clients pass Arc shader objects.
The replay keeps typed batch objects across calls, including the shader
and shared rasterizer outputs. The encoder has to present a device Frame
and keeps the intermediate step and byte vectors in Rust. K drives
requests, admission and charging, but the remaining allocation, dispatch
and release are enough to preclude full ownership. A scalar callback
probe, a mutable slice probe and the Wasm arena failure are recorded
in the lane's BLOCKERS.md. The callback diagnostic concerns direct calls.
A broader change to lifetime management across calls would be needed to
remove the rest of the Rust data structures.

Local helpers include stable event sorting and edge insertion in raster,
f64 residual products in path, turn reduction and sincos polynomials in
turn, range reduction for exp in gpu_blur, pixel rounding in positions,
packed little-endian fields in glyph, and checked wide charging in atlas.
The K device snapshot provides schema tags. The wire comparison uses
the original device crate for serialization on both sides. No device
implementation or shader execution is counted as painter work.

## Verification at handoff

| Library or replay | Vectors | Mutations refused | Wasm cases | Lean approved | Residual |
|---|---:|---:|---:|---:|---:|
| Predicates and geometry | 410 | 29 | 26 | 775 | 344 |
| EXGL | 318 | 6 | 318 | 188 | 69 |
| Engine | 511 | 46 | 511 | 478 | 340 |
| Copies | 28 | 8 | 28 | 93 | 118 |
| Driver and producer | 156 | 26 | 156 | 249 | 82 |
| Total | 1,423 | 115 | 1,039 | 1,783 | 953 |

Lean totals count each archive build, including repeated helpers. The
first Wasm build of the queue observer failed with
`error: wasm32 Lean certify gate failed (481/662 sites Lean-certified)`.
Binding three loop bounds before the loops let the same tests compile.
The three arms, seeded changes, Wasm and native integration were rerun
for the final driver against the earlier verified archives and the same
pins. The command in check.sh runs all groups in sequence.

The final adapter passed 46 regular tests plus seven ignored tests run
explicitly and 51 dependent tests. All six remaining failures have the
stock adapter discovery diagnostic above. The wire comparison matched
763,664 bytes across 72 frames. No rung 3 claim.

## Compiler update 2

The scanner used an earlier revision of the painter. The checked-out ramp,
partial area and miter already bound the constants locally. Make the
rounding points explicit too. Two private ramp comparisons retained from
the Rust implementation distinguish 0x3f3d2391 from 0x3f3d2390 in the
quotient and 0x3f206781 from 0x3f206780 for the signed partial. Both
passed the three arms on 378c10b8. No extra storage crosses the ABI.

The miter probe uses a width with bits 0x40b8b334 and the open centerline
(-1,0), (0,0), (1,2). The miter x coordinate is 0x3fe44d42 in the
unmodified Rust result and 0x3fe44d43 with a widened square. The updated
three-case replay passed in all arms. The square is a local f32 in K.

The audit uses the joined declarations of each archive. The only eq_at
call uses a literal. It now checks the remaining length even when a
caller asks for a missing fragment. The joins reject duplicate names.
I also disambiguated four names that appeared in separate archives.
Every arena in production uses zero for the unlimited budget. There are
no signed i64 slice arguments. The Wasm linker gets an explicit 1 MiB
stack for local fixture arrays. The 32,768-word geometry destination
runs on native targets. Base snapshot 004 supplies the UTF-8 validator.

## Compiler 378c10b8

The native import subset still excludes the floating point records and
slice functions exchanged by these modules. The harness joins declarations
and rejects duplicate names before compiling. Three new Rust vectors cover
intermediate f32 rounding in the strip ramp, signed area and miter. The
caller supplies the Rust tree, compiler and cache paths. Wasm receives a
1 MiB stack.

### Command publication

All five public list methods publish through the K record stream and
translate the result back to the required public tuple field. Clients can
also initialize that field directly. Replay imports it once, then gp_visit
advances both the word cursor and opaque loan index, refusing inconsistent
final counts without publishing either. A Rust iterator no longer selects
the command alongside it.

### Glyph loans

The K index points to a parallel completion array. The bitmap belongs to
the open rasterizer. K commits negative, empty and drawable outcomes and
refuses double completions. A second lookup of a missing glyph stays
negative. The adapter only converts keys and performs requested calls.

### Encoder buffers

The driver owns the live prefix of the caller's step slab. It combines
adjacent draws, handles copy and blur barriers and refuses short buffers
before publishing. Instance, coverage and uniform uploads all use gp_bytes
to populate caller-provided storage. The typed Step conversion supplies
device requests with the original Rust types.

### Replay resources

K interprets the ink tag, converts floored channels, decides transparency
and requests samples for opaque shader loans. It folds emitted batch
descriptors after clipping to determine which resources the executor must
create. The bridge still has typed batch construction and storage.
