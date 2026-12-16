# Metal port research

The first slice is the private tick conversion in timestamps.rs. The six
original calls, eleven boundaries and 256 seeded cases agreed in optimized
native, forced sanitizer and Pilot runs. The reference calls the original
function and compares its platform round with libm 0.2.16. No differences
occurred. Importing GmCalibration and base_round directly avoided a join.
There is no borrowed pointer in this calculation and no heap allocation.
The first overflow mutation changed >= to >. It survived because at exactly
2^64 the high-half saturating conversion also yields the absence sentinel.
Moving the cutoff to 2^63 failed 15 replay tests. No speed claim follows.

The first workload is repeated conversion of the committed tick corpus,
same order, same output fold and refusal handling, optimized on both sides.
Measure alternating paired elapsed nanoseconds and per-process peak RSS
after one warmup pair. Timing includes the generated ABI on the K path.
The device and manifest snapshots in vendor are unmodified. Neither is
needed for the arithmetic. No stand-in for an Exact3 dependency is used.

On arm64 the 273-case corpus took a median 8.84 ms in K and 4.74 ms
in Rust for 2,730,000 calls per sample. Median peak process RSS was
6,946,816 and 6,963,200 bytes respectively. The [raw samples](oracle/initial-baseline.csv)
include the Cargo test harness and code for both paths in each process.
This measures a small scalar ABI path, with no isolation of boundary cost.
K was slower. Keep shipping Rust. The subsequent mutation audit added
three more input tuples for zero GPU delta, end-sentinel and near-MAX.

## Presentation receipts

A zero-initialized 38-word loan is sufficient for the device's four
committed receipts and one encoding. Only K assigns keys, reserves, moves
or removes slots, attaches IDs, tests pending status and publishes replies.
A callback before commitment retains its place among answers. A stale key
cannot satisfy a later submission, including ID reuse across generations.
The host uses a weak callback, a mutex, a monotonic time reading and an Arc
to protect the loan. A forgotten callback does not retain the session.

The private Rust harness drove all six presentation sequences, two boundary
traces and eight seeded traces. It recorded replies, pending queries,
capacity and evictions after each of 3,129 events. It also observed 296
binary64 input payloads through the callback. K multiplies the significand
by a billion using two limbs and rounds ties to even, matching Rust Duration.
A floating multiply could lose the side of the tie. The differential cannot
establish the behavior of racing native callbacks. Test the lock and weak
reference bridge through the unchanged suite as well.

## Memory accounting

The same memory.rs is compiled against deterministic allocatedSize
completions in the oracle. Forty device snapshots cover empty and populated
tables, retired resources, ignored views, absent snapshots, wide byte
counts and independent device totals. K folds raw observations into a
borrowed eight-word result, without retaining a device or allocating a map.
Only the integrated test can exercise the real native object union.
The first adapter enumerated tables in Rust. The traversal update below moves the request order to K.
The feedback adapter also passed all six unmodified presentation tests.

## Sampling and integration

K chooses cap, power-of-two request, first-fit swap removal, release on
overflow, pass indices, growth, reply order, calibration and cleanup. The
driver lends zeroed words and retains native handles in K-selected slots.
Only the slot number crosses the SDK boundary. The original private owner
was also built against a scripted counter set. Deterministic completions
exercise failed allocation and retry, no samples, short buffers and 2,050
passes in a submission. The additional projections expose the reference
vector capacity, sample count and token without changing the owner.

Unmodified Metal and painter test targets passed with the three K
libraries linked in a disposable GPU workspace. Early returns in the
adapter broke four named Rust cases, including the indirect scratch
accounting test. Five Metal tests and seven painter tests are ignored
in this profile. The custom window pacing binary does no work by
default. No claim covers that opt-in display session or other Apple OSes.
The adapter uses a u32-indexed loan for one frame, including its header.
The device and upstream resource collections remain in Rust.

## Native counter payloads

The fourth library decides whether to ask the SDK for the count and
range, validates the byte count before allocation and decodes native
little-endian u64 samples. Its adapter replaces only resolve_timestamps.
The other operations on descriptors, device clock, sets and render
attachments are platform bindings. The differential builds the original
function with a request recorder in place of the Metal protocol object.
One million generated inputs matched in the native comparison, including
366,586 successful results. The first 96 also run on all three K builds.
With this library linked, 247 Metal and 60 painter tests passed. Skipping
range resolution caused the original indexed indirect test to fail with
"render pass must report real GPU timestamp nanos". The earlier overlay
reuse produced an undefined _laser_gm_counter_decode symbol. Keeping a
separate Cargo target for each build script fixed stale native link flags.

## Memory traversal

The report now starts in K. Each completion returns the next request.
K visits live objects first, reads the device and both idle pools,
consumes in-flight, retired and layer entries, then reads the zero buffer.
The replay checks every request, including iterator exhaustion, and all
eight totals. Layer absence is distinct from reaching the end. Views and
absent snapshots carry nonzero synthetic byte counts to expose accidental
charges. K allocates no intermediate collections. The adapter borrows the
existing resource and queue iterators. Their ownership and the transfer
and indirect pools' internal byte subtotals remain with their groups.

## Bounded timestamp pages

A fault that replaced doubling with multiplication by one timed out in
the initial allocation loop. The 64 to 4,096 growth now takes at most
six doublings. A second issue surfaced when inspecting surviving faults
in the large-loan guard. At the u32 limit a full loan would have asked
for the same length again. K now requests another page once the first
holds at least 2,048 passes. Only that first page can sample. The driver
grows a requested page or lends a new zeroed one and returns all pages
on publication. This adds an outer vector relative to the single-loan
experiment. The private boundary test checks the exact growth words and
unchanged header on retry. The native test compares the real adapter with
the original owner over 30,738 passes including 8,201 in one submission.
The smaller corpus also passed all three builds.

## Timing after adding boundary inputs

[Seven fresh pairs](oracle/baseline.csv) each ran 2,760,000 conversions
after warmup. Median elapsed times were 12.37 ms in K and 8.62 ms in
Rust. The median within-pair difference was +1.61 ms for K. Median peak
RSS was 6,963,200 bytes in K and 6,946,816 bytes in Rust. All checksums
agreed. Timing noise on the shared host was substantial. Rust ranged
from 4.93 to 74.62 ms and K from 9.20 to 26.97 ms. Comparing consecutive
same-language runs in adjacent pairs gives absolute differences of 5.30
to 69.68 ms in Rust and 1.61 to 9.36 ms in K. Neither speed parity nor
an allocation advantage is established. The baseline covers tick
conversion only. It says nothing about end-to-end frame latency.

## Counter discovery

The SDK reports support, an optional set list, each successive handle
and native name equality. K chooses which operation comes next and when
to stop. The original Rust lookup logged the request order for absent
support, no list and every bit pattern of matches in lists of zero to
five entries. The 65 traces check early exit as well as the selected
result. The descriptor failure path yielded five exact error strings,
including Unicode and an embedded NUL. K calculates the output length
and writes the message only when the loan is large enough. SDK descriptor
writes, NSError localization and encoder attachment remain native.
No shipping error is synthesized by the fixtures.

## Check history

After the change to paged storage, one unmodified timing test failed in
the four-library run. The seeded driver asks for 4 ms waits during a
200 ms interval and expects at least 20 iterations. The same test binary
passed on an immediate isolated rerun. This is consistent with scheduling
noise on the shared host. The cause was not established. No budget, test
filter or threshold changed in the full run.

```text
thread 'm3_seeded_poll_deadline_that_moves_with_the_clock_never_polls' (16470099) panicked at metal/tests/m3_m4.rs:491:5:
18 waits
test result: FAILED. 12 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.89s
error: test failed, to rerun pass `-p exact-gpu-metal --test m3_m4`
```

A later full run passed the wait assertion. In boundaries.rs the immediate
poll returned a skipped presentation alongside the commit. The test expects
the presentation later on a device. Ten alternating pairs of isolated
runs of the same test against stock Rust and the adapter all passed. The
exact timing of the SDK handler is outside the deterministic traces.
This observed failure remains unexplained.

```text
thread 'nil_required_drawable_objects_refuse_then_real_drawable_commits_on_same_handles' (16643055) panicked at metal/tests/boundaries.rs:380:9:
[Reply { submission: SubmissionId(2), generation: 1, body: Committed }, Reply { submission: SubmissionId(2), generation: 1, body: Presentation(PresentSkipped) }]
test result: FAILED. 6 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.41s
error: test failed, to rerun pass `-p exact-gpu-metal --test boundaries`
```

The five release libraries also built from a Git archive of just this
directory with RUST_TREE pointing at a nonexistent directory. The same
archive passed all 126 K tests on all three builds using saved vectors.

## Reproducing the fault sweeps

The default check verifies the per-file records and runs live adapter
controls. A broad audit after a K or vector change starts with the
affected fixed replay. On the Apple host the fallback repeats that
stage and runs the integrated Metal and painter tests. This avoids
mistaking a deliberately stale source hash for a behavioral refusal.
Use a scratch TMPDIR. Each mutation gets its own output directory.
The example assumes the lane environment and Rust tree are available.

```sh
export GM_FOCUS=memory
export TMPDIR="$LANE_ROOT/scratch"
export GM_STAGE='. "$LANE_ROOT/lane-env.sh" && export CARGO_TARGET_DIR="$KMUTATE_ROOT/.build"'
kmutate "reports/$GM_FOCUS.lsrk" --root . --max 40 --jobs 2 \
  --fast "$GM_STAGE && ./check.sh replay" \
  --run "$GM_STAGE && ./check.sh replay && ./check.sh integrate" \
  --out "$CARGO_TARGET_DIR/km-$GM_FOCUS.tsv"
```

The original sampling audit timed out after 25 seconds when the fault
changed `needed=needed*2` to `needed=needed*1`. The bounded page update
above replaces that loop. The first feedback audit missed six changes
to provisional slot defaults, repeated callbacks and reservation limits.
Private tests now check those fields and failed operations directly.
See [mutation-survivors.tsv](mutation-survivors.tsv) for equivalent
programs that still pass.

## Result of the combined run

The [checked evidence](evidence.json) covers the five entry libraries in
the reports group on macOS arm64. Each library passed its release Lean
build. Counts refer to CheckIr sites in that build, including dependencies.
A residual site still has a run-time check.

| Entry | Approved | Residual |
|---|---:|---:|
| sampling | 34 | 39 |
| feedback | 34 | 47 |
| memory | 6 | 15 |
| counter | 2 | 3 |
| probe | 3 | 4 |

All nine harvesting tests and 126 K tests passed. Optimized native,
native with ASan and UBSan, and Pilot agreed. All 25 targeted changes
failed their corresponding replay. The five-library overlay then passed
247 Metal and 60 painter tests, including both tests that had failed
on earlier runs. The harness reported five ignored Metal and seven
ignored painter tests. The custom pacing binary additionally reported
one skipped window check. Six bypasses reached expected failures in five
distinct original tests. The lookup and range controls use separate runs
of the same indexed indirect case. Skipping lookup during opening returned
"Metal timestamp counter set unavailable". Replacing capability detection
would instead have made that test skip the device path.

These checks establish runtime use of the report implementations.
The mixed device still runs Rust queue, resource and transfer logic.
The remaining ten groups have separate owners in [GROUPS.tsv](GROUPS.tsv).
Of the six lead rows, two are complete, two partial and one test file
fully replayed. These five rows represent 600 Rust lines at rung 3.
The 751-line device test file stays at rung 0 pending its other subjects.
The shipping implementation is unchanged.

## Completed mutation audit

[Raw outcomes](oracle/mutations.tsv) cover all seven implementation
files. Every baseline copy passed. The [survivor table](mutation-survivors.tsv)
accounts for all 20 accepted changes. No final trial timed out. The
shared schema contains declarations only. Vendored code is checked
against its providers' blob IDs.

| File | Seeded | Refused | Equivalent |
|---|---:|---:|---:|
| ticks | 41 | 38 | 3 |
| duration | 126 | 115 | 11 |
| feedback | 210 | 209 | 1 |
| memory | 162 | 162 | 0 |
| counter | 18 | 18 | 0 |
| probe | 29 | 27 | 2 |
| sampling | 179 | 176 | 3 |
| Total | 765 | 745 | 20 |

## Shared declarations on compiler update 3

[The schema probe](oracle/schema.py) generated a provider and an independent
consumer from the frozen source. Each value crossed a sibling function as
both parameter and return value. All 50 tests passed, including all 261
fields, on optimized native, ASan plus UBSan and Pilot. The provider and
consumer built with Lean. The values distinguish fields within each record
and exercise the high bit. The shared file itself also checked alone.

A directory build reported `no readable .lsr modules in .. For Laser K,
pass a .lsrk entry file`. An import-only root that named unused methods
reported LSR0202. A real root calling into the entry modules produced one
archive with all 27 original report exports. nm confirmed this even for
public methods the root did not itself call. There is no need to concatenate
the 50 declarations for ordinary consumers. A standalone owner using an
import was refused. The same owner built after staging its declaration
and implementation in one source. The lane's BLOCKERS.md records this
and the refused private, floating, arena, edit and contract cases.

## Retired resource observations

The first memory driver observed one stable size per retired object.
Reading the source again exposed a difference that the old vectors could
not show. The two tuple projections in the sum evaluate the object twice.
A recording resource now reports a different value at each call. On live
objects the reference reads once. On a retired texture it sums the first
size, and on a retired buffer it sums the second. The K owner issues the
extra request before advancing to the next object. A view has no native
size reads. The 40 snapshots and the private misuse test passed all
three builds with these changing observations.

## Rehearsing a new group

