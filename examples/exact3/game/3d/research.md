# Game 3D port observations

## Scope

The contract covers all 142 paths. The strongest evidence for each
path is recorded in its group ledger, with the root ledger owning
values. The combined check refreshes every landed group in isolation
and records their receipt hashes before running one native overlay.
[REPORT.md](REPORT.md) separates these runs from later isolated work.
The Rust crate remains the shipping reference.

The 91 fixed-integer records declare 502 fields. Their imported constructor
and readback tests catch provider drift. The one schema is frozen by digest.
Raw binary32 words retain negative zero and NaN payloads across typed calls.
They also let a record travel between native modules. The module graph constructs a material, applies a finish and validates
it in another file. On 3214567e both material and override encoders
also fill caller-owned buffers across that boundary. The graph checks
a short buffer and an exact fit for each encoder. All 91 records can
be edited by a sibling with a separate destination slice. Private
provider declarations and the tests that reach them still share a unit.

## Why the Wasm link differed across machines

The joined program needs overlapping row copies. A toolchain targeting
the original Wasm instruction set may emit a call to `memmove`. There
is no libc in this link. The wrapper enables bulk memory on Wasm alone.
The production unit and request 59 both reproduced the failure with
Clang 20's MVP target, then linked with the flag added. Each clean
output had zero imports and all 449 expected ABI functions. Off the
build path, I checked both 72-byte copies and the intervening flag for
256 rows. See [the controls](oracle/wasm-build.json) and
[the reproduction commands](BLOCKERS.md#friction).

## What the integrated evidence establishes

The combined release run covers the original 3D and sky programs
and separately checks the terrain and foliage receivers. The device,
renderer, game simulation and typed handles still belong to their
providers. The adapter lends their inputs and executes the operations
selected by K. The check compares all 16 shader expansions at six
capacities apiece. The 449 native early-return probes check that
independent clients can detect a bypassed export. They do not prove
every path through each export.

A direct probe can still pass after a Rust caller stops using K.
The [caller manifest](oracle/adapter/consumers.tsv) names a test or
client and a trace for each of 371 bindings observed across 19 traces.
The gate requires the completed call from that caller. It removes
one distinct call at a time in memory, leaving all other callers
intact, and requires each omission to fail. The other 78 bindings
have direct probes only in this comparison. A trace records that a
call returned. The separate substitutions test how clients use results.

The model shader adapter now saturates its output buffer growth at
the native slice limit. An insufficient buffer at that size stops
the retry. Compile-time checks cover zero, both sides of the doubling
boundary and the maximum. Replacing the saturating operation with
multiplication in an isolated build produced E0080 at 2,147,483,648.
The boundary check exercises the length calculation without allocating
a four-gigabyte shader.

The unfiltered development run on the same archive passed 354 tests,
ignored 44 and failed only the registration program. The installed
Bun predates the workspace requirement. The separately selected
paused-owner case reaches K but also fails when run against the
original Rust implementation, before the second draw. These two
checks prevent a clean all-tests result. The original assertions and
the runtime version check are intact.

One limitation of the native palette timing case is that repeated
composition can reproduce its warm-up matrices exactly even if the
repeat is skipped. The Wasm oracle now poisons the two output rows
in a separate test copy and requires both to be recomputed. Another
case rescales one inverse bind, so choosing the world matrix when
the checksum asks for the palette is observable. The ordinary
entry runs against the unmodified crowd matrices separately.

The joined library passed 374 replay batches and refused 1,544
directed edits on 3214567e. The native and Wasm Lean reports each
recorded 4,852 approvals and 3,766 residual checks. All 179 Laser
test entries, including the mutation batches, completed. Each original
client was also checked without a substitution before any seeded run.

## Three shared operations

The audit reopened eight source files. Their earlier receipts exercised
the rendering paths but left counter updates and a playback lookup
in Rust. The [ledger](SEAMS.tsv) counts 4,266 distinct lines. The
1,583 lines in the playback entry also occur in the animation entry.
No other crate owns these three records. [EXPORTS.md](EXPORTS.md)
gives their stable field order, call signatures and preconditions.

A catalogue and its in-progress pass each hold a G3ModelWork.
A stand-in may issue several commands, so the producer returns its
actual count and the draw pass charges it once. G3MotionBook embeds
the original animation readout. Clearing that readout preserves the
two live sizes. The pending count is a gauge. A new sync replaces
it even if no item was queued.

For playback, the adapter lends two buffers and the G3PlayingSlots
header. K edits the sorted prefixes, checks the returned lengths
against both capacities and publishes them together. The socket
callbacks search the published prefix. A stale key in a spare row
must stay invisible. The slot and scope lookups have different
strides and share the lower-bound operation.

The original stand-in and socket tests run normally first. The
[adapter check](oracle/seams.py) then suppresses one call at a time.
An edit reports success with untouched memory. A constructor returns
a poisoned first field. Eight substitutions reach comparisons of the
published work or child set. The bad slot constructor instead violates
the adapter's prefix check before a buffer loan. The native ABI check
also calls the motion constructor and lower bound directly. The Wasm
callers check invalid arguments and guard the output on failure.
These are separate checks of the same operations.

## Independent mutation checks across the crate

The directed edits in the receipts and the independent kmutate
samples answer different questions. The former target a particular
decision and run alongside the full replay. The latter edit one
expression in a copy and invoke the group's Wasm replay. Of the 80
implementation files outside the frozen schema, 79 supplied candidate
expressions. The other
file, [sun/templates.lsrk](sun/templates.lsrk), contains only shader
bytes. Its unchanged replay passed and kmutate reported zero candidates.
The independent runs span compiler updates. Unchanged inputs retain
their prior sweep as specified in the compiler notes.

The group mutation-survivors.tsv files and the [values ledger](mutation-survivors.tsv)
together with the [shared ledger](shared/mutation-survivors.tsv)
record 83 explanations for equivalent edits. The shared search still
finds the first qualifying key if its pivot uses a third of the
interval. Every branch strictly shrinks the search space. A different
edit let a saturated scope count advance. An explicit replay now checks
both the refusal and the two unchanged buffers.

Sampling also found missed distinctions. A caller could supply a
complete camera and a short light row, or the converse. A fixture that truncated both did
not distinguish the two guards. The revised atlas replay tests each
truncation separately and checks that the allocation count stays
unchanged. Of 26 positions revisited in atlas, sky and models, that
guard was the last to need a new case. The [run log](REPORT.md)
records the original miss and the failing assertion after the repair.
The samples do not establish exhaustive coverage.

## Value ownership and dependencies

Each operation here is value-oriented. K owns defaults, field selection,
arithmetic, validation, packed layout, UTF-8 refusal, write capacity and
cursor movement. Callers lend bounded buffers and take returned values.
No handles, retained state, callbacks or device effects are needed in this
group. K requires no access to Rust source to build. The immutable finish
rows live in K. Integration materializes K values only for the original
static tables, associated constants, field declarations and constant shader
expansions. It forwards dynamic builders, predicates, packing, apply and
ordinary save operations to the linked native library.

The adapter replaces all 32 explicit impl bodies in lib.rs and supplies
the three derived defaults. It replaces both the components invocation
and the Override Data derive. K supplies ordered names, IDs, field numbers,
widths and values. The adapter projects the returned schema onto the
shared Rust traits. Game data still supplies generic cursor planning for
a save with different fields and step for its skipped values. The wire
comparison tests that dependency explicitly. In the joined run, Rust provides core look registration, typed
carriers, the renderer and the external device callbacks. The other
twelve groups supply their own K exports and adapters. The replay and the integration cover different boundaries.

The manifest in vendor/sources.sha256 pins 501 unchanged copies. Providers
are game asset, clips and its indexed module, core, render-core and GPU
device, with the required files of game math, game data and base snapshot
007. The build selects the original base UTF-8 functions, game data FNV,
reader and writer primitives and the game math dot product. Their bodies
are not reimplemented. No local substitute or platform transcendental
function is used. The origin merge refreshed the available core modules.
The joined library also links the math functions reached by the sun group.

## Values differential

The oracle links the pinned release library and includes its private
shader and encode modules by path. It extracts the Rust inputs from
finishes_tests.rs, text/tests.rs and the builder doctest. Reference rows
also include a deterministic generator and exact endpoints. Stock
registration and the private predicate must agree before saving a row.
The K runner reads the committed answers, with compact batches to keep
the interpreted execution bounded. The fresh stock run must reproduce
each byte before comparing K.

| Vector family | Rows | Comparison |
|---|---:|---|
| Shader text | 128 | Count, prefix and all 96 destination bytes including sentinels |
| Material | 499 | Constructors, all masks, refusals, packed effects and 128 payload bytes |
| Light and sky | 210 | Sun, fill and environment predicates including subnormals and infinities |
| Finish | 11 | Ordered name and complete override |
| Defaults | 1 | All default rows, list and component IDs, base and emission independence |
| Wire | 325 | All 256 masks, 60 truncations, eight malformed flags and one trailing byte |
| Declarations | 15 | List, five looks, eight saved fields and record identity |
| **Total** | **1,189** | |

The writer uses the game's canonical quiet NaN on disk. Decoding retains
input words. A malformed option byte consumes the offending byte while
an incomplete float consumes none of that float. Both return the exact
cursor. The native wire harness also checks decode and skip against 256
reversed save layouts and two incompatible schemas. Its output is compared
byte for byte when linked to the adapter. Cursor evolution remains a
shared-provider test, outside the 1,189 portable vector rows.

The original release baseline passed 232 3D tests, with 31 ignored, and
three mesh-gen tests. The integration uses sky, a real dependent whose
tests construct materials and lights. It passes 232 and five respectively
with the original 31 ignores. A separate runtime shader comparison tests
six capacities per shader across 16 source files. These tests add no
credit for rendering, GPU device code, or the shader programs themselves.
See REPORT.md for the development profile and command failures.

## Values mutations

The differential refuses 21 directed mutants using the three-arm test
command. The independent seed-1 kmutate runs use the Wasm replay of
the same vectors. Run the following command for each file in
values/sources.order, supplying the filename and a scratch output path.

```sh
kmutate "values/$file" --root . --run './check.sh replay' --seed 1 --out "$output"
```

The [five raw sweeps](oracle/mutations/) show 199 refusals in 200 trials
and zero timeouts. The one equivalent edit is documented in
[mutation-survivors.tsv](mutation-survivors.tsv). An earlier sweep exposed
a missing emission-only case. A mutated bit enabled a black base tint
when emission was set alone. Another exposed the final cursor at the u32
limit. Both now have tests. The terminal cursor check runs before the
regular Wasm loops so a non-advancing mutant fails immediately. Mutations
are sampled. No claim of exhaustive fault coverage follows.

## Timing and memory

The [raw measurement](oracle/bench.json) compares 256 calls per sample on
the same 11,750-byte lit.wgsl, with a reusable 11,751-byte destination
and a 7,198-byte result. Each optimized path sees the bytes through a
black box, validates UTF-8 and checks the count. The sample verifies
output bytes outside the timed loop. A separate path accepts typed Rust
text. Two warmups precede 11 pairs in alternating order. A repeated Rust
path estimates machine noise. Fresh processes measure peak resident
bytes with wait4. This is whole-process memory, including startup.

On this shared arm64 machine the update 4 medians were 4.668 ms for
Rust and 29.447 ms for K. The median of paired changes was +616.7%.
The third and ninth sorted changes were +173.8% and +961.2%. The repeat
control changed by −1.36%. Rust peaked at 2,113,536 bytes and K at
2,097,152 bytes. The initial run, before the explicit validation barrier,
also showed a slowdown, with equal 2 MiB peaks. Machine contention is
large. The measurement covers shader preparation alone. It establishes
neither parity nor a whole-frame cost.


### Joined library on compiler 3214567e

Each row uses eleven alternating pairs after two warmups on the shared
arm64 host. Times are sample medians in milliseconds. Change is the
median of the eleven paired percentage changes. Peak RSS is in bytes
for the complete process. The input label links to the original samples.

| Input | Rust ms | K ms | Paired change | Rust RSS | K RSS | Rust repeat change |
|---|---:|---:|---:|---:|---:|---:|
| [256 shader preparations](oracle/bench.json) | 5.251 | 31.487 | +514.9% | 2,113,536 | 2,113,536 | +0.2% |
| [Three high-quality cascades](sun/oracle/bench.json) | 2.643 | 4.661 | +51.3% | 2,097,152 | 2,097,152 | -0.5% |
| [144,384 point and spot samples](clusters/oracle/bench.json) | 1.119 | 4.567 | +171.0% | 2,113,536 | 2,113,536 | −0.04% |
| [96 boulders](geometry/oracle/bench.json) | 6.919 | 2.136 | -44.8% | 2,605,056 | 2,211,840 | -39.3% |

The largest measured slowdown was shader preparation. The K path
took 31.487 ms per 256 preparations. The boulder run showed a lower
K median and 393,216 fewer peak resident bytes, but the Rust repeat
also ran 39.3% faster. That control makes the size of the timing
gain unreliable. The other three workloads had equal process peaks.
Concurrent builds shared this machine. These samples cannot predict
frame time or isolate the cost of a compiler change. Earlier results
below refer to the named compiler revisions.

## Native readers and adapter failures

The generator in oracle/generated.rs pairs one million deterministic
byte streams for the Override wire format with one million shader inputs.
The Rust reference and the K archive live in the same process. Decode and
skip agree on position and error class. Valid records agree on all fields
and on the canonical re-encoding. Of the generated records, 350,174 were
valid. Of the shader inputs, 31,232 were invalid UTF-8. The generator
also exercised 738 missing-anchor assertions. The harness catches the
original Rust panic for comparison. The missing-anchor status never
escapes as a successful edit.

The scratch copy of the generated Rust binding can return a default
before invoking a named K export. For all-zero defaults the injected
result instead has one changed field. A separate process runs each fault
so the unchanged executable, the observed early return and the failing
Rust comparison are independently required. The first inventory read
only explicit export annotations. Inspecting the actual generated ABI
found one additional public helper, g3_values_name. The final sweep
covers all 72 lead bindings.

## Directional shadows

See [the sun study](sun/research.md) for the fit, shader, registration
and renderer experiments. The combined build pulls the unchanged
game-math turn, power, scalar, vector and type definitions it reaches.
The emitter stores its own WGSL constants. The unmodified Rust source
is needed for the differential, never for a production K build.

## Local lights

The grid owner uses a bitmap for the deduplicated dirty cells and
traverses it in numeric order. This avoids a temporary sort. Each
overfull cell retains the best 15 entries by stable insertion. A
separate stable merge sort culls and orders lights before truncation.
The underlying camera transforms, trigonometry and depth powers come
from the same unchanged game-math files as the sun group.

The differential compiles the private Light, Projection, Grid and
nearest bodies from the pin. FrameAt is non-exhaustive, so the harness
lends the two fields those bodies use. A recording FrameData collects
the complete write stream. Every zero is checked, including contiguous
runs emitted when a device is rebuilt. The original grid uses four
u64s per cell. Two u32 lanes per word let K enumerate all 256 indices
in the same order on both targets. Initial ranking samples missed a
wrong replacement in the final slot. A pair of weak late arrivals now
distinguishes it. Isolated changes of the camera origin and exactly
15 candidates exercise separate branches from resizing and overflow.

The overlay replaces clusters.rs, lamps.rs and lamps/illuminance.rs. The test
observer logs frame inputs, completed work counters and writes, plus
the visible permutation for oversized light sets. A separate stock
process replayed 3,524 frames and 403 selections. It agreed on all
75,130 writes and 66,728,720 bytes. Of 41 development tests, 38
actually invoked the grid. One rejection now reaches the K lamp admission
pass. The two independent slack tests exercise their own arithmetic
and have separate differential vectors. Those three cases do not issue
grid writes.

The lamp oracle compiles the original private sync method with typed
change and record collectors, retaining the actual Lamp, Spot, Owner,
Draw and FramePosePair definitions. The 126 validation batches include
signed zero, NaNs, the adjacent floats at a right angle and invalid
values alongside a reversed cone. The ordered owner trace adds 16
batches with shared key prefixes, generation changes, global and scoped
rows, stable replacements and the 64-slot and quarter-live thresholds.
The Rust overlay keeps opaque pose loans and the callback signatures.
K stores the key bytes, manages the sorted row permutation and chooses
which cache survives each publication.

## Lamp callbacks

The callbacks expose a second ownership boundary inside the 3D producer.
A count and one ID per live view suffice to let K select, reuse and
release grids. The adapter binds the opaque render-core cache loans by
index. The admission owner publishes a relocation for each retained row
before any key can move. Both lookup tables preserve insertion order.

The harness compiles the original registration, placement, view lookup,
forget, text and counter bodies against small collectors. It records
the registered looks and fragment buffers, 64 perspective and orthographic
placements, 11 view edits, eight counter deltas and eight text edits.
The K report uses the published render-core projection. Shader edits
use the game-data replace implementation. The adapter still dispatches
typed registration requests, links borrowed pose pairs and binds the
K-owned view slots to their grid storage.

The two independent cluster slack tests do not enter the production
renderer. The oracle observes the exact inputs to the tolerance and
window expressions in addition to running all three tests unchanged.
The positive corpus has 138 boundary and 45 envelope rows, with 21
samples per row. The millimetre case stops before sampling. The short
window fails at the first sample. Replay checks the 3,844 f32 results
bit for bit and uses the original f64 bound rounded to f32 for the
negative control. The gap to that control is larger than one ulp.

The first independent frame sweep missed five mutations of the tile
loan checks. The new tests isolate the live slot, physical row capacity,
zero token, light capacity, pool end and valid empty key boundaries.

## Browser frame transport

The page example originally returns a pointer truncated to u32. The
native oracle captures its Vec just before Box::leak. That preserves
the exact two nested lengths without exposing a truncated native
address. The first native probe compared all 116,055 bytes of two
frames from the real room and five CPU loop totals. The recorded suite
contributed another 147 encoded frames across nine sequences. The
processor's original encoder and decoder remain available in the
temporary device crate. Its Flat implementations only marshal typed
data into device provider loans.

Both game-data and GPU device use the prefix gd_. Five identifiers
overlap. The join qualifies put, word, utf8, read and error in the
generated device unit. The provider files remain byte-identical.
The portable state machine publishes the size only on successful
encoding. An undersized destination can be grown and retried with
the same index. This tests byte order and caller-owned storage. Browser rendering
and GPU performance are outside the measurement.

## Point and spot timing

The 141 independent inputs are prepacked once for both sides. The
benchmark repeats that stream 1,024 times. Each pass checks all three
output words after timing. A separate typed Rust path returns f32s.
On compiler 9d7587d8, median Rust and K times were 1.300 and 2.525 ms.
The paired median change was +68.6%. Repeating the Rust word output
alone showed a +86.1% paired change. This is a noisy shared-machine
baseline. Peak process RSS was 2,113,536 bytes on all three paths.

The three-cascade benchmark on the same pin measured 1.234 ms for Rust
and 2.014 ms for K. The paired change was +62.0% with +34.8% for the
repeat Rust comparison. All three peak RSS readings were 2,097,152
bytes. Neither workload isolates memory owned by the K implementation.
The sun and cluster oracle directories contain all 11 timing pairs.

## Glow tracks

The core motion provider supplies the unsigned conversions, track
fraction and interpolation. The join lifts the reachable functions
from vendor/game/core/motion/sampling.lsrk without changing the source.
Packing preserves the phase as a whole word and the high tick half.
Samples include the first failure of each seeded test and interpolation
between opposite maximum finite endpoints. The first slice leaves
producer sync, registration and shader insertion in the Rust overlay.

The next glow slice moves the owner bank and shader splice into K.
One early Wasm join gave `[LSR0102] unknown K function base_find`.
The provider list now includes base/007/text.lsrk, which also supplies
ordered byte comparison. Core's gc_looks_deadline distinguishes an
exact maximum tick from overflow. A separate Rust observer uses the
pinned private methods, replacing the change iterator with one supplied
owner and optional value. The 200 edits include colliding prefixes,
reused entity indexes and final releases. K matched the checked hash of
each entire 128-byte payload and the original 4,429 shader bytes.

## Surface effects

World atmosphere changes are coalesced at seal. A dropped non-owner
cannot clear the current value. A per-view table combines finite growth
deadlines and unbounded animated surfaces. An explicit presence bit
preserves a finite zero. In the private-method observer a model supplies
only its grow endpoint and animated flag. Actual ModelLook computation
remains with the models group. The source methods supply selection,
forgetting and maximum semantics. For splices, the stock text function
receives a supplied payload index and small kept snippets containing
each replacement anchor. End-to-end renderer checks use the real shaders.
The K port uses gd_decimal with the unchanged base 007 number provider.

The Rust FFI can present GrowTrack::new and end_tick at runtime. Neither
is const-evaluable through an external function. The K interface is
usable at runtime. Do not infer that the adapter accepts dependent
code that builds these tracks in a Rust const context.

## Pin and gate consistency

A full run crossed a compiler switch. Comparing the receipts exposed two
different compiler IDs in one otherwise successful run. Each owned
child now has to name the root compiler and Exact3 revision. The parent
hashes the raw child file and publishes the new receipts after the
integration and binding checks succeed. On 9d7587d8 the joined run
reached all nine glow cases in the applied renderer overlay and all 147
directed edits across the four ledgers failed their comparisons.

## Particle observer

The Rust observer takes unchanged private source for validation, end
ticks, sync, view removal, projection and payload production. It supplies
single-owner change batches and substitutes numbered payload tokens.
A separate real renderer run exercises multi-owner batches. For each
update the observer keeps the token, key, pose ordering, particle count,
both blend counts and the deadlines of five views. Invalid inputs use
the category from the actual panic. Checks include rejected loop
durations and rates before the loop fast path, very large finite spans,
overflowing products, high tick halves, unknown owners and blend changes.
The 40-word payload is compared byte for byte even when a field would
cause validation to reject an upload. Placement uses two camera families.
Only the original projection code chooses the visible corners in the
reference. In K the unchanged render core projection handles each point.

## Vertex and primitive geometry

The observer reads the five constructors from the original primitive
test and adds the cone, ring and torus inputs from the effects suite.
The rest of the 56 meshes exercise small, odd and even counts. The
oracle compares each ordered stream using a 64-bit rolling digest of
all seven words of each vertex followed by every index. Counts, all
six extrema and a separate 28-byte coloured vertex are compared directly.
The digest is weaker than a byte comparison. The renderer overlay also
runs the original seam and winding checks. Exact quarter turns retain
the axis-aligned zeros. The general path uses the unchanged game-math
sin_cos implementation. The original negative cap normals distinguish
a negated axis with negative zero components from a literal down vector.

### Architectural geometry

The K builders use the unchanged math provider for normalization,
cross products, square roots and sine and cosine. Architectural rings
run through the raw turn routine even at quadrant boundaries. The
ordinary sphere and cylinder deliberately snap to axis values there.
These two paths gave matching ordered words for the 18 architectural
and 56 primitive meshes. Polygon scratch holds indices in the effective
winding order, so reversing a polygon never changes the caller's input.
The triangulator keeps the reference scan position and squared iteration
budget. A stalled scan returns the faces built so far and the side walls.
The adapter unpacks the published prefix and formats the selected
failure. It never triangulates a polygon or samples a profile.

### Organic meshes and ribbons

The initial icosahedron has twelve directions and twenty faces.
For each subdivision the K builder saves the current index list and
maps undirected edges to midpoint indices in first-encounter order.
A 1,024-slot table holds at most 480 distinct edges in the last pass.
After each pass the welded count must equal half the new face count
plus two. Signed lattice cells use wrapping u32 hash arithmetic.
Canopy shading uses the unchanged game math colour interpolation
function. The ribbon owner carries the transported frames and rings
in the scratch loan. At sharp lateral joins the reference can actually
emit two triangles and three quads. The plan allows 18 vertices and
24 indices per such bevel, including the two interior walls.

For 96 boulders, eleven alternating samples gave medians of 2.562 ms
for Rust packing words, 1.896 ms for K, 2.640 ms for typed Rust and
2.667 ms for the repeated Rust word path. The paired repeat noise
was 1.8%. Separate processes peaked at 2,621,440 bytes for Rust,
2,211,840 for K and 2,555,904 for typed Rust. This shared-machine
measurement includes allocation and destruction on each path. Its
scope is CPU mesh creation. No renderer timing is inferred from it.

## Spatial order and blended passes

The observation harness compiles the pinned shape_order, culling,
panes and text modules unchanged. Bound and pipeline handles name
ordered callbacks. The harness supplies an observable spatial key
and captures the selected bound, sort key and write order. The real
integration calls the renderer for spatial keys with real poses and
bounds. The K owner controls when a key is requested and whether
records and bound associations change. Opaque payloads are interned
only for one comparison, preserving all private generation and owner
fields without assuming their layout. The host binds the entry names
returned by K to the renderer's static string lifetime.

## Joining geometry and visibility

The six-group build runs the same record and registration callbacks as
the focused checks. K owns the bound selection and compares payload
identity as well as both words and the sort key. The renderer supplies
opaque handles and the spatial key. In the joined run each of 40 named
visibility cases reached at least one of those paths or pane declaration.
The three shape modules and architectural facade together reached 21
geometry cases. See the per-case function lists in evidence.json and
the group's mutation tables for equivalent changes.

## Rigid scene ownership

See [the model evidence](models/research.md). The live host transports
opaque payloads, geometry, bounds and renderer references. K selects
the asset indices, transfers, layer addresses, publication boundary,
stand-in changes and winding counts. The browser path uses the
unchanged GPU wire provider and the pinned base checksum. The device
and data providers both use private gd_ names. The joined build qualifies
only the colliding device names in the generated output. No vendor
source is edited. Motion and drawing have independent owners under
the frozen plan.

The indexed clip provider imports its own five K files under
`game/clips/indexed/vendor/clips`. Its search cursor uses u32. Joining
it to the current top-level clips cursor gave LSR0105 on the first and
next operations, which take u64 there. The 3D snapshot includes the
indexed provider's exact dependency graph unchanged. Clip search,
interpolation and blend therefore use the same definitions as that
provider. There is no local conversion or replacement cursor.

A native witness records only entries that cross the adapter boundary.
After evaluation moved inside K the original phase-key witness went
missing, even though frame selection still called the key function.
The adapter now checks the returned phase key against the standalone
clock operation. This preserves the original ABI assertion and checks
both paths on the same live playback input. All 40 cases passed again.

The first pose mutation sweep rejected 33 of 40 edits. Replaying the
no-motion bake, testing provisional storage for writes and passing
damaged section and header rows raised this to 39. The remaining
disjunction is an early limit check on a table that the asset owner
already validated. Replacing it still leaves exact row and directory
length checks. The separate rig sweep started on a copy made before
the pairing and cache tests were added. It rejected 17 of 40. A repeat
must use the expanded replay, including the exact 80-byte material
and 64-byte weight destinations.

## Named attachments and pose admission

A host change from the world must pass through root admission. A drawn
pair already contains those endpoints. Admitting it again changes a
near-unit quaternion in the turning-parent test. The replay records
both inputs, both retained endpoints, the revision, the pending and
moving bits and the composed matrix. It compares the words of all
128 rows, including signed zeros, same-tick changes, backwards ticks
and wraparound. The provider functions for pose admission, pose lerp,
matrix formation and multiplication are copied unchanged.

A node with a zero-byte name is still a match. In the arm record that
node is index 2. The search retains the first exact byte match and
distinguishes a pending model, a rigid arrival and an absent name.
Reversing every winding class preserves the comparison of two classes.
A direct parity test was needed to detect that change independently.

## Pipeline and placement agreement

A model registers opaque and cutout variants before the blended range.
Changing the order preserves the pipeline count while assigning a wrong
slot to subsequent draws. The differential records the pipeline entry,
class, flags, geometry role and the six lookup offsets separately.
The socket stand adds six depth slots per sunlight mode. The last two
use the fourth depth kind even though the colour slots are blended.

A draw carries a 32-bit upper sort word. Its interval has zero low bits
at the start and spans exactly 2^32 keys. The model index in stand
keys occupies bits 40 through 55. In resident keys the 24 bits above
the low word identify a global part. The same class bit can have a
different meaning on a solid stand and on a resident model. The draw
observer therefore records the two original loops independently,
including the local atlas rule in the moving path.

Bounding boxes require the depth of the projected centre. The socket
geometry fallback instead averages projected vertex depths. Keeping
these two reductions separate lets both paths use the same render-core
view projection and the provider's matrix multiplication. The pose
case preserves the math provider's quaternion order. The 48 box
comparisons cover reflected scale, shear, orthographic projection,
perspective, placeholder extent and geometry behind the camera.

## Lighting state and publication

A cloud or bounce change can replace a global owner. Removal only
clears a matching owner. A view with no global change leaves the
previous payload intact. A cloud axis at the normalisation threshold
takes the fallback direction, so the threshold test needs a vector
orthogonal to that fallback. Cloud shader text and the slot insertion
are checked separately from the 48-byte payload.

The EIBL reader checks its 128-byte header before reading the image.
A width divisible by 32 gives an exact three-quarter height. The
largest legal image fits in a 32-bit byte count. K retains a borrowed
image span and writes the 27 irradiance coefficients into caller
storage only after validation. The slot request pairs binding 13 for
the lighting payload with binding 15 for the texture. The preset row
keeps exposure separate from the sun, fill, environment and optional
atmosphere submissions. All five rows compare the raw words with Rust.

## Local atlas ordering and cache lifetime

The local shadow opt-in is keyed by scope and owner, separately from
the existing lamp and spot components. A sorted bank puts part zero
before the two reserved light parts. A linear pass can then mark both
lights while still admitting an unmarked lamp with a short range.
The token in each row selects a retained core owner. K orders instance
keys by their bytes, including the shorter prefix case. On retirement
the caller releases the handles no longer selected by K.

The shadow camera uses the interpolated pose or a resolved socket.
An unresolved binding withholds the light. A socket's forward and up
axes come from transformed points with the translation removed. Taking
two cross products re-orthogonalises the frame before fitting a spot.

There are two different orders in the output. Depth allocation visits
quantised squared distances and breaks equal distances by complete key.
A six-face request which cannot fit consumes no slots, so a later spot
can still use the space. The cluster lookup then needs assignments in
key order. Each tile combines 16 reverse-Z matrix words, four UV words
and four parameters. Freshness is per view. In the 24-scene observer
the second identical frame writes nothing and a fresh frame republishes
the same bytes. The observed Rust functions are the original fit,
projection, tile writer and frame hook with recording destinations.

## Producer decisions and witness coverage

The producer splits registration, update and submission into explicit
commands. The typed renderer owns each returned handle, including its
generation. K orders hook calls and chooses whether to allocate, update,
reuse or retire a handle. Comparing only a payload index would lose the
generation when a renderer reuses a slot. The diagnostic ownership scan
therefore borrows identity comparisons from the handle owner. Its
reported work stops at the first match. The normal path reads the
ownership bit in the existing record.

There are two geometry orders. Solid placement follows the interpolated
pose. The sign of the current scale chooses winding when the two ticks
differ in handedness. Reversing the second index run once at registration
lets each batch select the winding with an offset. The replay checks a
crossing, two negative axes, both sides of the depth cutout threshold
and the fault that switches the complete pose.

The public light classes do not expose the producer's private slot layout.
The harvest executable compiles the original packing and classification
bodies against the pinned public types. For each light mask it compares
all 128 bytes, including unused slots. The separate numerical checks
compare both direct terms and both fitted coefficients using binary64.
The Rust integrator supplies the quadrature and the shader remains WGSL.
The K arithmetic can therefore be checked independently of rasterization
and of the test runner's ability to create a device.

### Retained producer storage

The first adapter kept the Rust shape and material objects alongside
K's allocation decisions. That retained a second representation until
registration. The current version asks K for three lengths, lends those
buffers back, and drops the incoming values after K stores them. Only
the renderer handles, typed callbacks and shape descriptors need host
objects. K encodes the exact vertex stride, offsets each admitted index
run, and writes and reads all 26 material fields. A second-mesh test
checks untouched earlier bytes. Overflow tests distinguish checked
diagnostic counters from release wrapping. A build helper materializes
only the public part constants for Rust's constant expressions.

### Measuring the numerical tests

Seven of the cases selected by the producer runner implement private
numerical checks without calling any production function. A native
trace alone would say nothing about those inputs. The additional
client reuses both grids from the original glossy tests, compares the
pair of binary64 values at each point and substitutes K's direct terms
inside the same quadrature callback for the energy tests. The numerical
client exercises 6,520 pairs and 288 energy totals. It checks equality
before any visual tolerance is applied. Shader execution and camera
sampling remain separate tests.

A second distinction matters for frame transport. The mixed renderer
produces the scene and the external device codec serializes a frame.
The K device path checks that encoding and the producer writes the
header, lengths and payloads. The comparison uses the original Rust
framing loop over freshly built scenes. The three modes exercise 14
frames and 789,092 bytes in total. The same client executable runs
the setup example and the cluster loss inputs through native K.
