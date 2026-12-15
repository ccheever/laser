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

The default check runs targeted substitutions and requires failing K
tests plus separate negative controls in the original Rust suite. For
the broader audit, run this from the crate directory for each source
stem in reports/join.txt. Set GM_FOCUS to the stem without its suffix.
The unchanged copy must pass before mutations begin. Use scratch space
for TMPDIR and a separate Cargo output path per concurrent sweep.

```sh
export GM_FOCUS=memory
kmutate "reports/$GM_FOCUS.lsrk" --root . --max 1000 --timeout 25 \
  --run './check.sh replay' --out "$CARGO_TARGET_DIR/km-$GM_FOCUS.tsv"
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