In an isolated Git archive a temporary provider returned GmSpan to a
link module between reports and native. An inferred local still needed
an explicit type import. The first build reported LSR0203 for missing
GmSpan. Adding the sibling import to the caller joined the temporary
provider. Listing another module without reaching it from the entry
then failed with `Unreachable production modules: ignored_landing`.
These synthetic files are excluded from coverage and evidence.

## Aggregate evidence after native integration

The default driver builds the reports providers first, then checks the
other landed groups in order and links the reachable graph. Before the
Rust overlay it checks every Rust ABI declaration against the definitions
in the archive. The first two groups yielded 74 such entries, including
the two group checks and library dependencies. In a separate local test
each omission and each repeated definition in the nm output was rejected,
148 trials total. The unmodified upstream suites are the runtime gate.
Their 15 negative controls include the nine detailed in
[native research](native/research.md). The additional native results are
in the [group evidence](native/evidence.json). Reports and native each
have a separate coverage table.

[The latest tick benchmark](oracle/merged-baseline.csv) used the same
optimized conversion workload and 2,760,000 calls per sample. All 14
checksums agreed. Median elapsed time was 25.82 ms for K and 6.83 ms
for Rust. Median peak RSS was 6,946,816 and 6,963,200 bytes respectively.
The time range was wide on the shared host. These are conversion times
only. The run provides no frame-rate comparison. Keep shipping Rust.

## Eleven-group integration on compiler update 4

The lead took all nine remaining groups in dependency order. The public
interface table in the [README](README.md) is a design map. The coverage
files record implemented work. Two source files have complete owners,
twenty have partial owners and two test files have full replay. The
remaining 34 test or support files, three examples and build script are
unclaimed. Physical lines in a partial file include its Rust remainder.
No example or SDK operation is counted as a K implementation.

The [combined evidence](evidence.json) comes from the root command.
The archive contains 22 production modules plus dependencies and test
links. Both native and wasm32 reported 335 of 704 sites approved by
Lean. The other 369 retain checks, including loan indexing and checked
integer arithmetic. The split product in gm_passes_threads added one
residual site. The unchanged shared file has 50 cross-module round trips.
A Git archive of this directory built the joined libraries with the
Rust tree variables unset. The 45 pinned vendor files passed blob checks.
The nested vendor copies also matched base snapshot 006.

A group check uses the pinned Rust bodies with scripted effects or
projected fields to produce observations. Its oracle names the extracted
regions and any fixture types. It compares the saved observations with a
fresh run before replay. For example the resource oracle supplies a fake
pipeline descriptor and completion channel, while the reference executes
the original finish_pipelines. The integration separately exercises real
objects in a disposable Metal workspace. No production replacement calls
the scripted device. The device and manifest snapshots do not yet replace
the typed Rust command, shader and validation graphs in that workspace.

| Group | Observation units | Three-build tests | Targeted faults |
|---|---:|---:|---:|
| reports | 6,181 | 126 | 25 |
| archive | 165 | 83 | 7 |
| validation | 238 | 24 | 9 |
| native | 1,120 | 99 | 24 |
| pacing | 186 | 19 | 7 |
| surfaces | 268 | 27 | 7 |
| resources | 391 | 40 | 11 |
| passes | 209 | 7 | 9 |
| transfers | 250 | 25 | 7 |
| queue | 450 | 45 | 8 |
| executor | 450 | 45 | 9 |

The units include traces, events inside traces and individual input
tuples, so their sum is not a count of independent cases. K replay checks
540 tests across the groups. Shared records and the joined call add 51.
The default driver separately compares one million examples apiece for
counter resolution, archive keys, sealing, opening, OS build buffers,
byte hashes, word hashes and executor seconds. Those eight million are
native Rust versus K comparisons. They are separate from the three-build
fixtures. Of the archive reads 874,500 missed. OS build probes produced
275,675 valid, 599,449 invalid and 124,876 failed observations. The Rust
probe saw no platform rounding differences in the 276 tick cases.

### State and failure

Archive admission checks magic independently of the digest. Resealing
a malformed header caught a gap invisible to arbitrary corruption. The
continuation tracks lock, metadata, identity, rename and unlink outcomes.
The descriptor collection and native staging are still in Rust. A
contiguous K loan tops out at u32 bytes with another 72 bytes needed for
the envelope. Larger Rust payloads need segmented hashing and output.

Validation uses a cursor through borrowed numeric vertex layouts. A
mutation that subtracted from the cursor ran past the 60 second timeout.
A four-word minimum header now bounds the visit count. Empty layouts and
exact capacity distinguish the bound from one based on five words.
Reflection and invalidation still need the staged resource view.
Pacing retains the previous update when a callback loses its generation.
The slot requests notification and release while the host holds the lock.
Surface acquisition separates stale layer identity from an extent miss.
The host keeps the window and drawable alive throughout the sequence.

The pipeline scheduler consumes one preparation or completion at a time.
Across 170 batch traces it matched serial and parallel issuance, publication
into staging, channel abandonment and the first failing command. A failed
preparation stops further issue. Every issued request is still drained.
The host retains each prepared descriptor until the corresponding reply.
Indirect scratch selection and transfer quotas operate on loans from
Rust-owned pools. K computes padded partial texture runs. Render and
compute caches compare repeated binds and distinguish vertex size from
offset. Rust still interprets the typed resource and encoder commands.

Queue preflight and serial admission operate before publication. The
poll deadline survives repeated queries. The executor keeps the forecast
stable across early wakes and asks the host to park, resume, rest or
deliver. The mutex, notification, thread, link and recovery boundary
remains in Rust. The integration includes supplemental observations for
values that an ordinary pixel comparison cannot distinguish, including
the hash word, frame rate and expiry. They run separately from upstream
test counts. The skip controls include repeated tests with different
adapter branches bypassed. Passing the suites does not establish full
K ownership of their fixtures.

### Fault sweeps and build failures

For a changed single-module group use its replay with GM_STAGE and
TMPDIR set as in the reports example above. Record the result and the
input hashes together. The older counts below predate the 40-fault cap.

```sh
export GROUP=passes
kmutate "$GROUP/gm_$GROUP.lsrk" --root . --max 40 --jobs 2 \
  --fast "$GM_STAGE && ./$GROUP/check.sh replay" \
  --run "$GM_STAGE && ./$GROUP/check.sh replay && ./check.sh integrate" \
  --out "$CARGO_TARGET_DIR/$GROUP-sweep.tsv"
```

Earlier sweeps exposed missing distinctions in the layout bound, a host
claim marker and the zero staging offset. The replay now seeds the old
offset with a nonzero value. The targeted checks require all three
changes to fail. An initial sweep of the split product accepted a change
from 0xffffffff to 0x100000000 in the high-word limit. The input
(2147483648, 2147483648, 4) produces exactly 2^64. Saturation must return
u64 MAX. The altered branch returned zero. The added Rust observation
fails test_gm_passes_192 on all three builds when that fault is seeded.

A queued integration inherited the newer Xcode SDK. Its first archive
replay failed before executing any test. The linker printed

```text
ld64.lld: error: could not load TAPI file at /Applications/Xcode.app/Contents/Developer/Platforms/MacOSX.platform/Developer/SDKs/MacOSX.sdk/usr/lib/libm.tbd: malformed file
/Applications/Xcode.app/Contents/Developer/Platforms/MacOSX.platform/Developer/SDKs/MacOSX.sdk/usr/lib/libm.tbd:4:20: error: unknown architecture
$LASER test $TMPDIR/cases.lsrk --json exited 1
cd $GM_WORK/groups/archive && bash ./check.sh returned 1
```

Unsetting SDKROOT in the scratch launcher restored the check script's
installed Command Line Tools SDK selection. The earlier two timing
failures remain unexplained. The compiler now accepts the flat floating
record import that failed on update 3. Record edits across modules,
borrowed arena imports and direct native object types still failed in
the reduced probes recorded in the lane blocker log.

An extra wasm32 build isolated a link failure to the checked, saturating
thread product. A wrapping multiply and reverse division produced the
same result at link time.

```text
wasm32 clang failed (exit status: 1):
wasm-ld: error: --32df9d.o: undefined symbol: __multi3
clang: error: linker command failed with exit code 1 (use -v to see invocation)
```

Splitting the first product at 32 bits bounds both products and the
carry. The 31,827-byte freestanding graph links. The Node probe checks
the joined result and the 17 Rust thread-count observations via the
wasm ABI. This says nothing about running Apple SDK calls in a browser.

### Current timing baseline

The [update 4 samples](oracle/update4-baseline.csv) cover seven pairs
of 2,760,000 conversions after warmup. All 14 checksums matched. Median
elapsed time was 12.91 ms for K and 8.26 ms for Rust. Median peak RSS
was 6,963,200 bytes for K and 6,946,816 bytes for Rust. The ABI cost
is included. Substantial variation across runs on the shared machine
precludes a compiler speed comparison. The isolated K conversion was
slower. Keep shipping Rust.

### Audit totals

The repeated pass sweep rejected all 180 faults after the 2^64 case
was added. Across the nine single-module groups the recorded sweeps
rejected 1,533 of 1,568 changes with zero final timeouts. Three survivors
were subsequently rejected separately by the strengthened validation,
surface and transfer checks. The other 32 have equivalence explanations
in their group tables. Together with the earlier 765 reports and 559
native trials this covers all 22 production files. These were incremental
sweeps over the course of the port, spanning compiler updates. At that
point the driver reran 123 targeted faults during every full check.

The combined native test run passed 247 Metal and 60 painter tests, with
five and seven ignored respectively. The opt-in pacing window was skipped.
All 53 skip controls failed at their expected assertions. The 36 assigned
test files compared byte for byte with the original files in the integrated
workspace. The adapter build reports unused Rust constants and an unused
mutable binding where K took over the corresponding decisions.

## Shared resource directory and memory walk

The live and staged tables use linear probing, full pair equality and tombstones.
K selects growth before a loan reaches three quarters occupancy. It repacks
without doubling when removals have left enough space. The retained native
objects move at K-selected positions. The slot order can differ from Rust's
HashMap iteration. The exposed memory projection is additive and compares
all eight totals. No public operation promises that private order.

The unmodified Metal Map alias and FxHasher supply old values, lengths and
initial probe positions in shared/map.tsv. A separate integrated differential
test forces rebuild and reuse over 4,096 operations. The memory oracle has
40 complete report transcripts. The shared tests further split bucket and
flight receipts into individual items, empty inner collections and repeated
SDK reads. Rust performs no subtotal or size arithmetic on the live path.
These replays run on optimized native, ASan/UBSan, Pilot and wasm32.

At compiler 335a4d45 the first combined check passed 24 modules, 132
archive exports, 54 shared tests on native and wasm32, 247 Metal tests
and 60 painter tests. All 62 bypass controls failed as required, including
the isolated final-result substitution. The first broad sweep left 13
directory and eight accounting faults. Initial hash slots, wraparound,
adjacent live slots, malformed loans and invalid sources raised the
standalone suite to 56. The repeat refused 116/116 directory and 127/130
accounting mutations. The three equivalents in mutation-survivors.tsv
change no reachable total or request. Run shared/check.sh or set FOCUS
to directory or accounting and run shared/check.sh replay in the mutation
copy. The two selectors leave other implementations unchanged.

## Ordered layer directory

GmLayerIndex supplies binary search and ordered shifts on a unique key
prefix. Rust preserves destructor order in the parallel retain loan. The
combined check passed 25 modules, 63 shared tests on each native arm and
wasm32, 247 Metal tests and 60 painter tests. All 65 bypasses failed,
including separate skipped search, attach and detach paths. There were
384 comparisons with an independent Rust BTreeMap, checking every live
key after each edit. Seven files (5,435 lines) use the ordered directory.
Memory was already complete and the other six retain unrelated owners.

The sweep refused 68 of 74 seeds. Four non-progressing loops timed out in
60 seconds each (inclusive empty interval, endpoint pivot, zero search
advance or zero shift decrement). The complete-prefix lookup added to
test_shared_layer_limits rejected the stricter length precondition on a
separate replay. Only the alternate search pivot is equivalent.

## Mutable surface state

The integrated surface path keeps a GmSurfaceState in the native retain
shell. The executor lock protects a projection to three held states.
The lock is released before nextDrawable. A named predicate distinguishes
a supplied drawable from an update carrying none. K matches the stored
source tag, chooses the fallback and updates the resize retry state.
The host still borrows pending updates for timing and transfer. This
publishes MetalSurface, NextDrawable and the held-slot decision without
claiming the rest of surface.rs. The check passed 26 modules, 65 shared
tests on each native arm and wasm32, 247 Metal and 60 painter tests,
and rejected all 68 bypasses. Of 89 mutations, 88 failed. The one
equivalent extends a private array by one unused word.

## Staged payload precedence

The object visitor now calls gm_object_resolve for both live and staged
loans. The selected slot contains the native retain. The K-only arena
stores complete GmObject values across sibling calls, refusing an incorrect
kind or index without changing the result. The first fixture used
arena_new(4), which starts with four initialized rows. Using arena_new(0)
exercises real growth. The combined check passed 27 modules, 67 shared
tests per native arm and wasm32, 247 Metal tests, 60 painter tests and
69 controls. The initial sweep accepted a weaker pair-length check.
A staged hit with a malformed live loan caught it. All 30 seeds failed
on the repeat. This publishes the typed payload protocol. Host object
variants and device-owned descriptors remain under resources.rs.

## Native lifetime records and counters

