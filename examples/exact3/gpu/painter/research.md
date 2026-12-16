# Painter trial

These observations follow the commits in order. Later sections update
earlier ownership notes. See [the final file ledger](coverage.csv)
for current status and [the latest comparison](#compiler-3214567e)
for the current measurements.

All 26 tags including the operators in gpu_tests.rs agreed on both predicates.
The oracle uses the entire Rust enumeration in declaration order. The two
threshold mutations fail the same replay. No bounds or overflow obligations.
The initial paired times for 1.3 million unbounded calls after one warmup
give medians of 1.65 ms for Rust and 2.35 ms for K. The second Rust control
takes 1.66 ms. Both predicates have zero heap and retained bytes and a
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
materializes Rust masks for later consumers. The audit exposed
quadratic insertion on descending edges. K now merge-sorts edges, row
cuts, sweep positions and events. It removes duplicate cuts after sorting.
Intersecting edges still require the same pair checks as the Rust sweep.
The generated benchmark compares the complete mask at each input size.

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
larger canvases. The additional charge vectors at the u64
limit distinguish a successful maximum area from overflow via a separate
status bit. A job must pass the charge check before filtering. The
adapter presents the original box-pass interface and transfers the
scratch line and step count as well as the filtered samples.

## GPU blur

The tile planner writes ordered canvas, row, column and stripe copies and
saves. Tests compare all fields for the four private halo cases plus two
boundary cases, twelve weight arrays and two packed uniforms.
The weights call the base 006 binary64 exponential before rounding.
A private copy of the Rust tile functions substitutes libm::exp at the
single exponential call. The native integration suites use stock Rust
fixtures. The six remaining failures precede GPU execution.

## EXGL

The harness intercepts both EXGL fixture functions and adds a v2 document,
invalid UTF-8 and 80 deterministic byte changes. All 318 calls matched on
optimized native, forced checks, Pilot and Wasm. Seven seeded mistakes were
caught. Decoder scratch is unpublished on negative status. K handles
little-endian fields, versions, lengths, finite bits, source ranges and error
order. Base snapshot 006 supplies UTF-8 validation. The adapter converts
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

30 copy fixtures check span splitting, stable row order, per-chunk cost,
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
antipodal arc uses a direct private Rust oracle. The original rotation approximation
agreed closely with the Linux host and disagreed with the required libm
reference. The two audited bit patterns are permanent tests. Rotation,
radii and weights use the shared sincosf, hypotf and exp implementations
from snapshot 006. The math reference links libm 0.2.16. An independent
comparison records platform differences separately in evidence.json.
The ABI also exercises an infinite/NaN radius on a synthetic quarter arc
which public round_rect cannot construct.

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
binary were 2,304 KiB for each sweep. The small launcher measures each
child with wait4 so the Python runner's high-water mark cannot dominate
the sample. The numbers include runtime, shared code and page rounding.

## Resources, passes and positioned glyphs

The command oracle calls stock setup for base, destination, glyph and blur
resources, including both target formats, the flight slot bind groups and
release masks. It compares all 37 pipeline descriptors including their
entry point bytes. bindings.lsrk uses the copied device schema constants.
The pass observer feeds the stock encoder's own pass loop with step inputs
and compares commands and resulting pipeline masks. K schedules lazy
creation, pass boundaries, copies, scissor and constant state, and both
blur axes. The Rust device owns the actual GPU handles.

At this stage the geometry replay had 384 cases. The new ones include positioning,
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

The three partial rows all exchange Rust-owned objects. The unmodified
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

Local helpers include stable merge sorts in raster, f64 residual
products in path, pixel rounding in positions, packed little-endian
fields in glyph and checked wide charging in atlas.
The K device snapshot provides schema tags. The wire comparison uses
the original device crate for serialization on both sides. No device
implementation or shader execution is counted as painter work.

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
runs on native targets. The UTF-8 validator is now from snapshot 006.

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

## Compiler 9d7587d8 and the second audit

The nine paired rounds span 1.88–2.04 ms for Rust and 3.05–3.29 ms
for K. The second Rust control spans 1.95–3.03 ms. The K median is
slower on this scalar workload. Peak process memory remains tied at the
granularity of the measurement. The test does not measure a GPU replay.

All 408 geometry inputs now run in Wasm. Separate entry points for the
modes avoid a Lean loop cutpoint failure. Node must obtain a fresh view
of Wasm memory after calls that grow an arena. The overflow guard in
gp_blur_samples triggered an unresolved __multi3 on this target. For
positive factors the bound on height minus one is exactly the original
bound minus one. This form links and keeps zero products and the maximum
u64 charge available. The fit proof precedes the wrapping product.

A short loan exercises the deep rounded rectangle without allocating
76,692 output words in the replay buffer. It checks the full word count
and unchanged budget on retry. It does not compare the coordinates in
that case. The five new triangle variants compare contours and remaining
credit. Direct blur guard tests use narrow synthetic loans. The u32
area cap limits the internal K buffer even when a host pointer is wider.

The EXGL error strings moved to K. The adapter now obtains the message
bytes for each refusal as well as the status. The host still dispatches
raster callbacks and owns Arc bitmaps. gp_turn advances the driving phase
across poll, encode, submit and yield. gp_atlas_base sets the origin of
each submission partition. gp_extend changes the byte count only after
a complete copy, leaving both prefix and cursor intact on refusal.
The adapter still owns the frame backing store and typed steps.

The first instrumented run saw 104 of 106 direct sites. Passing a resident
glyph to insert_with and a populated raster cache to prepare_doc reached
the other two. The instrumented bindings now record Rust source locations
after successful returns. Reverting the blur module also drops a gp_ink
site even though the glyph module keeps using that binding.


## Compiler 335a4d45

Before changing the port I reran the full check at b6a8643bd. The
baseline commit d0aef39d5 recorded 1,449 vectors
on all three native arms and Wasm, 60 extra tests, 137 refused changes
and the 72 matching scene frames. Its five Lean counts sum to 1,913
certified and 1,024 residual checks. The unchanged and adapted suites
both failed six cases at WgpuDevice::new_native_comparison. The seven
ignored unit cases passed when selected explicitly. The dependent
passed 51.

### Ownership changes

The records in payload.lsrk define the numeric ABI. The native engine
imports the definitions directly. In the isolated three-arm suites the
same declarations are local so the tests can fill a FixedArray of flat
records. A borrowed row never includes a live pointer. A cursor and
range keep the payload accessible in the caller's backing slab.

* gpu.rs used a Vec of Reply and reconstructed pending creations after
  each transition. The reply row and its payload now go through K's
  FIFO. K resets both cursors after the last delivery or a generation
  reset. The adapter converts enum fields in both directions. The
  pending triples now survive directly in the session buffer. The API
  probe checks the device's reply examples, a skipped presentation,
  draining twice and clearing a nonempty queue. A zero-byte append at
  the exact end of a full loan distinguishes a valid append from the
  first request that exceeds capacity.
* glyph.rs now passes one GlyphInput into the two-bank placement
  operation. K calculates room, residency, upload size, padded geometry,
  coordinates and staging charge. The public probe compares 512 seeded
  sequences of placement, lookup, direct insertion, counts, and all
  upload bytes. The keys include both zeros, both infinities, a NaN and
  a subnormal as raw size bits. A width of 64 distinguishes the two
  formats at the 256-byte pitch boundary. Rasterizer callbacks and
  shared Arc identity stay with the host.
* encode.rs previously converted the merged step slab to a Rust vector
  and back into pass-planner words. The new journal consumes merged
  rows directly. It stores halo transfers, checks the two subranges
  and selects scissor geometry. A tile's uniforms are written when it
  is consumed, so issue no longer needs a second list of BlurTile
  objects. The adapter still owns incoming typed payloads and translates
  the requests into the device's Frame and Command objects.
* The destination and shadow refusal paths had three Rust format
  calls. K now selects the name of the composite operator and the
  exact diagnostic bytes. The probe forces all 18 fractional operator
  failures, a copy budget overrun, and an oversized shadow in both
  implementations. All 20 messages agree with stock.
  A short byte loan remains unchanged and receives the required count.

No source row changed status. Rows with host-facing work still have
substantial Rust ownership. A record shared across files cannot hold
the open Device or GlyphRasterizer trait, a retained Shade implementation,
or a variable-length Frame. The Linux test failures and macOS-only work
also remain. The direct area example now links on Wasm. There was no
reason to change the working arithmetic or its regression tests.

### An observed bit mismatch

The [submission generator](oracle/record_cases.rs) rotates signed zeros,
both infinities, NaN and a subnormal through fill opacity, ink components
and blur sigma. It varies the canvas from 32 to 256 pixels, including
both neighbors of the 128-pixel tile dimension. It compares the first
submission's complete wire bytes or refusal, unrelated reply delivery,
and the resulting charge and availability. This supplements the
multi-step scene replay. It does not execute the shaders.

The first run differed on 29 of 256 inputs. For opacity 0x7fc00001,
stock wrote 0x7fc00001 to the instance buffer and K wrote 0x7fc00000.
gp_ink now receives opacity as bits and sets only the quiet bit on
NaN before any float conversion. The added 72 ink vectors include a
negative signaling NaN. The six colors and both modes match stock Rust
by bits, and the 256 generated submissions match including 24 refusals.
An injected canonical NaN fails the new boundary case.

### Checking ownership

Four scratch substitutions restored Rust behavior for the reply
queue, cached count, step reader and refusal text. All four kept the value
assertions and stock atlas comparisons passing. The site check lost
gp_enqueue, gp_dequeue and gp_forget for the queue, gp_cache_count for
the count, gp_view for the reader and gp_refusal for messages. A control on
the same adapted sources exercised all 117 sites. The permanent suite
also checks the single caller and five-module reversions from the earlier
audit.

The [mutation ledger](oracle/mutation-counts.csv) has 23 unchanged
files with 775 byte-for-byte retained result rows on 9d7587d8. Eight
new or edited files ran on 335a4d45. The declaration-only payload file
had no eligible faults. The other seven rejected 276 of 280 changes.
Across both pins, 1,026 of 1,055 changes failed, none timed out, and
[29 survived](mutation-survivors.tsv). One survivor weakens a precondition
on the two banks. Both initialized loans have at least the five header
words by construction. The survivor is equivalent on that stated domain.

The timing sample is the operator sweep only. Across nine rounds the
first Rust series took 1.63–1.98 ms, K took 2.32–3.20 ms and the second
Rust series took 1.63–1.97 ms. Both recorded process peaks were 2,304
KiB. These process peaks cannot establish a GPU memory bound.

## Verification on 335a4d45

The full command used the compiler and Rust pins and the Linux
host recorded in [evidence.json](evidence.json). All vendored base files
match snapshot 006. K joins only the reachable shared math declarations.
Each archive was also built without the Rust checkout variables. The
five standalone joins agree with the corresponding oracle sources
apart from blank lines.

| Library | Fixed vectors | Changes refused | Wasm | Lean approved | Residual |
|---|---:|---:|---:|---:|---:|
| Predicates and geometry | 434 | 39 | 434 | 829 | 381 |
| EXGL | 318 | 8 | 318 | 225 | 81 |
| Engine | 583 | 46 | 583 | 571 | 419 |
| Copies and refusal text | 30 | 9 | 30 | 116 | 121 |
| Driver and producer | 156 | 26 | 156 | 268 | 96 |
| Boundary controls | 0 | 20 | 0 | — | — |
| Total | 1,521 | 148 | 1,521 | 2,009 | 1,098 |

In addition, 69 boundary tests in 27 files passed on the native arms.
Nine of those cases ran separately on Wasm. They cover color, inbox,
cache and journal. The 20 boundary changes in the table are deliberately
broken variants. Lean counts shared declarations once per archive.
Residuals keep runtime checks enabled. Of the 419 engine residuals,
55 occur in the journal, nine in cache and six in inbox. The journal
has 36 index checks and 19 arithmetic checks, including the seven-word
halo stride and the conversions between merged and compact steps.
See [the audit response](AUDIT-RESPONSE.md) for the earlier findings
and the separate kmutate sample.

The generated EXGL comparison matched 1,200,000 encodes and
1,200,000 decode attempts. Rust accepted 472,833 and refused 727,167.
The platform results below are for Linux-6.8.0-149-generic-x86_64-with-glibc2.39.
Every K comparison to libm 0.2.16 passed, with NaNs compared by class.

| Function | Inputs | Platform differences | Maximum ULP distance |
|---|---:|---:|---:|
| sin | 200,000 | 1,360 | 1 |
| cos | 200,000 | 1,302 | 1 |
| hypot | 200,000 | 2,544 | 1 |
| exp | 200,000 | 17,859 | 1 |

The descending-edge comparison matched each word of each mask.
These are single observations on a shared machine. Rust includes path
flattening and K starts with the flat points. The timings are useful for
spotting growth in the sort, with limited value as throughput estimates.

| Edges | Rust ms | K ms | Mask words |
|---:|---:|---:|---:|
| 2,000 | 4.868 | 15.628 | 103,010 |
| 8,000 | 20.378 | 64.984 | 103,010 |
| 20,000 | 61.286 | 181.942 | 103,010 |

The public probe and internal tests exercised 108 distinct K bindings
across 117 sites. The unit test trace used 84 bindings and the probe
used 63. Restoring five Rust modules preserved the answers but removed
12 required calls. Restoring premul_color alone kept all 63 probe
bindings visible and lost exactly one site, `gp_ink gpu_blur.rs:122:17`.

The adapter passed 46 regular painter tests, all seven ignored tests run
explicitly and 51 dependent tests. Six painter tests failed at the same
GPU discovery step as stock Rust. All 72 native frame hashes and
763,664 wire bytes agreed. The check wrote evidence and exited 1.

## Compiler 3214567e

The independent review of 03cc742837 found that the newest shared
snapshot included an updated index. The old check exited before
compilation. All nine vendored files match 007 in this run. The new
compiler's structured test report distinguishes failed test bodies,
invalidated executions and rejected entries. The check accepts only
complete runs with all requested entries accounted for. It also checks
the actual test count, all three arms and the process exit status.

### Hand-built masks

The rasterizer produces sorted spans whose endpoints fit in u32.
Callers can construct a SparseStripMask without either property. The
first replay of 19 new release inputs against the earlier K code found
five addition traps and two wrong bytes. The arithmetic issue and the
probe order interacted because Rust computes the endpoint before
comparing even the y coordinate. For a checked build, probing a
different element can change whether the operation panics.

Rust's partition_point on this toolchain starts with a base and the
full length. For each size above one it probes base + floor(size/2),
advances base to the probe if the predicate holds, and subtracts
floor(size/2) from the size in both branches. A last comparison can
advance by one. On the six unsorted spans in the audit, query (5, 9)
visits zero-based indices 3, 4, 4 and 3. The final index is 4, giving
byte 7. Implementing this sequence in K also removes the old u32
conversion of the mask length. A cursor test uses 8,589,934,593 spans
without materializing the backing store. Individual ABI byte loans are
still bounded by u32 lengths.

[The profile probe](oracle/lookup.rs) compares stock Rust with the
public method on the adapter. Each build runs six overflow queries,
the unsorted case and 8,192 generated probes on masks of 0 to 64 rows.
Lengths, endpoints, solid spans and byte payloads vary. The generator
sorts every second mask by the same tuple used in the predicate.
It compares the returned byte or panic on each invocation. It does
not compare panic formatting or source locations.

| Rust build | Matched | Panics on each side |
|---|---:|---:|
| Unoptimized | 8,199 | 1,247 |
| Unoptimized, checks off | 8,199 | 0 |
| Optimized | 8,199 | 0 |
| Optimized, checks on | 8,199 | 1,247 |

The test binding flips a result bit after the comparison and checks
that the public result changes. Signed zero gets a separate ordering
test in K because ordinary mask bytes can be identical even when the
ordering is wrong. The [audit response](AUDIT-RESPONSE.md) lists the
corresponding mutation failures.

### Remaining storage and calls

Mutable views of fixed record arrays now work from K. The inbox accepts
a row array along with the payload bytes and writes the next slot after
checking both capacities. Tile publication similarly advances the K row
count together with the halo cursor. The Rust side resizes the backing
loans and converts the public device types. K reads the packed cache
coordinates, dimensions, signed bearing bits and shelf from the chosen
bank, including on a hit with different supplied bitmap dimensions.
The three files remain partial for the retained host operations in the
[ledger](coverage.csv).

The four modified units were swept again on 3214567e. All 40 raster
and all 40 inbox mutations were rejected. Cache rejected 38 and the
tile journal rejected 39. The sample retains 735 faults from 22 files
on 9d7587d8 and 160 from five files on 335a4d45. The [raw data](oracle/kmutate.tsv)
and [equivalence arguments](mutation-survivors.tsv) cover all 1,055.
These samples are distinct from the deliberate changes in check.sh.

### Timing and memory

The latest [nine timed repetitions](oracle/bench.csv) have medians
of 4.770 ms for the first Rust control, 6.185 ms for K and 3.639 ms
for the second Rust control. The checksum was 250,000 throughout.
Both [process peaks](oracle/memory.csv) were 2,304 KiB. These numbers
cover the operator microbenchmark. Host contention is visible even
between the two Rust controls. The measurements do not establish an
end-to-end performance ratio.

### Verification on 3214567e

I ran ./check.sh in a Git archive of 0a6077c977 containing the painter
and all base snapshots, with fresh Cargo and Laser directories. The
implementation, checks and input vectors in that archive match this
checkout. All six regenerated vector files matched the committed bytes.
The five standalone K libraries built with the Rust tree variables
unset, and their source joins matched the check after blank lines were
removed. The [evidence](evidence.json) includes the complete compiler
and Exact3 pins.

| Library | Fixed vectors | Changes refused | Wasm | Lean approved | Residual |
|---|---:|---:|---:|---:|---:|
| Predicates and geometry | 453 | 40 | 453 | 832 | 381 |
| EXGL | 318 | 8 | 318 | 226 | 80 |
| Engine | 583 | 46 | 583 | 586 | 419 |
| Copies and refusal text | 30 | 9 | 30 | 116 | 121 |
| Driver and producer | 156 | 26 | 156 | 268 | 96 |
| Boundary controls | 0 | 28 | 0 | — | — |
| Total | 1,540 | 157 | 1,540 | 2,028 | 1,097 |

All 74 additional boundary tests from 27 files passed under native
optimization, sanitizers and Pilot. Wasm ran 19 additional tests across
color, inbox, cache, journal and raster. No archive lost Lean approvals
relative to 335a4d45. The remaining sites use runtime checks.

For generated EXGL inputs the encoder matched 1,200,000 times and
the decoder matched 472,833 accepted and 727,167 refused inputs. Each
of sin, cos, hypot and exp matched libm 0.2.16 on 200,000 comparisons
with NaNs compared by class. Against the platform functions the counts
of differences were 1,360, 1,302, 2,544 and 17,859 respectively, all
within one ULP. The descending-edge masks agreed on all 103,010 words
at each size. The single-run timings have the same limits as above.

| Edges | Rust ms | K ms |
|---:|---:|---:|
| 2,000 | 4.894 | 15.879 |
| 8,000 | 19.295 | 53.834 |
| 20,000 | 50.649 | 150.486 |

Tracing found all 119 sites and 110 distinct bindings. Unit tests
exercised 86 bindings, and the API probe exercised 65. The single Rust
reversion lost only gp_ink at gpu_blur.rs:122:17 while retaining the
same binding set. Restoring five modules removed 13 required bindings.
The stock and adapted paths agreed on 20 refusal messages, 512 cache
operations, 72 scenes with 763,664 wire bytes and 256 generated
submissions including 24 refusals. All scene hashes match the earlier
run. The comparisons stop at the device interface.

The painter passed 46 regular tests and all seven ignored unit tests
when explicitly selected. The dependent exact-canvas-painter passed
51 tests. The same six GPU tests failed in stock Rust and through the
adapter at WgpuDevice::new_native_comparison. The full command wrote
evidence and exited 1. This host has no suitable graphics adapter.
The ledger remains at rung 2.

## Round 3 on 3214567e

The [audit response](AUDIT-RESPONSE.md) lists the failing controls,
fixes and source locations. The integration evidence below supersedes
earlier results on hosts without graphics adapters. The test checkout
is a Git archive of 81ceaf4f03 with all base snapshots, a fresh compiler
cache and a fresh Cargo target. The five standalone archives also
built with the Rust tree variables unset. After blank lines are
removed all five source joins and the payload definitions match.

### Bit comparisons

Fixed replay uses Rust linked to libm 0.2.16 for the platform math
calls. The generated differential matched 200,000 inputs per function
against that reference. Against the host library the corresponding
differences were 1,360 for sin, 1,302 for cos, 2,544 for hypot and
17,859 for exp, with a maximum of one ULP for each. The prior arm64
review measured 19, 14, 2,544 and 17,923 respectively. Those counts
describe different host libraries. Neither series supplies expected
bits for the primitive tests. The eight target min/max comparisons
matched the native optimized Rust zero results on this x86-64 host.

The new public Gaussian test uses stock Rust and checks every output
word. All 200,000 radii and 7,200,000 weight words were identical on
Linux. The NaN row alone rejects the reviewer's previously accepted
change. The generated EXGL stream still produced 1,200,000 encodes,
472,833 accepted decodes and 727,167 exact refusals.

### Mutation sample

For the three changed families the final two-job sweeps each sampled
40 changes. The fixed-vector stage rejected 22 in gpu_blur, 33 in
clip and 22 in positions. Focused family checks raised the totals
to 37, 38 and 40. The remaining five changes have equivalent output.
The initial positions run had five additional survivors. Explicit
half-pixel, single-glyph and invalid-bound checks caught those five
on the second pass. [Raw records](oracle/kmutate.tsv) contain the
final passes. Across all pins there are 1,055 trials, 1,027 refused,
no timeouts and 28 [equivalences](mutation-survivors.tsv).

I matched the retained source and result bytes to Git archives of
ba5f25fb00, 04fd71172f, 0eb0c5b77a, f3825320fe and 25bc2f36c3. The
[manifest](oracle/mutation-inputs.json) identifies the archival program
and inputs separately from the checked-out program for each retained
unit. Historical results cover 935 trials. Only the 120 new trials
are measurements from this round. The check regenerates the active
hashes and compares the raw outcomes with the counts and survivor
reasons. A separate export with Y1 failed that check too.

### Timing and space

Over [nine repetitions](oracle/bench.csv) the operator sweep medians
were 2.567 ms for stock Rust, 3.194 ms for K and 2.563 ms for the
second Rust control. The checksum was always 250,000. The separate
processes each peaked at 2,304 KiB. These timings cover operator
classification only.

The edge-growth test returned the same 103,010 words at each size.
These are single observations on a shared host.

| Edges | Rust ms | K ms |
|---:|---:|---:|
| 2,000 | 4.388 | 13.200 |
| 8,000 | 18.843 | 61.371 |
| 20,000 | 54.691 | 160.613 |

The old clip stack copied a mask per level. The new save operation
borrows the original mask and retains one fixed row per level. In
a separate 300,000-level run of the same stock and adapted probes
the process peaks were 9,216 and 11,520 KiB respectively, below
the old adapter's cost at just 2,000 levels. The extra references
were gone after restoration. The tests compare Rc identity as well
as the restored image so a correct copy still fails the sharing check.

| Saves | Stock peak KiB | Adapter peak KiB | Restored spans | Mask digest |
|---:|---:|---:|---:|---|
| 2,000 | 3,072 | 3,072 | 1,536 | 6f0b21b2b7b5bd3e |
| 8,000 | 2,304 | 3,072 | 1,536 | 6f0b21b2b7b5bd3e |

The two runs use independent processes. Small differences in resident
pages can move the lower measurements in either direction.

### Clean integration

The full command exited 0. The regenerated six vector files match the
committed ones byte for byte. Every seeded change had at least one
failing test in a completed report. The boundary controls contribute
28 of the 158 changes. There are also 76 boundary tests on three arms
and 19 extra Wasm boundary cases.

| Library | Fixed vectors | Changes refused | Wasm | Lean approved | Residual |
|---|---:|---:|---:|---:|---:|
| Predicates and geometry | 456 | 41 | 456 | 831 | 370 |
| EXGL | 318 | 8 | 318 | 226 | 80 |
| Engine | 583 | 46 | 583 | 586 | 419 |
| Copies | 30 | 9 | 30 | 116 | 121 |
| Driver | 156 | 26 | 156 | 268 | 96 |
| Boundary controls | | 28 | | | |
| Total | 1,543 | 158 | 1,543 | 2,027 | 1,086 |

Replacing clip stack copy loops lowered the geometry approval count
by three. Two new zero-bound sites are approved. The net decrease of
one is accompanied by eleven fewer residuals. The u64 increment at
clip.lsrk:159 retains a runtime overflow check behind the max guard.

Stock and adapted Cargo tests ran against Mesa lavapipe 25.2.8,
a CPU Vulkan adapter. Both passed 52 regular painter tests, seven
ignored unit tests when selected, and 51 exact-canvas-painter tests.
Both doctest builds passed. A separate SwiftShader run matched the
52 enabled painter tests and doctests. I checked the bytes of 11
painter test files and all 36 Rust files under canvas-painter.
No file differed between the oracle and disposable adapter trees.

The 119 successful call sites covered 110 distinct bindings. The
unit tests called 86 and the API probe called 92. Independent result
perturbations caused 117 panics and two divergent traces. A control
that replaced one result with Rust's kept the same call sites and
survived its perturbation as expected. Removing that call lost one
site. Restoring five whole Rust modules lost 13 required bindings.
The stock comparisons matched on 32,796 mask lookups across four
profiles, 20 refusal messages, 512 atlas operations, all 72 scene
hashes and 763,664 wire bytes, and 256 generated submissions including
24 refusals. The frame comparisons end at the device interface.
The separately executed Vulkan tests exercise rendering and readback.

[Coverage](coverage.csv) records 18 files at rung 3. The other three
source files stay partial at rung 2 because Rust still owns the
host work named in their rows. Five files remain at rung 0. Eight
macOS-only cases were outside the Linux build. The prior reviewer's
Darwin results apply to the previous revision. The current checks
on this host establish no fresh Metal or arm64 result.