The integrated host keeps local retain slots for each layer and encoder
pair. K decides raw access, release routing, close retries, quarantine,
texture levels, mip clipping, counter increments and snapshot deltas.
Layer claims across clones still require the SDK association and monitor.
The K claim protocol is available to a shared owner under that monitor.
The release build keeps the original empty counters. This check exercised
the debug path. It passed 29 modules, 71 shared tests on each native arm
and wasm32, 247 Metal tests, 60 painter tests and 73 bypasses. The two
mip equality mutations were equivalent, with 74 of 76 faults refused.
The counter sweep rejected all 130 faults. These interfaces remove owner
dependencies in multi-purpose source files but leave their other duties
partial.

## Typed arena loans

The 49 specializations in shared/arenas.tsv cover 48 shared owners,
including both main and target records for PipelineKey. All 98 mutations
of their checked accessors failed. The additional record declarations in
rows.lsrk had no seedable expressions. The separate wasm calls for an
empty get and exchange check contract status 4 for every type. The
combined run passed 120 shared tests on each native arm and wasm32,
247 Metal and 60 painter tests and all 73 controls. The 50 original
record definitions and their schema digest did not change. These are
published K interfaces. No directory can infer source completion merely
from a successful storage test.

## Ordered numeric and byte keys

The six additional map consumers share gm_order.lsrk. Full numeric
prefixes and bytewise keys determine order. A hit returns both the
previous value and its position. An erase shrinks the live prefix while
preserving reusable capacity. The Rust BTreeMap oracle checks the entire
prefix after each of 208 edits, including differences at byte 64 and
present values of zero. A borrowed key must remain valid for the lifetime
of the map.

The first sweep accepted three redundant edit precondition changes and
two changes in reuse and allocation handling. The final implementation
validates the common search loan at the lookup and checks its own capacity
at edit. A one-slot budget covers replacement, refusal and reuse after
removal. The repeat refused all 107 changes. The first key sweep accepted
22 size changes. Exact-sized and one-byte-short destination loans and
an asymmetric mixture of blend targets refused all 120 on the repeat.
The map interfaces are published. Conversion of the existing BTreeMaps
and BTreeSet remains per consumer.

The ordered-map combined check passed 31 ABI modules, 136 shared tests
on each native arm and wasm32, 247 Metal and 60 painter tests with all
73 bypasses rejected. The exact-size extension also passed a focused
replay before inclusion in the subsequent combined check.

## Shared callbacks and Update 6 verification

GmSignal holds one pending delivery, identified by destination and ticket.
Finishing a stale or already consumed ticket leaves the owner's state
alone. The stored tag selects the presentation, completion, report or
pipeline action. The host retains the SDK block and carries out the
returned action. A second module passes a named predicate for an exact
layout or the first variant of a shader. It also carries the display link
generation over SDK reads and transfers an orphan only on successful
detachment. The archive hooks preserve primary failures and check the
device and inode under the path lock.

The callback sweep refused all 121 changes. The initial visitor sweep
missed a key stride fault. A 4,032-byte loan now distinguishes 63 full
keys from the neighboring stride. The repeat rejected 111 of 113.
The remaining two change the capacity of an unobservable scratch array.
The delivery path uses words 0 through 7. The ninth word belongs to a
different operation.

Across the changed shared implementations, the final sweeps seeded
1,204 faults. After the full-prefix lookup replay, 1,191 were refused,
four timed out in non-progressing layer loops and nine were equivalent.
The nine are itemized in mutation-survivors.tsv. These figures exclude
the separate targeted controls in the default check. For a focused run
set FOCUS to the stem without gm_ (or arena_ops or rows), then use
shared/check.sh replay as the mutation command in a scratch copy with
its own target. The frozen shared.lsrk remained byte-identical.

The initial inventory covered 20 source files and 10,060 distinct lines.
The 78 entries in SEAMS.tsv overlap. They record seven adoptions and
71 other published interfaces. Related arena specializations, map
encodings and callback operations were checked and committed together
by implementation. The only new complete source is memory.rs, 71 lines.
A published interface still needs a consumer conversion and independent
bypass controls before any other file can be promoted.

The final shared run passed 141 tests per native arm and on wasm32,
including the new stride case. An additional 98 empty arena reads and
exchanges returned contract status 4 on wasm32. A fresh isolated build
with no reference tree produced a byte-identical 45,615-byte joined
module and passed all 17 Rust workgroup observations. The 36 Metal test
and support files and all 27 painter Rust files compared byte for byte
with the pin in the integrated copy.

The final combined check passed 33 ABI modules with 172 unique generated
exports. Native and wasm32 each recorded 583 Lean approvals and 479
residual checks. The 540 group replays, 50 original layout tests, one
joined test and 141 shared tests make 732 tests per native arm. The Rust
reports harness passed nine tests. The integrated Apple run passed 247
Metal and 60 painter tests, with five and seven ignored respectively.
All 123 targeted K mutations and all 73 native bypass controls failed
as required, including the three isolated accounting controls.

## Group handoff and compiler Update 7

Commit 79b66f566 left reports with the lead and opened all ten other
groups as ready. Every open directory already contained partial K code,
a join manifest and a coverage table. The 78 shared dependencies have
seven native adoptions and 71 other published interfaces. The handoff
now names every dependency under each consumer. There are 210 distinct
group and dependency pairs. Numbers of lines in SEAMS.tsv overlap.

The merged compiler is 3214567e49a7c269f30b969994aa3e2fde1541a2.
The five base dependencies were byte-identical in snapshots 006 and
007. No device or manifest vendor code changed. Rechecking the earlier
graph gave 585 approvals and 477 residual sites on each target. The
two new approvals were in resources and transfers. No earlier approval
count fell. That run passed the original 247 Metal and 60 painter tests
and refused all 73 existing controls. The previous mutation results
remain attributed to their original compilers.

Each Laser test invocation selects one generated file. The common
driver now checks the version 2 entry path, completion status, individual
test statuses, totals and arms. A negative replay must actually fail a
test. A missing, invalidated or rejected entry cannot pass as a refusal.
No previously skipped multi-file input was found.

## Timestamp SDK requests

The oracle substitutes an observing device and descriptor for the SDK
types in the three unmodified Rust function bodies. Its 85 traces cover
clock storage, ten sample counts under success and refusal, and 64
attachment pairs including 0/1 and 4094/4095. K supplies the complete
ordered selector batches. An independent run with the actual Rust
dispatcher and the K archive reproduces the same traces. The integration
also reads the slot and all four indices back from a real Metal
descriptor. The pass and buffer retain their original host lifetimes.

The initial requests.lsrk sweep refused 100 of 103 changes. Three
weaker packet bounds passed valid-input tests. An output one word short
must fail before any store with status 4. Each of the three original
mutations instead returned status 1 on a standalone wasm32 replay.
The new test checks the unchanged output and return slot too. All three
were refused on separate reruns. Reproduce with GM_FOCUS=requests
and ./check.sh replay. The joined wasm32 test checks the same 85 traces
and three short loans. The request entry points have 27 approvals and
zero residual sites in the separate build.

## Replaying all 17 device unit tests

The ordinary integration runs with the upstream tests unchanged and
without extra observers. A second pair of scratch builds records inputs
on each case's test thread. One runs the original Rust bodies, the other
the K adapters. Both validation modes run in the upstream child process
under Metal API validation. Their files are separate because the nil
depth state is meant to fail in the child. The scripts compare the
original and integrated streams byte for byte. Only the second scratch
build also logs completed K calls, after the generated binding checks
the returned status. Each case has required operations in oracle/cases.tsv.

The vendored device graph separately decodes and re-encodes 706 submitted
frames with 275 commands and 230,717,184 wire bytes, including all large
upload payloads. The six fixed tick conversions compare with the pinned
Rust observations. The 29 device capability masks compare with Rust's
contains operation. Replaying the inputs establishes test coverage for
src/tests.rs. It makes no additional source claim for queue, transfer or
validation. The extra device library is test scaffolding. The shipped
Metal graph still uses the original 50 shared record layouts.

The [complete repeat](oracle/requests-mutations.tsv) under 3214567e
refused all 103 seeded changes with zero timeouts and zero survivors.
A separate tamper check removed gm_queue_scan from the empty-frame log,
truncated an anisotropic submission and omitted the nil validation child
in three independent copies. The replay refused each. Substituting an
invalidated entry, a rejected entry or a different path into the test
report also failed the driver.

An initial archive command from the crate subdirectory produced an
empty export and the launcher reported `no such file or directory:
./check.sh`. Repeating the export at the repository root with
`git archive HEAD:examples/exact3/gpu/metal` supplied the whole subtree.
Without a Rust source tree it passed build and replay on all 138 reports
tests. The 46,115-byte wasm32 module matched the integrated build byte
for byte and passed the joined call, 17 workgroup products, 85 SDK traces
and three short loans.

## Reports handoff result

The combined check passed on compiler 3214567e with 34 production ABI
modules and 175 unique exports. Lean approved 613 sites with 477 residual
checks on both native and wasm32. Each native arm passed 552 group
replays, 50 original layout tests, 141 shared tests and one joined test.
The Rust harness passed nine tests, including the million counter inputs.
The Metal suite passed 247 with five ignored and painter passed 60 with
seven ignored. The 36 upstream Metal test and support files and all
27 painter Rust files were byte-identical in the integrated copy.
All 127 targeted K mutations and 77 adapter controls were rejected.

Reports is done with four complete sources and two replayed test files,
1,351 Rust lines in all. All ten open groups have directories from earlier
work. The last-open-group rule therefore selects no new group. The
aggregate evidence captures each group's Update 7 counts and hashes from
the isolated checks. The group directories themselves stay with their
respective writers.

## Lead pass after the lane allocation changed

The new instruction gave the lead the dependency-free groups even
when their earlier partial work was already present. I took archive,
validation and native separately, in that order. I retained each
published path and prerequisite. After each group I merged the local
integration branch and checked a clean export of the combined tree.
The three runs used compiler 3214567e. They passed 247 Metal tests
and 60 painter tests each. Their isolated group case counts rose
from 26 to 40 to 43 and their integrated skip counts from 78 to 80
to 81. The later streaming repeat is recorded separately below.

* Archive now compares Saved metadata and orders the request in K.
  The host supplies Path equality and observed metadata. K matches
  the identity, timestamp and key, including the unavailable-time case.
* Validation now chooses shader entry refusals and checks binding
  minimums. The original live view still supplies the visited entries.
* Native now chooses SDK build flags and compute timestamp attachment
  requests. Cargo executes the commands and the host sends K's selectors.
  The SDK comparison exercises 1,250 combinations. On wasm32 the
  compute descriptor check also uses 64 traces and ten short loans.

The isolated case driver enumerates Rust's own tests and runs each
in a separate process. It observes successful bindings after the ABI
returns, including on worker threads. This proves that a named call
ran for each case. For example a registration test reaches the K queue
scan while its shader registration still runs in Rust. The seven
additional replayed files confer no further source ownership.

The changed-reply tests build a scratch K implementation, first check
the production adapter's response, then compile a version that executes
K and returns the stock Rust result. All ten archive and ten validation
entries and the ten listed native entries refused the stock result.
The separate integrated skips check the upstream tests or a named SDK
assertion. These counts do not establish changed-reply coverage for
older reports, the rest of native or the seven dependent groups.
No serialized Rust derive substitutes for the new K operations.

### Wide archive inputs

The old contiguous loan could not represent the full range of a host
Vec. The adapter now lends 64 KiB windows. The complete base digest
is prepended unchanged in scratch to reach its private compressor.
K maintains the partial block and chaining words, counts bytes in u64,
writes the header and chooses the admitted payload span. The Rust
differential compares a million generated keys, a million envelopes and
a million payloads through both paths. It includes 874,500 misses.
Seven boundary sizes check the cutoff. A repeated-block test consumed
4,294,967,425 bytes against Rust without allocating a file of that size.
It tests the hash length carry. End-to-end Metal file I/O at that size
remains unmeasured.

The [seven pairs](archive/oracle/stream-baseline.csv) all agreed on
the digest. Each sample hashes eight 4 MiB inputs. Median elapsed time
was 99,924,042 ns for K and 102,207,125 ns for Rust. Both reached
6,193,152 bytes peak process RSS. The shared host and spread of the
samples preclude a speed conclusion.

### Faults found while extending the probes

The first SDK sweep let `packet.len>=data.len` change to a strict
comparison. The first compute sweep let a required length of 10 drop
to 9 and two zero writes move to adjacent words. The fixes exercise an
exact fit, prefill the packet and test every shorter loan. The first
streaming sweep let `size!=0` change to true or `size!=1`. Finishing
an empty stream with untouched state now distinguishes both. The last
survivor shortens a clear by one byte that base_pad256 always replaces
with the length before compression. See [the rationale](archive/mutation-survivors.tsv).

| Repeat on 3214567e | Refused | Seeded | Timeouts |
|---|---:|---:|---:|
| [Saved metadata](archive/oracle/revision-mutations.tsv) | 31 | 31 | 0 |
| [Preflight](validation/oracle/preflight-mutations.tsv) | 18 | 18 | 0 |
| [SDK](native/oracle/sdk-mutations.tsv) | 72 | 72 | 0 |
| [Compute timestamps](native/oracle/stamp-mutations.tsv) | 38 | 38 | 0 |
| [Streaming](archive/oracle/stream-mutations.tsv) | 112 | 113 | 0 |

Early harness builds failed with Rust E0369 on a comparison and E0308
and E0521 on the mock protocol objects. The fixtures now match the
borrowed SDK signatures and boxed errors. The SDK build script also
failed with `ld: library '…/libcandidate.a' not found` when passed a
whole path as a library name. The Apple build uses LIBRARY_PATH with
the joined library name. K rejected a parameter named out with
`[LSR0002] expected parameter name; found 'out'` and the digest join
with `mixed indentation. Use one tab or two spaces per level throughout the file`.
The parameter is now packet and the new digest extension follows the
provider's two-space indentation.

## Combined result after the streaming change

The clean export of 8cee989abf passed the full check in 611 seconds on
Darwin arm64 with compiler 3214567e. All ten isolated evidence hashes
match the aggregate and each group names the same compiler and Rust pin.
The combined graph contains 38 listed ABI modules and 185 unique exports.
Lean approved 649 sites and left 516 residual checks on both targets.
An independent build with no Rust tree and an empty compiler cache
produced the same 51,895 wasm32 bytes.

Each of Pilot, optimized native and ASan/UBSan passed 729 group tests,
50 record tests, 141 shared tests and one joined test, or 921 per arm.
The 141 shared cases also passed on wasm32, with 98 invalid arena access
probes. The joined wasm32 entry passed, together with 17 workgroup
products, 85 render timestamp traces and three short loans. Nine Rust
reports harness tests passed. All 148 targeted K mutations and all
84 integrated bypasses were rejected.

Metal passed 247 with five ignored. Painter passed 60 with seven ignored.
The 36 Metal test and support files and 27 painter Rust files matched the
pin byte for byte. The 17 reports cases and 43 additional cases all
passed the per-case checks. The [aggregate evidence](evidence.json)
includes the successful binding names.

The [blocker audit](BLOCKERS.md) leaves no eligible open group. Reports
is done. Archive, validation and native remain partial on typed provider
loans and Apple ownership. Their seven dependents keep their published
state. Of the 62 unique files, four are complete, nine are replayed,
19 are partial and 30 remain untouched. The 32 rung 3 rows span 14,406
physical lines, including the Rust remainder of each partial file.
The 30 rung 0 rows span 10,713 lines. No row is at rung 1, 2 or 4.

## Staffed group handoff and device imports

The coordinator resumed staffing. No gpu-metal group checkout or
group request had appeared at aa4e82d684. Every directory under
Metal in that merge was earlier lead work. I reopened the three
partial lead rows for staffing and took pacing in its own commit.
Surfaces and executor both list it as a direct dependency.

The device provider now exports handle, shader key and command
modules. The updated reader and binding sources and all three new
providers are vendored unchanged. The new consumer sends a shader
key through a device command and looks up the resulting Metal key.
The first test failed on all three arms with a false result because
I expected u32 MAX for a missing layout. The published lookup returns
the row count on a well-formed miss. The corrected expectation is one.
The consumer passed on all arms and wasm32. The combined run at
6811eb6b63 passed 142 shared tests on each target, the 247 Metal and
60 painter tests and all 84 integrated skip controls. The device
command writer does not yet supply a reader for a live transaction.

## Pacing slot and thread handoff

The pacing overlay now imports the existing GmPacingSlot operations
for begin, deliver and detached release. The binding uses one-based
tokens for the pending and orphan references held by the locked slot.
Rust still locks, stores native retains and performs the requested
releases. The first link probe failed with `[LSR0202] unused import
gm_link_begin`. It now calls the imported operation and checks both
the captured generation and updated count.

The K source choice preserves Metal precedence over CA and the
no-link fallback. The visible pacing status and layer availability
come from one decision. A fault precedes a ready pending update,
including when the deadline has just expired. The joining caller
asks K before reading the report, inspecting the thread or joining.
A cached outcome causes no second join. A successful detach returns
the orphan for release under the lock before the report is visible.

The paired mock holds time fixed during delivery. It performs 250,000
complete begin, deliver and take cycles, checking 31,250,125,000 as
the sum of returned serials. The [seven pairs](pacing/oracle/baseline.csv)
measured a median 9,687,916 ns with K against 6,675,792 ns with Rust,
about 45 percent more elapsed time. Peak process RSS was 2,015,232 and
1,966,080 bytes respectively. Both paths include lock acquisition
and the Rust pending container. Neither pays for a real drawable.
The only new K implementation, gm_detach.lsrk, uses scalar decisions
and allocates no persistent buffer.

The isolated check replays 241 original observations in 25 tests on
three builds. The actual Rust overlay also regenerates all 241 results.
All eleven stock-result substitutions failed their own assertions.
All 65 broad mutations in the earlier pacing prototype were
refused with no timeouts. The controls cover the adapter calls in
the extracted methods. They do not test the operating system's
treatment of an absent display class or an unresponsive window.

### Which tests reached K

The first integration at 1bcc0c6fbe passed Metal and painter, then
the new per-case gate rejected my expected detach trace. Its output
was as follows.

```text
AssertionError: ('pacing_fault_tests::a_failed_join_is_reported_and_the_layer_acquires_nothing', ['gm_pacing_join', 'gm_pacing_status', 'gm_link_detached'], ['gm_counts_add', 'gm_counts_since', 'gm_directory_capacity', 'gm_directory_edit', 'gm_directory_empty', 'gm_directory_next', 'gm_feedback_cancel', 'gm_feedback_collect', 'gm_feedback_commit', 'gm_feedback_ticket', 'gm_layer_drop', 'gm_layer_open', 'gm_layer_raw', 'gm_layers_capacity', 'gm_layers_edit', 'gm_layers_empty', 'gm_layers_find', 'gm_link_begin', 'gm_link_deliver', 'gm_native_claim', 'gm_native_handler', 'gm_native_texture', 'gm_object_resolve', 'gm_pacing_join', 'gm_pacing_rate', 'gm_pacing_source', 'gm_pacing_status', 'gm_pacing_take', 'gm_probe_step', 'gm_queue_scan', 'gm_queue_serial', 'gm_report_ns', 'gm_scope_event', 'gm_scope_open', 'gm_surface_drawable', 'gm_surface_missing', 'gm_surface_observe', 'gm_surface_open', 'gm_surface_visible', 'gm_surfaces_claim', 'gm_surfaces_extent', 'gm_surfaces_present', 'gm_texture_open', 'gm_validation_texture'])
```

The `JoinFails` seed panics before the pacing thread calls
`Shared::detached`. The current gate requires gm_pacing_take, the
status query and the join and forbids gm_link_detached in that case.
An invalidation failure does reach the callback and must still show
it. The throwing handler runs in a child whose stderr Rust captures.
The observer now uses a fresh append-only file for this named case.
The parent and child inherit the same trace destination. The observer
writes after a successful ABI return. The unmodified child reached
gm_native_message. No observer is present in the normal crate suites.

An extra inspection ran all 15 tests in src/pacing_tests.rs in
separate processes. Fourteen reached K, including the deliberate
foreign-exception child. The remaining weak-import availability test
compares a native SDK symbol with the macOS version without calling
K. The entire file stays at rung 0 under the whole-file rule.
The real-window executable is still opt-in. The [current blockers](BLOCKERS.md)
give two minimal private-symbol import failures and the corresponding
source joins. All 50 frozen records still use direct imports.

## Combined result with the pacing group

The full root check at 128eec5767 passed in 546 seconds on compiler
3214567e. The ten isolated group hashes and both pins match the
aggregate. All 48 vendor blobs agree with their providers by content.
The native and wasm32 builds have 39 listed ABI modules and
190 distinct linked exports. Both recorded 649 Lean approvals and
516 residual checks. An independent build with the Rust tree unset
produced the same 52,366 wasm32 bytes.

* Pilot, optimized native and ASan/UBSan each passed 928 tests.
  This includes 735 group tests, 50 frozen record tests, 142 shared
  tests and the joined test. The Rust reports harness passed
  9 tests. All 142 shared tests also passed on wasm32.
* The wasm32 checks covered 98 invalid arena accesses, 17 workgroup
  products, 85 render traces and three short loans. The native group
  also checked 64 compute traces and ten short loans on wasm32.
* Metal passed 247 with 5 ignored. Painter passed 60 with 7 ignored.
  The 17 reports cases and 54 other cases in 9 files passed the
  individual replay checks. The run rejected 155 targeted K faults,
  87 integrated bypasses and 41 stock-result substitutions.

The 62 original files still have exactly one owner and coverage row
each. Eleven replayed tests and four complete sources accompany 19
partial rows at rung 3. Their 14,806 lines include unported Rust
inside the partial files. The other 28 files and 10,313 lines stay
at rung 0. The two newly adopted callbacks raise adoption to nine
of 78 published interfaces. All 210 consumer mappings were present.
No separate Metal group checkout or pending request was visible on
the last merge. Nine groups remain open for staffing.

## Fixed-vector refusals under the December 15 CPU limit

I preserved the 155 successful fixed-vector refusals from the full
128eec5767 run. Its 29 file records identify the source commit. The
migration checked both pins, every group's published and scratch
evidence against the aggregate digest, one nonzero Laser test command
per refusal and the exact failed-case counts. I reproduced the old
edits and compared the resulting bytes and generated test source with
the new per-file lists without running another sweep. The staged K
dependencies matched the original work directories byte for byte.
The new driver hashes include the verification code introduced here.

I first tried a scratch migration after changing the mode selector
and it entered the normal group check. It stopped with
`archive/gm_archive.lsrk: stale or missing seeded evidence`.
The script then stopped at the intended staging boundary. Verification
with a deliberately unusable compiler path passed for all eleven
groups. Seven separate scratch changes were rejected, covering native
source, vector whitespace, a vendored compressor, a shared row,
a generator, a saved failure count and the compiler pin. The first
whitespace probe made an invalid record and failed during parsing.
The valid whitespace probe also failed through the hash check.

The historical broad sweeps above retain their original
pins and limits. They give no fresh evidence for later edits. Changed
implementations use a fixed-vector fast stage, up to 40 faults per
file and at most two jobs. The unmodified suites, generated comparisons
and integrated adapter controls still run in a full check.

## Native callback integration on 479d25e07f

At the merge of aa4e82d684 the native group was still unclaimed.
The independent build with no Rust tree and a fresh compiler cache
produced a byte-identical wasm32 graph. The same 29 K targets and
their focused inputs still match the seeded records. The native
[callback comparison](native/research.md#delivery-tickets-on-3214567e)
checks all seven changed presentation entries and the error classifier.
Both the stock and integrated tests retain the actual SDK block
registrations. The optional snapshot path was exercised separately
on the recording SDK.

The first full run stopped in the unmodified boundaries test. Its
first poll again included an early skipped presentation.

```text
thread 'nil_required_drawable_objects_refuse_then_real_drawable_commits_on_same_handles' (39125790) panicked at metal/tests/boundaries.rs:380:9:
[Reply { submission: SubmissionId(2), generation: 1, body: Committed }, Reply { submission: SubmissionId(2), generation: 1, body: Presentation(PresentSkipped) }]
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    nil_required_drawable_objects_refuse_then_real_drawable_commits_on_same_handles

test result: FAILED. 6 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s

error: test failed, to rerun pass `-p exact-gpu-metal --test boundaries`
```

I saved the exact failing binary and built the unmodified boundaries
target from the Rust pin with Cargo offline and locked. I ran the two
seven-case binaries in alternating order for [20 pairs](native/oracle/boundary-pairs.csv).
All 280 case invocations passed. Both versions collect a ready answer
at commit and on poll. In both versions a reported time that converts
to zero maps to a skipped presentation. The failure alone cannot
establish what time the SDK supplied or when that callback ran.
I made no change to the tests, callback timing, poll order or thresholds.

### Combined rerun at the same revision

The full check passed at 479d25e07f in 504 seconds. The [aggregate
evidence](evidence.json) includes all ten scratch group hashes and
the hashes of the ten published records. The scratch results agree
with the published group results, with a new field distinguishing
verified refusals from faults executed during a run. Both pins match.
No production K, replay vector or Rust assertion changed between runs.

* All three K builds passed 928 tests each, including 735 group tests,
  50 original record tests, 142 shared tests and one joined test.
  All 142 shared tests passed on wasm32. The joined native and wasm32
  builds each retained 649 Lean approvals, 516 residual checks and
  190 exports across 39 modules.
* Nine Rust oracle tests passed. Metal passed 247 with five ignored.
  Painter passed 60 with seven ignored. All 36 Metal test and support
  files and 27 painter Rust files matched the Rust pin byte for byte.
  Case replay matched 17 reports cases and 54 further cases in nine files.
* The trace for the failed presenting buffer includes both gm_signal_open
  and gm_signal_finish. The throwing drawable child also reached
  gm_native_message. Bypassing its delivery made the child observe zero
  callback results instead of one. Skipping classification failed
  the background-refusal case. All 89 integrated bypasses and 49
  stock-result controls were refused. The default check verified
  155 fixed-vector fault results from the earlier sweep.

Four more shared callbacks now have native consumers. Of the 78
interfaces, 13 are adopted and 65 remain published for adoption. All
210 group handoffs match the waiting paths. Native keeps its two
affected production files partial. The 34 rung-3 files cover 14,806
lines including partial rows. The remaining 28 files cover 10,313
lines at rung 0. No separate Metal lane or unanswered request was
present. The [blockers](BLOCKERS.md) and [provider requests](NEEDS.md)
identify what still prevents complete replacement.

## Clean combined builds on 3214567e

I fetched and merged the local integration branch at aa4e82d684f.
The published group paths and prerequisites were unchanged. I built
that branch and the lead branch in separate clean local clones.
Each build used an empty Laser cache and an empty output directory
outside the clone. I removed the lane and Rust tree variables, ran
`./check.sh build` with a 1,200-second timeout and checked for a clean
checkout before and after. A Python audit hook logged each driver
subprocess invocation to scratch. The build used nine release builds
with Lean, one Laser check and one native symbol listing. It invoked
no Rust compiler, Cargo, Laser tests or Node process.

[The measurements](oracle/clean-builds.csv) cover the complete command
after cloning. The integration branch took 4.924 s for 34 ABI modules.
The lane took 5.217 s on ea09b62173 and 4.789 s on 27a75b4049 for
39 ABI modules. All three included the eleven groups in manifest order.
After each build, I inspected the wasm32 module's export table without
instantiating it. Each generated ABI entry appeared once on each target,
175 on integration and 190 on the lane. The two lane builds produced
identical wasm32 bytes. These single observations establish successful
cold builds on this machine. They do not measure worst-case fleet load.

The build now stages both outputs under a newly created graph directory
and publishes them only after checking the native definitions and the
wasm32 header and presence of a body. I left a valid pair in the output
directory and used a scratch compiler wrapper to remove the fresh
archive, remove the fresh module or truncate it to the eight-byte
header after an otherwise successful compilation. The build exited
nonzero in each case and preserved the hashes of both previous files.

```text
RuntimeError: Joined native build produced no archive
RuntimeError: Joined wasm32 build produced no module
RuntimeError: Joined wasm32 build produced an invalid or empty module
```

The [layer claim comparison](native/research.md#layer-claim-protocol)
uses the existing shared K owner with the association read inside the
SDK monitor. No production K or fixed vectors changed. The group keeps
ffi.rs partial because dispatch, object retention and other callback
work remain with the host.

### Combined check at 27a75b4049

The same committed code passed the full check in 477 seconds.
[The aggregate evidence](evidence.json) includes the fresh and
published hashes for all ten isolated groups. The two pacing cases
for a competing device and release on detach, loss or drop both
reached gm_layer_claim. Skipping acquisition failed the unchanged
fresh-layer attachment case. Skipping release independently failed the
reattachment case. Each reported the expected busy layer. The earlier
intermittent first-poll assertion passed in this run.

All 928 K tests passed on each of the three arms, including the 50
frozen record tests. All 142 shared tests passed on wasm32. Nine Rust
oracle tests passed. Metal passed 247 tests with five ignored and
painter passed 60 with seven ignored. The check rejected 91 integrated
bypasses and 52 stock-result substitutions. It verified 155 prior
fault refusals by hash. All 36 Metal test and support files and 27
painter Rust files were byte-identical to the pin.

Of 78 shared interfaces, 14 now have native consumers and 64 are
published for adoption. All 210 handoffs still match. There were no
other Metal lanes or requests for type changes. The 34 rung-3 rows
cover 14,806 lines including 19 partial files. The other 28 rows cover
10,313 lines at rung 0. Native association storage, SDK object lifetime
and the outstanding [provider interfaces](NEEDS.md) remain blockers.

## Pipeline callback and clean builds at f618f7870a

The integration branch remained at aa4e82d684f. No other Metal group
lanes or group requests appeared. The native group now uses the
[shared tag 4 operation](shared/gm_callbacks.lsrk) for one-shot
delivery from a pipeline block. The live block consumes its ticket
before calling the supplied destination. The channel remains responsible
for detecting a disconnected receiver and releasing the undelivered
retain. The resource batch still drains the outstanding receives and
selects its earliest refusal. The shared interface count is now
15 adopted and 63 published. All 210 group handoffs still agree with
the affected Rust paths. No K or fixed replay input changed.

The [native measurements](native/research.md#pipeline-callback-delivery)
cover both channel outcomes and the ownership checks. The SDK double
returned to one retain after success, reported failure, absent objects
and duplicate notifications. The 256 additional two-thread trials
each delivered once through the K ticket. In the single-completion
benchmark, 250,000 registrations took 31.826 ms in Rust and 40.381 ms
through K in the median. Peak process RSS was 2,146,304 bytes for both.
These measured the channel and the mock callback. They exclude GPU
compilation and scheduling.

I reran the clean-clone build on both branches with empty caches,
without the Rust source environment. Integration took 5.790 s and the
[lane build](oracle/clean-builds.csv) took 4.085 s. All eleven groups
were linked in order. Neither build invoked tests or Rust. Separately
reading the two export tables confirmed the 175 declared functions
on integration and 190 on the lane, once each for both targets. The
wasm32 digest on each branch matched its previous clean build.

### Real pipeline callback

The stock inline test in src/ffi.rs drops its receiver before compiling
a real pipeline. The normal Metal suite passed that test. I also used
the instrumented library test executable named in case-artifacts.log.
I copied it during the per-case trace stage, before the bypass rebuild,
then ran it with `--exact ffi::pipeline_callback_releases_unclaimed_result --nocapture`.
The only recorded calls were gm_signal_open followed by gm_signal_finish.
I checked the inline test body against the pinned source. The mixed
production file still counts as partial.

The independent bypass keeps the receiver disconnected and reports a
compilation failure in place of asking K to deliver. The unchanged
assertion failed as required.

```text
test ffi::pipeline_callback_releases_unclaimed_result ... FAILED
assertion `left == right` failed
  left: (false, false)
 right: (true, false)
```

The isolated stock-result control checks the opposite error. It runs
the adapter against K that suppresses a successful handoff, then
substitutes the original Rust delivery. Its assertion failed with
`stock result: compile_pipeline`. This connects one named K decision
to the callback result even when the adapter has made both ABI calls.

### Combined verification

The full check passed in 549 seconds. All 14 Laser reports were
complete on optimized native, sanitizer and Pilot, with 928 tests
per arm. This includes 735 group tests, 50 shared record tests, 142
shared operation tests and the joined test. The 142 shared operations
also passed on wasm32. Both joined targets recorded 649 approved
and 516 residual Lean sites. The cold and full builds produced
identical 52,366-byte wasm32 modules.

The [aggregate evidence](evidence.json) records nine Rust oracle
tests, 247 passing Metal tests with five ignored, and 60 passing
painter tests with seven ignored. The 36 Metal test and support
files and 27 painter Rust files matched the pin byte for byte.
The check verified 155 prior fixed-vector refusals by hash and
rejected all 92 integrated bypasses and 53 stock-result substitutions.
The ten scratch reports matched their respective published results.
The earlier intermittent waits and first-poll failures did not recur.

Coverage remains at 34 rung-3 rows and 28 rung-0 rows. The former
include 19 partial files. The channel and SDK lifetime work above,
the [external interfaces](NEEDS.md) and the remaining
[group dependencies](BLOCKERS.md) still prevent a complete port.

## Texture transfer requests at 9e63bf1cec

I merged origin/port/exact3 at aa4e82d684f. All 48 vendor files
still matched the checkout. There were no Metal group requests or
other Metal lanes. The shared [copy operation](shared/gm_copy.lsrk)
now consumes the frozen GmTextureCopy layout and the device provider's
GdRect slice. It chooses the selector and emits all 13 arguments in
SDK order. A missing token, invalid rectangle index or short output
returns zero and preserves the caller's output. The shim holds the
buffer and texture, lends one rectangle and dispatches the request.
The device visitor and transfer staging owners still validate the
subresource and allocate its backing storage. The encode row stays
partial. Of the 78 interfaces, 16 now have native consumers and 62
have published operations. The same 210 group handoffs apply.

### Reference and negative controls

The [recording encoder](shared/copy.rs) runs the pinned method extracted
from ffi/encode.rs. [The 64 saved rows](shared/copy.tsv) include uploads
and readbacks with zero and nonzero origins, different layer and mip
indices, padded staging and high offset bits. Deliberately extreme
values test transport with a recording SDK. They are never submitted
to Metal. The [native overlay check](native/oracle/texture_copy.py)
compares the emitted messages and repeats them with K using the mip
level as the layer. Both directions reject a separate control that
calls the alternate K and then restores the stock message. The
[native measurements](native/research.md#texture-uploads-and-readback)
include packet construction, the checked call and reading back the
recorded message. Median time rose from 3.260 to 7.119 ms over
262,144 calls. Both reached 1,982,464 bytes median peak RSS.
Shipping Rust remains in place.

The only new production K source was gm_copy.lsrk. The focused replay
passed nine tests on each of three builds and on wasm32. The host
replay refused all 40 sampled faults out of 80 possible locations and
edits. No timeout or survivor required the wasm32 fallback. The parent
driver verifies the [saved input hashes](shared/copy-proof.json)
and [individual results](shared/copy-sweep.tsv). I changed each of
the 14 hashed files, the compiler pin and the Exact3 pin separately
in scratch. All 16 changes invalidated the record. Restoring each
input allowed verification again.

To repeat after an input change, use an exported LANE_ROOT and a
scratch TMPDIR. The fast stage runs only that file's fixed replay.
The fallback also compiles and runs the portable version. Inspect any
survivors before replacing the committed sweep output and regenerating
the proof with shared/blits.py.

```sh
stage='source "$LANE_ROOT/lane-env.sh" && export CARGO_TARGET_DIR="$KMUTATE_ROOT/.out" FOCUS=copy && ./shared/check.sh'
kmutate shared/gm_copy.lsrk --root . --max 40 --jobs 2 \
  --fast "$stage fast" --run "$stage replay" --out "$TMPDIR/copy-sweep.tsv"
```

### Cost of a direct device import

A fresh clone of aa4e82d684f built in 9.119 seconds. The
[lead clone](oracle/clean-builds.csv) took 11.273 seconds. Each
command began with an empty cache and the Rust source variables
unset. Both ran nine Laser release builds with Lean, a Laser check
and one archive symbol listing, without executing a test or invoking
Cargo or rustc. The native and wasm32 export tables had one definition
for every declared entry, 175 on integration and 268 on the lane.

Importing the typed rectangle brought three unchanged device modules
into the joined graph. The graph now contains 61 modules including 40
listed Metal implementations. The 78 new ABI entries consist of one
Metal operation and 77 device entries. The wasm32 module grew from
52,366 to 101,264 bytes. Lean approved 1,190 of 1,836 sites on each
target. The new operation accounts for 27 of 27 sites and its link
probe adds five more approvals. The handle, shader key and command
providers add 509 approved sites and 130 residual checks. No existing
module lost approvals. Importing a type alone can therefore bring a
substantial part of its provider into the artifact.

I ran the separate [artifact diagnostic](oracle/texture_requests.mjs)
on both the fresh clone and the full run's joined module. It places
the borrowed rectangle at five different positions among unrelated
records. It verified all 64 messages, including 64-bit offsets, and
1,024 invalid loans per build. Each refused loan left the packet
and the input bytes intact.

### Independent upload and readback checks

The unchanged parity test texture_upload_spans_two_staging_runs_with_padding
passed through the joined adapter on the real device. It stages a
1,023 by 520 write at (1, 1), then reads the full 1,024 by 521 image.
The test compares the output with wgpu and checks the last row. I ran
the same test with the upload skipped and then with only the readback
skipped. Each failed at the byte comparison with the following output.

```text
test texture_upload_spans_two_staging_runs_with_padding ... FAILED
assertion `left == right` failed: differing bytes for (SubmissionId(1), 1, 0, 1024, 521, Rgba8Unorm)
  left: 1860803
 right: 0
```

Each run kept the opposite direction active. The recorder also checked
the selector fields in isolation, so a missing copy and a wrong argument
are covered by different controls. The normal per-case traces show 23
unmodified tests reaching gm_texture_request.

### Combined verification of texture requests

The [combined run](evidence.json) at 9e63bf1cec passed in 680 seconds.
All 14 Laser reports completed across optimized native, ASan/UBSan
and Pilot. Each arm passed 937 tests, including 735 group tests,
50 frozen records, 151 shared tests and the joined test. The shared
wasm32 run also passed 151 tests. All nine Rust oracle tests passed.
Metal passed 247 with five ignored and painter passed 60 with seven
ignored. The 36 Metal test files and 27 painter Rust files matched
the pin. Both previously intermittent assertions passed.

The driver rejected 94 integrated bypasses and 55 stock-result
substitutions. It verified the 40 new copy sweep results and the 155
previous fixed-vector refusals by hash. The full and cold builds
produced identical wasm32 bytes. Coverage stays at 34 rung-3 files
including 19 partial files and 28 rung-0 files. The [external type
requests](NEEDS.md) and [group blockers](BLOCKERS.md) still apply.

## Integration at 9103dc16d5

The coordinator landed pacing, resources and surfaces. Merge
2d51a768ff takes those three directories from integration, including
the group evidence. The slot, delivery and detach code in the pacing
group supersedes the earlier lead prototype. All 77 pacing, 86 resource
and 73 surface files matched the integration checkout. A fresh fetch
returned the same tip. A reverse merge simulation produced the exact
lane tree with no conflicts.

The [cold build records](oracle/clean-builds.csv) cover both the
integration tip and the merged lane at a0e8fb775b. The latter took
5.135 seconds with fresh target and compiler caches, no Rust tree and
no test execution. All 51 listed modules were reachable. The driver
found each of 386 generated ABI functions once in each target. Native
and wasm32 each approved 1,519 of 2,314 Lean sites. The remaining 795
retain runtime checks. The merged wasm32 module was 159,794 bytes,
identical to the one in the independent joined check.

Two scratch wrappers substituted a nine-byte truncation and a valid
wasm32 file from 9103dc16d5 after compilation. The inspector refused
the former at byte nine. It rejected the latter for missing function
definitions. Both previously published artifacts kept their SHA-256
values in each run. The inspector compiles the module for reflection
without instantiating it.

The ordinary joined Rust adapter passed 247 Metal tests with five
ignored and 60 painter tests with seven ignored. The 36 Metal test
and support files and 27 painter files matched the pin. The separate
joined graph check passed 50 record tests, 151 shared tests and one
link test on each of the three arms. All 151 shared tests passed on
wasm32. The joined texture probe checked 64 traces and refused 1,024
invalid loans. The merged graph also passed 17 thread products and
85 counter traces with three short loans.

The first native host control suppressed the diagnostic it expected
by installing a silent panic hook for the entire test. The control
now restores the hook immediately after the two intentional throws.
Native passed 210 tests per arm and rejected 28 independent stock substitutions,
including the exception, description, sysctl result and archive refusal.
The archive fixture matched all 276 Foundation query sequences.

The first root run on the merge reached surfaces before interruption.
The previous lead lock for gm_surfaces no longer matched the landed
K and vectors. After refreshing the 34 fixed-input faults in scratch,
the surface check verified the new lead lock and passed 105 tests per
arm including its own view and slot tests. No group file was edited.

### Combined rerun at a0e8fb775b

The root check passed archive (144), validation (29), native (210),
pacing (62) and surfaces (105) on each of the three arms. The pacing
integration repeated the 247 Metal and 60 painter passes. The host layer
lifecycle passed. The optional window instrument returned 77 because
the display was asleep. No window pass is claimed.

The resources check matched 79 observations from 15 stock Rust tests
and the descriptor fixture. It then stopped the combined run.

```text
resources/oracle/sweeps.py, line 80, in verify
    assert cache[key]==live[key],f"stale mutation {key}"
AssertionError: stale mutation vendor_sha256
cd $GM_WORK/groups/resources && bash ./check.sh returned 1
```

The check includes all 49 vendor files. The recorded inventory covers
46. All 48 current provider blobs matched their upstream contents and
Git object IDs. The other file is a libm license. The six sets
of imported K, vectors and raw mutation tables agree with their original
records. The resources generator source also changed. The old and new
generators both produced the same 142,604 bytes. [The resource handoff](LEAD-NOTES.md#resources)
records their digest and the check needed from that group. The group
directory and its stored hashes remain unchanged.

Separate checks passed the six resources replays (147 tests), passes
(7), transfers (25), queue (45), executor (45) and reports (138) on
each arm. These and the independent joined checks do not establish a
successful full run. The aggregate evidence.json remains from the last
successful graph before the merge. The newer group ledger has 42 rows
at rung 3 and 20 at rung 0. One of those 20 is the pacing instrument.

The first attempt at a separate history API used a 19,200-byte local
record array and exceeded the 4,096-byte local limit. The alternative
compiles with a per-slot record loan and a u32 order buffer. That draft
is outside the merge and has no coverage claim.

## One presentation history for pacing and surfaces at afb487de6a

The earlier draft now runs in the joined overlay. The pacing allocator,
the surface callback and the pacing snapshot reader all use the same
[history](shared/gm_history.lsrk). The lead installs the three changes
after both group overlays. K selects the slot, copies exact error bytes,
publishes a GmPresented and calls the surface group's gm_surfaces_log on
the live GmPresentationLog. Reading returns oldest-first indices. Rust
holds the mutex, allocates the requested storage and clones each result
before the lock is released. Each error lives until its slot is reused.
An empty error still has a nonzero slot handle. The ABI never stores a
pointer to a borrowed string. There is no change to either group tree
or to the 50 frozen layouts. This moves one interface from published
to adopted, bringing the total to 17 of 78. Both Rust files remain partial.

### Replay and controls

The pinned 600-element deque produced [nine snapshots](shared/history.tsv)
for 1,205 arrivals, including empty, full, eviction and a second wrap.
The replay checks submission and drawable IDs, time bits, UTF-8 with an
embedded zero, empty errors, invalid cursors and short buffers. Both
tests passed on optimized native, ASan/UBSan, Pilot and wasm32. The
adapter probe compared every row against the deque at eight nonempty
checkpoints. Replacing K with an implementation that stores submission
7 and reads backwards changed both results. Restoring either stock
result in isolation failed the corresponding assertion.

The first scratch build rejected a 19,200-byte local row array against
the 4,096-byte limit. An Arena has no as_mut_slice. The two examples
are in the lane's BLOCKERS.md. A 600-byte arena budget also failed
while pushing 600 rows in the test. The replay now uses arena_new(0).
The initial wasm32 reader retained a detached byte view after arena
growth (`undefined !== 1`). The runner now reads the new buffer.
The adapter probe's usize subtraction initially took a u64 index.
An explicit cast on the bounded index fixed the build.

The first mutation command lost a temporary rustfmt file while copying
the tree (`No such file or directory: .../shared/adapter/.!24202!history.rs`).
The completed sample used a stable scratch copy. All hashes were checked
against the working sources. With two jobs, the focused wasm32 replay
refused all 40 sampled faults from 56 candidates. No fault survived or
timed out. The three-arm fallback was never needed. The input lock and
[raw edits](shared/history-sweep.tsv) cover this new K file.

### Cost on the shared Mac

After one warmup, [nine alternating pairs](oracle/history-baseline.csv)
each repeated Rust once to measure noise. Each process ran 128 histories
with 1,205 arrivals and eight nonempty snapshots apiece. All 27 checksums
were 990077726764069116. The timed loop includes allocation, copying and
consumption of the replies. It excludes locks and the display driver.
Median process peak RSS was 2,146,304 bytes for Rust and 2,211,840 for
the adapter. The elapsed medians were 7.395 and 6.408 ms respectively.
The median paired K minus Rust difference was +1.985 ms, smaller than
the median absolute Rust repeat difference of 4.842 ms. Individual
differences ranged from −32.055 to +37.417 ms. This sample gives no
reliable speed ranking.

### Clean builds and unmodified suites

At the 22:04 Pacific sync, integration still named 31a620780c. A fresh
local clone and empty caches took 35.743 s for `./check.sh build`.
All 298 ABI functions across 46 modules were present once per target.
Both Lean reports approved 942 of 1,568 sites. The clean lead build
at afb487de6a took 33.229 s for 52 modules, 389 functions and 1,525
of 2,324 sites on each target. Native and wasm32 had the same 799
residual sites by count. Both clones stayed clean. The command traces
had no Rust or test invocation. [Build records](oracle/clean-builds.csv)
include the pins, module sizes and digests.

The first joined Metal run failed four targets. The boundaries test
failed as below. Four registration cases, four spike cases and one
surface case failed during shader compilation. The disk filled.

```text
LLVM ERROR: Failed to write: entry0.metallib
error: unable to open output file 'entry0.air': 'No space left on device'
error: unable to open output file 'entry1.air': 'No space left on device'
```

After reclaiming scratch outputs, two unmodified Metal runs each
passed 246 tests, failed one and ignored five. Painter passed 60 and
ignored seven. The failed Metal case in both retries was
`m3_seeded_poll_deadline_that_moves_with_the_clock_never_polls`.

```text
metal/tests/m3_m4.rs:491:5:
14 waits
```

The stock comparator must use a distinct Cargo target. In the first
deadline experiment Cargo returned a fresh executable with the joined
hash and 246 exported gm symbols for both requested paths. Those data
were discarded. In an isolated target, cleaning the Metal package and
rebuilding from the pin gave a distinct binary with zero K symbols.
The joined executable had 246, including gm_history_push. The
[20 alternating pairs](oracle/history-deadline.csv) ran the unmodified
case in isolation. Each binary passed seven times. The joined binary
missed the minimum of 20 waits in 200 ms 13 times. Rust missed it 12
times and once failed the preceding assertion. The collector stopped
on that unexpected assertion and resumed with the original nine trials
retained and the same two binaries.

```text
metal/tests/m3_m4.rs:490:5:
[Reply { submission: SubmissionId(1), generation: 1, body: Committed }]
```

For `nil_required_drawable_objects_refuse_then_real_drawable_commits_on_same_handles`,
the first isolated repeat also failed. In [20 alternating pairs of the
seven-test binary](oracle/history-boundaries.csv), the pinned Rust
binary passed 18 runs and the joined binary passed 17. The former had
zero K symbols, the latter 242. Each of the five failures had the same
test name and reply pair. Both timing issues remain unresolved. No
assertion, timeout or test input changed.

```text
metal/tests/boundaries.rs:380:9:
[Reply { submission: SubmissionId(2), generation: 1, body: Committed }, Reply { submission: SubmissionId(2), generation: 1, body: Presentation(PresentSkipped) }]
```

### Combined check at afb487de6a

In the root check, pacing installed the same joined graph in its own
scratch GPU workspace. The unmodified Metal suite passed 247 tests
with five ignored. Painter passed 60 with seven ignored. Both intermittent
cases passed. Their executables contained gm_history_push. The 36 Metal
test and support files and 27 painter Rust files matched the pin. The
host layer lifecycle passed. The optional window instrument returned
77 with `NOT RUN here: the display is asleep`.

Nine child groups passed 672 tests per arm. The counts were archive
144, validation 29, native 210, pacing 62, surfaces 105, passes 7,
transfers 25, queue 45 and executor 45. The resource group matched
all 79 observations from 15 Rust cases and its SDK fixture. It then
failed the same check as at a0e8fb775b.

```text
resources/oracle/sweeps.py, line 80, in verify
    assert cache[key]==live[key],f"stale mutation {key}"
AssertionError: stale mutation vendor_sha256
Metal group checks failed: resources
```

The driver now continues through the remaining groups and the joined
graph, preserves the nonzero exit and records diagnostics in scratch
under metal_reports/failed-groups.json. The only failed group was
resources. The joined graph passed 50 schema tests, 151 shared tests,
two history tests and one link test per arm. The shared and history
replays passed on wasm32. The joined wasm32 file matched the clean
clone's digest. It passed 17 workgroup products, 85 counter traces
with three short loans and 64 texture traces with 1,024 refusals.

Separate replays passed 138 reports tests and 147 resources tests per
arm. Reports also verified its 29 fixed-vector refusals. The resource
generator produced the same 142,604 bytes documented above. Those
positive replays do not clear the failed cache check. The resource
handoff is updated. No group tree or aggregate evidence was refreshed.
The 22:18 Pacific sync found no newer integration commit.

The first two offline repository checks passed the cap tests and issue
format check, then reported `LLP references and metadata: spawnSync
python3 ETIMEDOUT` and `Gate exceeded its 60-second budget.` The
independent reference check passed. A repeat with Node's compile cache
in scratch passed the unchanged gate in 20.55 seconds, including all
22 cap tests and 2,475 references with zero errors or unchecked links.

## Restoring the combined check after the group handoff

After fetching integration and checking for active group lanes, the
lead took resources in f1b2fa18e0 and pacing in 0846c3ee3f. Only the
two state fields changed in GROUPS.tsv. Seven groups remain open,
three belong to the lead and reports is done. All 62 paths and every
dependency stayed fixed. The 210 entries in LEAD-NOTES.md cover the
waiting group and interface pairs in SEAMS.tsv. The 78 interfaces
include 17 adopted and 61 published. The 49 arena bindings remain
available. No coverage rung changed.

### What changed in the checks

The previous resource failure came from a change to the vendor file
list and a change to the shared generator. Comparing the archived
8e08fdaf01 and current programs gave identical 142,604-byte output
and 111 passing tests per arm for each. All six K import graphs,
the vector files and the original sweep results matched. The new
[resource replay lock](resources/oracle/replay-lock.json) checks the
old record, the full current vendor inventory, the generator and the
emitted replay. The [resource comparison](resources/research.md)
describes the 14 rejected changes and the seven equivalent faults in
the original broad sample. All 48 provider files matched both their
published bytes and the Git blob identifiers in vendor-revisions.tsv.

The [pacing replay](pacing/research.md) now verifies 37 refusals from
the afb487de6a run. The saved failures matched the published counts
and the imported modules, vectors and 90,111-byte replay matched the
earlier run. Nine stale inputs were rejected. The three fast stages
passed 4, 12 and 62 positive tests on wasm32. A future sweep takes
one changed provider at a time. No K or vector changed in this pass
and no mutation sweep was repeated.

### Clean builds

With separate clean local clones and empty compiler caches,
`./check.sh build` completed in 5.451 seconds at integration
31a620780c and 7.736 seconds at lead revision 287b216805. After
publishing both group records at f4be3fadda, a third clean clone took
15.344 seconds. All three runs included eleven groups and invoked
only the K build, checks and export inspection. The
integration graph had 46 modules, 298 required exports and 942 of
1,568 sites approved on each target. The lead graph had 52 modules,
389 required exports and 1,525 of 2,324 sites approved on each
target. The other 799 checks remain at runtime. Each required
function occurred once on each target. The lead wasm32 file matched
the 160,704 bytes recorded at afb487de6a. See the
[clean build measurements](oracle/clean-builds.csv) for the hashes.

### Combined check and pacing controls

The full check at 287b216805 passed in 14 minutes 32 seconds. The
ten child groups passed 819 tests against 6,695 observations on each
of native O3, native ASan and UBSan, and Pilot. Reports added 138
tests per arm. The joined checks added 50 schema tests, 151 shared
tests, two presentation history tests and one link test per arm.
That gives 1,161 tests per arm. All 266 recorded targeted refusals
verified. The shared and history replays also passed on wasm32,
including nine history snapshots. Both the copy and history records
verified 40 refusals in 40 faults. The joined wasm32 checks exercised
17 workgroup products, 85 counter traces including three short loans,
and 64 texture traces with 1,024 invalid requests rejected.

The joined adapter passed 247 Metal tests with five ignored and 60
painter tests with seven ignored. The 36 Metal test and support files
and 27 painter Rust files matched the pin in the root, pacing and
resource workspaces. The 17 stock and mixed report cases agreed on
706 frames, 275 commands, 230,717,184 wire bytes, 29 capability checks
and six clock inputs. The driver checked 43 other cases individually,
26 in archive, 14 in validation and three in native. Pacing rejected
20 binding substitutions. Resources rejected 47 early returns and
47 stock answers. The host layer lifecycle passed. The window
instrument returned 77 because the display was asleep.

The root driver rejected 91 bypasses. The 94 in the previous aggregate
included three controls in the lead's original pacing adapter. The
merged adapter replaced those functions with gm_pacing_start,
gm_pacing_state and gm_link_take. Its binding checks exercise all three.
For a direct comparison I ran the corresponding original tests separately
against the joined workspace. With GM_WORK set to the directory of
libgm_joined.a, include that directory in LIBRARY_PATH as in
[native SDK setup](native/oracle/sdk.py). An initial manual invocation
omitted it and failed before any test ran.

```text
ld: library 'gm_joined' not found
error: could not compile `exact-gpu-metal` (build script) due to 1 previous error
```

Use `cargo test --offline --locked -p exact-gpu-metal --lib` in the
scratch GPU workspace with each filter below. In its metal/src/pacing.rs,
replace only the indicated result for the one trial, then restore it.
The three tests passed together before and after the trials. Each
individual substitution caused exit 101 at the listed assertion in
the unchanged src/pacing_tests.rs.

| Test filter | Result substituted in the Rust adapter | Assertion |
|---|---|---|
| a_link_that_fails_to_start_leaves_the_layer_on_next_drawable | Use 2 for the second gm_pacing_start call with both availability flags | Line 390 received a successful NextDrawable instead of an error |
| without_the_link_class_the_layer_presents_through_next_drawable | Match on 0 in place of the gm_pacing_state result | Line 318 got DisplayLink instead of NextDrawable |
| taking_an_update_resumes_a_paused_link | Use 0 for the gm_link_take action | Line 265 reported `a resumed link delivers` |

These three separate trials do not count toward the 91 in evidence.json.

### Verification at f4be3fadda

The second full run used an archive of f4be3fadda with the newly
published pacing and resource records. It passed in 13 minutes
43 seconds. Each run had its own scratch GPU copies and Cargo
targets, with Metal and painter rebuilt after cleaning those two
packages from the dependency cache. Both checks used the same
pinned compiler and Exact3 source. The stock and joined results,
test counts, bypasses and all ten generated group digests agreed.
Both joined wasm32 files matched the two lead clean builds.

A recursive comparison of the aggregate JSON found exactly two
differences. The published_evidence_sha256 fields for pacing and
resources now refer to the updated records. Each matches both the
respective checked-in file and its isolated regeneration. All ten
published digests matched the checkout. The [aggregate evidence](evidence.json)
is the unedited output of the second run. The 22:41 Pacific sync
found no newer integration changes. The outstanding ownership work
is listed by group in [BLOCKERS.md](BLOCKERS.md) and by external
interface in [NEEDS.md](NEEDS.md).

## Pending display updates at b055591f52

Pacing and surfaces both asked for a shared update that can outlive a
callback. The callback already used GmPacingCell. The executor's binding
slot still stored a Rust Option of Pending, and the direct surface source
stored a Pending between calls. The [joined adapter](oracle/integration.py)
now uses the generated K cell for both. This is a new use of
[gm_pacing_exchange](pacing/gm_pacing_store.lsrk). No K source, test
vector or recorded sweep changed.

The callback, direct handoff and bound frame have independent storage.
The surface and its frame binding refer to the same executor cell.
They take the held value at most once, whichever consumes it first.
The original per-surface Arc lets a binding outlive unbinding. The
return path releases the executor lock before acquiring the link lock.
The link compares the saved serial before accepting the return. The
direct path reads the public clock values from the row it published.
A Rust Pending now transports one transfer. Rust owns the actual
drawable, locks, wake primitive and binding guard. The
[contract](EXPORTS.md#pending-display-updates) explains the tags.

The [binding probe](oracle/binding_probe.rs) uses the real 32 by 32
layer fixture and the same application methods as the overlay. Its
initial test passed. Five separate early returns failed at the intended
assertions. Direct storage failed to retain a row, publication left
the slot empty, a dropped binding or a submitted frame left a live
update, and skipping a locked read lost an occupied tick with no
drawable. Removing the probe and all five edits restored the source
bytes. The combined pacing controls now include the three original
tests for startup, public state and resumption that were previously
run separately. The focused check rejected all six pacing substitutions,
including the scheduled range. The four selected unmodified tests
passed again after restoration.

### Independent result checks

For an additional experiment in scratch I changed one return at a
time after the actual generated binding call. The candidate was the
joined archive. The test executable also ran the original abandoned
handoff and resize callback cases successfully before the trials.
The controls saved the input update and previous cell before exchange.
For each changed result a second run selected the answer those Rust
values would have supplied. This checks that the live probe can
distinguish a changed K result from an adapter that restores the
original Rust answer. No switch from this experiment is installed in
the normal Cargo workspace.

| Call selected in the binding probe | Change to the result | Correct Rust answer |
|---|---|---|
| First restore into the direct source | Toggle the low bit of arrived_bits in the stored row | Input update |
| Second restore into the binding | Toggle the low bit of arrived_bits in the stored row | Input update |
| Second take without a drawable | Toggle the low bit of target_bits on the returned loan | Previous row |
| Second take with a drawable | Toggle the serial before resize return | Previous row |
| Absent drawable extent check | Invert the match | True |

All five changed responses produced exit 101 at the probe assertion.
All five corresponding Rust answers produced exit 0 under the same
intervention. These pairs are separate from the ordinary skip controls.
The normal pacing audit still checks all 20 adapter entries against
stock substitutions. A focused pass covered 1,024 generated cases.
The full pacing check ran one million, passed all 62 tests on each
arm and wasm32 and verified 37 previous fault refusals. Its regenerated
evidence matched the published file byte for byte.

The two adopted interfaces are pacing::Pending and surface::ExecutorSlot.
That leaves 19 adopted, 59 published and none open. The wider binding
and paced-source objects still have Rust owners. No file moved groups
or gained a rung. All 210 handoffs map to a published operation, and
all 48 provider files matched their upstream bytes and Git blob IDs.
See [pacing measurements](pacing/research.md) for nine pairs of 250,000
handoffs. The K slot payload grew from 56 to 72 bytes. The isolated K
loop was slower in seven pairs.

### Joined build

With fresh local clones and empty compiler caches, the integration
revision 31a620780c built in 3.925 seconds and the lead revision
b055591f52 built in 10.202 seconds. No Rust checkout or test run
was needed. The former supplied 46 modules and 298 required exports,
the latter 52 and 389. Both targets defined each required function
exactly once. The lead's 160,704-byte wasm32 artifact again matched
the previous hash. Native and wasm32 each had 1,525 of 2,324 sites
approved by Lean, with 799 checks left at runtime. The integration
revision still had 942 of 1,568 sites approved on each target.

### Full result

The full check of b055591f52 finished in 22 minutes 35 seconds. The
timed build above excludes test and Rust work. The ten child groups
passed 819 tests against 6,695 observations on each arm. Reports passed
138. Schema, shared operations, history and link added 50, 151, two
and one respectively. The total was 1,161 per arm on native O3, native
ASan and UBSan, and Pilot. The driver verified 266 targeted refusals.
The 151 shared and two history tests passed on wasm32 too. The joined
module passed 17 thread products and 85 counter traces, including three
short loans. A separate run of the joined texture probe passed all 64
traces and refused 1,024 invalid requests.

The root, pacing and resource workspaces each passed 247 Metal tests
with five ignored and 60 painter tests with seven ignored. The 36
Metal test and support files and 27 painter Rust files in every copy
matched the pin. The extra binding test was absent after the controls
finished. The production pacing, surface and executor sources matched
in all three copies. The host layer lifecycle passed. The window
instrument returned 77 because the display was asleep. The window
row stays at rung 0. The previous intermittent timing cases passed in
this run. Their earlier failures remain unresolved.

Compared with ca1b22357b, all ten generated and published group
digests, the entire joined result, the 17 report replays and the
43 individually checked group cases agreed. The root now rejects
99 integrated bypasses. The previous 91 remain, five exercise held
updates and three restore the original pacing coverage. The
[aggregate evidence](evidence.json) is the unedited output of this
run. The follow-up benchmark and documentation in 05fbefa2aa do
not change any code used by the combined tests.

## Archive callback decisions at e0d9d73266

The lead took archive in 8f16184cce after checking the integration
directory and the group lanes. Archive and validation both feed resources,
then passes, transfers, queue and executor. The archive callback decisions
already had a public K implementation and did not require a new typed
device loan. All 62 file assignments and the file rungs stayed fixed.

The [archive adapter](archive/oracle/adapter/callbacks.rs) lends a
single possible archive during the open call. It passes distinct
statuses for a returned error and a caught Objective-C exception.
Only gm_open_cached can authorize a hit. On a serialization error,
the host preserves the diagnostic, probes the directory and inspects
the SDK error chain only after a successful probe. gm_serialized
returns success, refusal or save failure. A refusal still requires a
missing backing payload before the host asks gm_archive_io to discard
under lock. The write probe, payload observation, native object,
descriptor collection, staging and registration remain host work.
The two live callback decisions bring adoption to 21 of 78 interfaces.
The other 57 have published K forms.

### What the checks distinguish

Each archive test passed in the joined workspace. Of the 21 isolated
cases, 15 called gm_open_cached and 16 called gm_serialized. One of
the five registration cases reached both. The [case manifest](archive/oracle/cases.json)
now requires all those calls. Three independent early returns at
the production callers failed as follows.

```text
archive_tests.rs:226  assertion failed: d.install_binary_archive(Some(&path)).unwrap()
archive_tests.rs:445  save refused: serialize Metal archive: The file doesn’t exist.
archive_tests.rs:697  POSIX ENOSPC with the payload gone was answered Ok(())
```

The first refuses all opens, including the good file created after
a caught exception. The second makes a genuine payload refusal fail
the save. The third treats a possible write error as a refusal.
The [standalone challenge](archive/oracle/ownership.py) also changes
the K answers in scratch. All twelve adapters followed the altered
answers. Calling the changed binding and then returning the original
answer failed a separate named assertion for each adapter. The existing
shared tests cover the status and flag combinations. The joined wasm32
probe adds 16 cache opens and 16 serializer completions using high-bit
status and token values. The archive check verified its 16 saved
refusals. No production K, vector, vendor or pinned test changed.

Two scratch compilations of the challenge stopped before the trials.
The first added imports without a caller. The second inserted spaces
into a tab-indented module. The corrected challenge calls both imports
using the module's indentation.

```text
link.lsrk: K line 1: [LSR0202] unused import `gm_open_cached` from module `gm_callbacks` (Go/Roc hygiene rule)
link.lsrk: K line 1: [LSR0202] unused import `gm_serialized` from module `gm_callbacks` (Go/Roc hygiene rule)
link.lsrk: K line 12: mixed indentation. Use one tab or two spaces per level throughout the file
```

### Timing and memory

The [callback workload](archive/oracle/measure.py) extracts both
completion paths from the pin and the live overlay. The same Rust
executable supplies synthetic SDK and stage results to both paths.
It compares all 24 combinations of three open statuses and eight save
inputs before timing 240,000 opens and 240,000 saves. Both paths format
the same strings. The joined path calls the generated ABI. No file or
GPU work is timed. Both operations use constant-sized loans and the
host still allocates error strings.

After one warm-up pair, seven [alternating pairs](archive/oracle/callback-baseline.csv)
had medians of 14.871 ms for Rust and 14.896 ms for K. K was slower in
six pairs. The median paired difference was +4.441 ms, with differences
from −19.466 to +8.214 ms. Median peak RSS was 2,146,304 bytes for Rust
and 2,162,688 bytes for K. The [same-path control](archive/oracle/callback-noise.csv)
ran Rust twice per pair and had a 9.527 ms median absolute difference.
The noise exceeds the observed paired difference. This does not establish
parity. Both runs produced checksum 2021560994379120056 in every process.
See the [archive instructions](archive/README.md#timing-and-memory) to repeat them.

### Clean builds

Fresh local clones of integration 31a620780c and lead e0d9d73266
passed `./check.sh build` in 13.935 and 12.341 seconds respectively.
Each had an empty build directory and compiler cache with no Rust tree
in the environment. The integration graph had 46 modules and 298
required exports. The lead graph had 52 modules and 389. Every required
export was present once on each target. Lean approved 942 of 1,568
sites on integration and 1,525 of 2,324 on the lead per target.
The remaining sites keep their runtime checks. The lead wasm32 module
matched the prior release byte for byte. The build commands ran no
tests and no Rust compilation.

### Combined run at e0d9d73266

The driver ran from a fresh archive of this commit between 23:49:43
and 00:06:55 Pacific on December 15–16, 2026. It used isolated targets
with dependency artifacts only. The full check took 17 minutes 12 seconds.
The 20-minute fleet limit applies to the separate clean build.

All ten group checks passed. Their 819 tests and the 138 reports tests
total 957. The joined graph added 50 schema, 151 shared, two history
and one link test. All 1,161 passed on optimized native, ASan and UBSan,
and Pilot. The run verified 266 saved targeted refusals. The 153 shared
and history tests also passed on wasm32, along with 17 workgroup products,
16 archive opens, 16 save decisions and 85 counter traces including three
short loans. A separate check of this wasm32 module passed all 64 texture
traces and rejected 1,024 invalid loans.

Each of the pacing, resources and root workspaces passed 247 Metal and
60 painter tests, with five and seven ignored respectively. In all three,
36 Metal test and support files and all 27 painter Rust files matched
the pin. The same unmodified archive tests ran at the same Rust paths.
All 17 report replays matched across 706 frames, 275 commands, 230,717,184
wire bytes, 29 capability observations and six clock inputs. The 43
isolated group cases retained every previously observed call. The run
rejected all 99 previous bypasses plus the three new archive bypasses.

The [aggregate evidence](evidence.json) is the output of that run.
Its archive group digest matches [the published file](archive/evidence.json).
The fresh pacing and resources reports add only the two counts for
the new parent wasm32 probes to their respective published results.
The driver records the two digests separately. Their own tests and
published group files are unchanged. The later benchmark and notes
commit fa0f9cb417 leaves the default build and test behavior unchanged.

The host layer lifecycle passed. The separate ignored window instrument
reported the following and exited 77.

```text
NOT RUN here: the display is asleep; a window shows nothing there; fix: run in the console session with its display awake
```

The stock and adapter timing failures recorded earlier remain unresolved.
The deadline and drawable assertions passed in this run. The offline
repository gate passed all 22 cap tests and issue formatting. It verified
2,475 references in 337 LLP documents with zero errors or unchecked links.

## Registered shader lookup at ed0ceefad8

Validation feeds resources, passes, transfers, queue and executor.
The lead took the open group in 62a953493d after checking the merged
directory, outstanding requests and active lanes. The 62 path assignments
are unchanged. The [interface inventory](SEAMS.tsv) now has 22 adopted
and 56 published entries. All 210 group handoffs still name a provider.

The pinned device uses a BTreeMap range for registration reflection
and either a range or an exact lookup when creating Checks. Both paths
now use [the same adapter](validation/oracle/adapter/variant.rs).
gm_library_key writes the shader and layout digest into a 64-byte key.
gm_variant_find returns the first accepted row or the occupied count.
The caller advances to the next 64 rows only on a miss. With sorted
input this yields the first global match. An exact lookup cannot silently
choose another layout. The host loans references from the same iteration
as the keys and indexes only the populated prefix. Replacing a registration
cannot leave an ordinal or a second copy of its payload behind.

This replaces the lookup decision. Rust still owns catalogue order,
registration, verification, native loading and retention, the validation
transaction, binding reflection and caches. The public Libraries map
remains a separate published interface. A persistent index would have
to commit and retire alongside the actual variants. See the [remaining
device and manifest loans](NEEDS.md). No file advances a rung.

### Comparison and failure behavior

The [group check](validation/check.sh) extracted the original closure
and ShaderKey declaration from the pin. A scratch K build with Lean and
the actual Rust adapter agreed on all 3,158 queries. The [comparison
driver](validation/oracle/variants.rs) checks pointer identity for hits.
It inserts in reverse order, varies the catalogue size from zero to
193, spans windows with 67 layouts per shader and checks replacement,
removal, unknown shaders and an exact miss within a known shader range.
All 29 validation tests passed against 284 observations on optimized
native, sanitizer and Pilot. All 15 saved validation refusals verified.

In a second scratch build the [ownership check](validation/oracle/ownership.py)
changed K replies and restored one Rust answer per control. All 13
substitutions failed their specific assertions, including key assembly,
first match and exact match. The unchanged K and fixed vector inputs
required no new sweep. An initial scratch command selected the archive
harness from the wrong directory. It failed before invoking validation.

```text
FileNotFoundError: [Errno 2] No such file or directory: '.../standalone/trial/gm_archive.lsrk'
```

Running the harness from validation fixed the invocation. The first
no-layout bypass also intercepted registration. Moving that bypass
into the Checks closure gave two distinct failures in the same unchanged
test. The three bypasses now fail at these registration.rs assertions.

| Line | Bypassed lookup | Observed failure |
|---|---|---|
| 245 | First registered reflection | unwrap_err received Ok, accepting a conflicting batch |
| 264 | Preflight without a layout | The previously registered shader failed to commit |
| 308 | Exact render layout | Missing Metal variant displaced the expected baked shader binding refusal |

A separate control used the unchanged compute_parity test
`metal_vs_wgpu_integer_compute_indirect_dispatch_and_read_buffer_parity`.
The original overlay passed. Returning None immediately after the K
call for every exact query caused two forced misses. The test still
passed through the explicit fallback in validate.rs. Removing just
`.or_else(|| (self.variants)(key, None))` in that disposable copy
failed at compute_parity.rs line 76 with command 9 and the reason
`missing Metal compute variant`. The source was restored after the
trial. These checks are separate from the aggregate bypass count.

### Lookup and registration costs at be8fc99077

[Reproduction commands](validation/README.md#reproduce-the-lookup-baseline)
use the native joined release library. Each benchmark discards its first
pair, then alternates the starting arm of seven pairs. Each process
produces one sample. Times below are medians, with paired differences
computed before taking their median. The observed minimum and maximum
show the spread on this shared machine.

The [lookup run](validation/oracle/variant-baseline.csv) executes 4,000
rounds of six queries against 129 records. Both arms return checksum
17390292123342680800. Rust took 0.610 ms and K with the adapter took
30.644 ms. All seven pairs regressed. The median paired cost was
30.039 ms, ranging from 29.389 to 31.065 ms. The [Rust noise run](validation/oracle/variant-noise.csv)
ranged from −0.520 to +0.285 ms. Median peak RSS was 2,064,384 bytes
for Rust and 2,048,000 for K. The process figures include startup.
The loan uses 4,096 bytes of keys and 64 optional references, 512 bytes
on this machine, without growing a heap buffer. The adapter rebuilds
and scans sorted windows for each query. Rust searches an existing
tree. This comparison includes key assembly and ABI calls. It cannot
attribute the loss to the compiler alone.

The [registration run](validation/oracle/registration-baseline.csv)
uses the same five unchanged tests in stock and joined release builds.
All 32 suite processes passed, including warm-ups and controls.
Timing includes process launch, shader baking, archive work, Metal
calls and cleanup. Stock took 1,111.313 ms and the joined adapter took
1,090.167 ms. The median paired difference was −7.864 ms, with a range
of −129.523 to +29.489 ms. Three pairs were slower with K. Repeating
the same stock executable gave differences from −152.270 to +137.552 ms.
Median peak RSS was 45,187,072 bytes for stock and 45,072,384 for the
joined path. These samples cannot establish end-to-end parity or a win.
The pinned and shipping Rust implementations are unchanged.

### Clean builds and wasm32

Clean local clones at integration 31a620780c and lead ed0ceefad8 ran
`./check.sh build` in 5.296 and 6.531 seconds respectively. The two
targets each defined the required ABI exactly once per function.
Integration exposed 298 functions from 46 modules with Lean approving
942 of 1,568 sites. The [lead build](oracle/clean-builds.csv) exposed
389 from 52 modules with 1,525 of 2,324 sites approved per target.
The other 799 sites retained checks. Neither build ran Cargo or tests.

The lead wasm32 artifact matched the prior archive release byte for byte.
The separate [lookup probe](validation/oracle/variants.mjs) constructed
64 keys, checked 8,450 queries over every occupied window size and
rejected 4,221 short or malformed loans. Short key destinations kept
their sentinel bytes. It also confirmed that lookups preserved all keys.

### Combined verification on December 16

The default check ran from an archive of ed0ceefad8 between 00:20:34
and 00:33:00 Pacific, taking 12 minutes 26 seconds. It used separate
Cargo targets seeded with dependencies only. All 957 group tests and
204 joined tests passed on each of optimized native, ASan and UBSan,
and Pilot. The 153 shared and history tests passed on wasm32. The
joined probes covered 17 workgroup products, 16 cache opens, 16 save
decisions and 85 counter traces including three short loans. The
separate texture probe checked 64 traces and rejected 1,024 invalid
loans. Both the clean build and the full build passed the additional
variant probe.

Pacing, resources and the root each passed 247 Metal and 60 painter
tests, with five and seven ignored. The same 36 Metal test and support
files and 27 painter Rust files matched the pin in each workspace.
The generated lib.rs and validate.rs adapters also matched the
independently tested versions in all three copies. All 17 report
replays agreed on 706 frames, 275 commands, 230,717,184 wire bytes,
29 capability checks and six tick inputs. All 43 isolated cases
retained their prior calls. Twenty-four now require gm_variant_find
and 23 also require gm_library_key. The 105 rejected bypasses include
all 102 previous controls and the three registration assertions above.

The [aggregate evidence](evidence.json) is the unedited driver output.
All published group hashes match the checkout. The freshly generated
group records match the previous archive run except for validation,
which adds the three controls and 3,158 comparisons. The updated
[validation report](validation/evidence.json) also reproduced byte for
byte after adding the optional benchmarks. Pacing and resources each
differ from their published records only by the two parent archive
probe counts. The remaining open groups keep their own published
records. The root runs the joint integration once, so the nested
surface check omits the separate standalone window run.

The 266 verified targeted refusals exclude historical mutation samples.
In particular, the surface_slots and surface_actions samples reported
`different inputs or compiler, run a new sweep`. Recomputing their
fingerprints at c62e1d8d8c reproduced both saved digests. Of their
inputs only resources/gm_resources.lsrk changed, from SHA-256 prefix
229889ae914b to 4453ed320d3e. Both skips were present before this
lookup change. The surface group separately passed 105 tests per arm
and verified 44 targeted refusals. See [the surface handoff](LEAD-NOTES.md#surfaces).

The host layer lifecycle passed. The optional window instrument exited
77 with `the display is asleep`. The earlier intermittent assertions
at m3_m4.rs line 491 and boundaries.rs line 380 did not recur. Their
causes remain unresolved.

The 00:30:56 sync found integration unchanged at 31a620780c, compiler
Update 7 and the same three answered requests. No other Metal group
lane was present. Fresh clones of integration and cd990777b5 passed
the build in 4.188 and 5.185 seconds. The latter produced the same
wasm32 bytes as the combined check. The offline repository gate passed
all 22 cap tests and issue formatting, and checked 2,475 references in
337 LLP documents with zero errors or unchecked links.

## Integration repair and pass lengths on December 16

The lead had taken pacing and resources before the conflict, in
0846c3ee3f and f1b2fa18e0 respectively. Merge 1274e566b9 has parents
e2088ad7e5 and 2eb275736a. Eight files conflicted. The six pacing and
four resource coverage rows retain both parents' K paths and at least
the stronger rung. The two research histories were preserved. The
pacing control now checks the exact saved edits against the staged
sources including the new slot profile and pause behavior. The parent
clears stale resource results and reads the independent audit from
the target directory. It validates the compiler and Exact3 pins before
recording either report. Both JSON files in the merge were taken from
2eb275736a and then regenerated in scratch. Commit 06b93eb2a6 contains
the unchanged outputs of both group checks.

The lead took passes in f624712953. See [the pass study](passes/research.md)
for the two real readback controls, a missed compute omission, the
independent binding probe and the timings. The isolated K path costs
16.7% more elapsed time at the median, with equal median process peak
RSS. The difference across the four full compute tests was smaller
than the difference between two runs of stock Rust.

Fresh clones of integration and the merged lead built native and wasm32
artifacts with Lean in 4.288 and 4.829 seconds respectively. Neither
build ran Rust or tests. The lead exports 393 ABI functions across 52
modules. Lean approved 1,561 of 2,336 sites on each target. The wasm32
artifact matched all 64 stage visits and refused 37 invalid calls.
The earlier thread, archive, timestamp, texture and variant probes
also passed. The 48 imported blobs and 210 handoff entries matched
the provider sources and the shared inventory.

### First merged run at 1274e566b9

The two checks started before the last steering request ended without
final reports. They supplied no pass counts. A fresh default check
ran between 00:51:32 and 01:03:15 Pacific from an archive of the merge.
It used isolated Cargo targets seeded with dependencies only. All
971 group tests and 204 joined tests passed on each of optimized native,
ASan with UBSan and Pilot. The 151 shared and two history tests passed
on wasm32. The group results include 273 verified targeted refusals.
The two historical surface samples for slots and actions again reported
changed inputs. They are excluded. Pacing's one equivalent survivor is
the comparison at precisely 5,000,000 ns.

The pacing, resource and combined suites each passed 247 Metal and
60 painter tests, with five and seven ignored. All 36 Metal test and
support files and all 27 painter Rust files matched the pin in each
workspace. The separate window run completed host layer lifecycle and
returned 77 because the display was asleep. The pacing test's rung 3
comes from the earlier live run at 2eb275736a. See the [pacing study](pacing/research.md)
for the earlier thread count variability and the isolated stock run.

All 17 unit replays matched the previous result on 706 frames, 275
commands, 230,717,184 wire bytes, 29 capability checks and six tick
inputs. The 43 previous cases and 31 newly traced parity cases all
ran individually. A comparison assuming unchanged direct call names
first flagged gm_resources_stage in an archive test. In 22 cases
gm_resources_admit now calls that K function internally. The registry
also exposes gm_resources_width in 26 of the previous cases. Two
previous cases gained gm_passes_sizes. The independent checks kept
all 105 earlier bypass controls and caught both new four-byte
substitutions. No production assertion or test threshold changed.

### Repeat check against the published group records

The [aggregate report](evidence.json) is the untouched output of the
second default check, starting from 78f9211e7b at 00:58:07 Pacific
and finishing at 01:09:33. All ten published group digests match the
checkout. All ten fresh digests match the separate scratch outputs.
Nine group reports reproduced byte for byte across runs. The only
difference in the pacing record was the rebuilt window executable's
digest. Its linked profile symbol and unavailable display status agreed.
The published reports for surfaces, transfers, queue and executor stay
with their writers. The parent records their current results separately.

The two runs agree on coverage, joined graph, all three rungs of test
results, calls and bypasses. Both wasm32 binaries match the clean build.
The 36 Metal test and support files and the 27 painter files matched
the pin in both sets of three workspaces. The repository gate passed
22 budget tests and issue formatting, with 2,549 references checked in
337 LLP documents, zero errors and zero unchecked links.
