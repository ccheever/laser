# Core cost port observations

The first slice uses the unmodified grid module at its original binary64
width. Fractional units necessarily fit a signed 64-bit truncation.
Adjacent integers give exact dyadic bounds, so this needs no floor,
ceil or fract library calls. Signed zero, NaN and infinities matter.
Fourteen initial three-arm tests passed and the inverted integral guard failed.
No heap is needed for classification. Whole-scene comparison and the
Rust call boundary have separate costs. Shipping Rust remains in place.

## Sources and baseline

Snapshot 007 supplies strict UTF-8 validation, search and decimal support.
engine/cost supplies its byte writers and law. The modules list joins
unmodified files because ec_put and ec_uint are private. Each source step
validates before writing. Press replaces the first occurrence, all other
modes require exactly one. The harness includes the pinned source unchanged.
Two grid mutations survived until a zero core against NaN and a saturated
integer against infinity exercised the finite guard. baseline.txt records
process peaks (including startup) and raw timings for the final grid
corpus of 166 cases. Both loops allocate only the common
input array before timing. Timings include the generated ABI on the K side.

## Drivers and judgment

The host adapter forwards the ordered effect requests to the real generic
Engine, including consecutive and repeated turns. K selects the work and
bracket sequence. Host closures still bracket composite operations, collect
sample state, project typed scene sides and format diagnostics. These are
partial ports. Cargo's cache can reuse one workspace's library for another
one with the same name and older sources. The adapter now has a distinct
feature and the oracle uses a separate Cargo unit. Discard earlier results
from before this separation.

The observer builds a second copy of tests/judge.rs as an example to
intercept both judge callbacks, keeping the real crate unchanged. Its
27 distinct four-size groups give ordered bracket errors. Pilot compares
the error class, size, attempt and exact refusal text. The native observer compares text
and duplicates, including floating ratios. With tracing enabled each
series produces two additional five-word records. They carry the four
readings even on success. This restored the per-bracket printout, which
was missing from the first adapter. All 5,197 lines matched. The
bulk bound specializes the Rust power of twelve to exponent one because
each adjacent ratio is exactly ten. The check compares all three pairs
with libm 0.2.16. Both log10 and powf also agreed exactly on Linux. The Rust Notes match
runs against a recorder as well as both actual engines. The recorder
checks order and payload selection. The engine run checks lines, URLs
and frame verdicts. Pilot checks body fingerprints through ten rows,
native replay extends to ten thousand. Hash collisions remain possible.

## Frames, build products and platform

K keeps a raw-ID table across frames. It rehashes the existing history
only on geometric growth and visits just the current items on steady
frames. The 8,192-frame limit probe revisits every ID after inserting
4,096 of them. The lookup table grows 14 times. A separate K index
checks traversal before adding ordinals. Side projection and hit checks
query the retained table directly. Rust allocates its backing vectors
and formats typed Debug values. K rewrites embedded
references, mergesorts UTF-8 lines by index, finds differences, selects
the first worst coordinate and supplies the seven points per axis. K
accumulates absolute origins from raw child ranges and parent indices.
The host still queries both snapshots and projects typed sides. A separate
Linux probe removes the macOS guard from a copy of the two comparison
tests to exercise both branches. The original files stay untouched.

The driver selects a raw take/apply/ack sequence for phase memory
observations. Creating a Sample and cloning frames there would add an
unrelated peak. A K transition also distinguishes unsupported instruction
extraction from unmetered phases. The real process counter and the
LayoutDriver future stay in the host. A launch with the baseline argument
exercises the immediate return only. Host executable layout, launch
instructions and the release size policy are unmeasured.

K emits 44 ordered build requests for all eight products by stem, source
and transformation. The oracle compiles the original build body against
recording file and dependency calls. A separate recorder captures 63
normal and faulted example runs plus 12 launch paths. The actual runs
use the real compiler products. The host binds the const generic types
using stems and layout tags obtained from K. Each example requests
decoding, construction, open and acknowledgement at run time. The Notes
option parser defaults a missing variable to three and refuses a present
invalid number. A million generated options use Rust usize parsing as the
reference. Real launch process accounting still needs the target host.

The real Contract compiler, path resolver, plan codec and link emitter
remain dependencies in the harness. K does not implement a replacement
plan compiler. At the merge the core-link K port supplied some layout, mask
and data helpers. No corresponding callable emit, DYNAMIC admission, Plan::decode of
these assets, CoreEngine product factory or Snapshot::hit is used from K.
These opaque operations are requested from stock dependencies. In
particular, lib.rs retains decode, admission, compile_path, public Rust
const selection and host construction. All such rows stay partial.

## Failure evidence

The ignored table suite fails on both paths at the pin. The Notes
one-row reply runs 810, 8,010 and 80,010 bindings at 100, 1,000 and
10,000 rows. It compares 60 through 60,000 keys instead of four.
The other failure precedes the crate call. The test seeks the row loop
without the colon in the checked-in Rows fixture. The command keeps this
failure, compares the emitted counter lines, and returns nonzero. No
counter bound, fixture or test in the reference was changed.

## Workloads and memory

The paired grid run in baseline.txt alternates process order and uses
10,000 passes over the same 166 binary64 pairs. The checksum was 1,810,000
for each run. The two median times were 36.25 ms for Rust and 33.57 ms
for K. Both processes reported 12,288 KiB maximum RSS. Process peaks
include launch overhead and may include the parent process high water
mark. Ten pairs on a shared machine with no separate noise control cannot
establish a performance win. This workload excludes plan, scene and
allocation costs. The Rust benchmark calls the pinned module directly
and the K benchmark links the generated ABI into the same Rust program.

The unmodified release allocator test reads five phases at 10, 1,000
and 10,000 notes. All 15 live readings matched. Growth after typing was
8,232 bytes per note for both. List-reply peak growth per note was
9,223 bytes for the Rust build and 9,219 for the adapter. Absolute peaks
differed at two marks, both list replies. The adapter required 15,282
more bytes at 1,000 rows and 44,238 fewer at 10,000. These differences
equal the excess of the adapter's 48 * (n + 1) + 2 byte reply storage
over 32,768 and 524,288 bytes respectively. Truncating a Vec leaves
its capacity live through the delivery. This measures a mixed engine
and adapter path with the pinned Rust allocator.

## Local helpers and evidence limits

Base snapshot 007 supplies the map, numeric and UTF-8 helpers in
vendor/base. The byte and law helpers are from engine/cost. The
viewport is from engine/api alongside its original model and types.
No shared type was redefined. The local cc_member and cc_kinds build the
phase object in sorted key order and cc_body writes the Rows array.
cc_kind_field supplies each present key to the adapter, which constructs
the public serde_json Value from K field names and amounts without a
Rust parser or serde derive. The K library has no serde dependency. The preorder index,
merge sort over string ranges, first difference, counter field scanner
and source replacement are local. They use borrowed storage. The
adapter owns vectors and the original engine capability slots. A K cycle request controls whether Notes reuses its engine. The
Rows reply cycle includes its final read even for zero repetitions.
The K entry points assume slice sizes and indices representable as u32.
Malformed source anchors give a refusal. The exact Rust panic text
is not part of the K status and is not compared.

Full K replay includes 64 Rust phase objects, one for each presence
mask, and bounded, sorted, refusal and short-buffer probes. The native
generated corpus compares eight million source inputs including errors
against the source module. A further million generated text inputs
test the counter, renumbering, ordering, difference and held suffix
helpers against computed expectations. A further three million probes
cover phase names, launch arguments and schedule names. The schedule
expectations use the committed trace harvested from Rust. Those composite probes are
separate from crate differential results. The 48 native schedules
compare lines, URLs and frame verdicts. The recorder supplies the
16 independent expected action sequences. Neither the engine nor
host scheduling of callbacks runs under Pilot or Wasm.

An early cheapest-sample test had its minimum in the first eligible
slot. A seeded always-false improvement condition survived. The replay
now also requires a later slot to win. Other additions distinguish Rows work from Notes input, delimit
window visibility at a collapsed target, exercise an insertion beyond
the tail and check the last byte of a formatted refusal. A phase mutant
exposed an unbounded collision loop. The replacement probes at most one
table. See mutation-survivors.tsv for equivalent substitutions. The
check samples up to forty changes in each complete implementation file
and eight in each remaining module. The mutation runner joins an
implementation with the transitive callees of its matching tests,
including generated replays of the committed vectors.
The runtime bypass must change the vector output or fail that example.
A separate fault must fail the suite and each executable with the
injected error. The build driver and source rewrites have their own
negative controls. A malformed build cannot satisfy those checks.

The Linux probes run the peak test's child operations and exercise
press, reply, tail insert, move and typing for two turns at 10,000.
A separate copy of the deciding tests exercises the full timed holds.
The counter-free deciding and product checks in those copies exercise
their own helper logic. The macOS launch, linker and peak policy and
the deciding and law readings are unavailable. Test files with such
gaps remain partial. There is no dependent manifest for
rung 3. No shipping implementation was changed.

## Audit procedure

The main Cargo run uses unchanged test files and default case selection
under debug assertions. Separate invocations include the ignored counted
and table cases and the release-only heap test. For counted cases
--show-output retains the individual work arrays even on success.
The native reference and adapter must produce identical COUNTED, TABLE
and LAW records. The test process exit codes are recorded separately.
A match to a failing oracle is still a failure. The supplemental Linux probes remove the macOS guards only in
separate copies. Their counts are subtracted from the ordinary suite.

The scripts trim workspace membership in scratch and use the pinned lock
subset from engine/cost. The wrapper strips debug information for the
package under test to keep the duplicate builds within the local disk.
Generated and pinned Rust bodies left in the staged crate are excluded
from implementation counts. In particular these builds do not supply a
release-size comparison of linked products. The source ledger counts
files at their highest evidenced rung, even for partial rows. Seventeen
files reach differential evidence, including twelve complete rows, one
entry adapter, two partial implementations and two replayed test files.
Five source files remain partial. The integration gaps are isolated in
repro/ and quantified in the lane BLOCKERS.md.

## Compiler audit

On 9d7587d8 the native and Wasm joins reject duplicate declarations before
lowering. The compiled library checks calls against the full join. Dynamic
byte comparisons use bounds derived from the suffix or validated line
ranges. Replay includes distinct same-length needles and non-ASCII text.
The mixed f32 test exercises binary32 rounding. There is no Slice[i64]
in the implementation. The largest joined tests also ran under Node.
Update 4 also accepts hyphens in file stems. In the adapter, public generic engine handles and
borrowed driver futures remain the main source of friction. Requests
allow closed operations to be selected by K but the host must retain
their typed objects, perform observer calls, and resolve capability loans.

## Audit follow-up

The compiler update preserved the source and option refusals. The
base copy for that run was snapshot 006, including its unchanged public radix API.
The new helpers for link selection do not supply a plan emitter or
admission check. K selects the final positioned scroll in the turn
journal, keeps the worst accepted frame class, requests each scene
comparison and formats the first frame failure. The Rust adapter still
projects event payloads, owns the applied snapshots and formats their
scene-specific diagnostics.

A collision test initially checked only the number of unique node IDs.
A mutant stored a duplicate in the second slot and lost the colliding
ID, keeping the count unchanged. The test now checks the exact two
occupants across wraparound. Another case exercises a root filling its
stack and ordinal history exactly. The empty root list with a live item
must fail before popping the stack.


## Independent audit rerun

The earlier audit used compiler update 4. In a separate comparison the
pre-update join went from 968 of 1,421 approved sites to 969 on this
compiler. The audit join approved 972 of 1,426. Changing only the two
debug additions for width and instruction capture to wrapping in a
scratch copy removed two residual checks and left 972 approvals. The
checked paths stay in the library because debug overflow must fail.
The native limit probe exercises their traps and release results.

See AUDIT-RESPONSE.md for the six seeded changes, longer public reading
slices, Unicode whitespace, release arithmetic and retained map. The
first maximum insertion test exposed two unbounded mutation runs. A
short output now bounds iteration even with a faulty per-row stop.

A separate release observer uses the subject match arms from tests/laws.rs
and the plan reader from tests/product.rs. It compares all three product
plan files byte for byte and records phase names, publication sizes,
revision and frame counts, reads and writes, texts and URLs. The
observer includes the current-engine control leg, window exchange,
both layout drivers and the dirty-root seed. There is one sample per
functional cell. Notes run_with requires the hardware counter. On Linux
each invocation runs in its own child and has to fail with the original
macOS counter diagnostic. Refusals are counted separately from samples.
This cannot establish the calibrated or layout growth laws.

At all four sizes the new comparison caught the same Notes layout
discrepancy. The Rust notes_reply driver delivers the body and leaves
Sample.body_bytes at zero. The adapter reused the charged Rows command
and reported 264, 2,786, 29,788 and 317,790 bytes. A separate K request
now prepares the uncharged reply without changing the observation or
delivery sequence. The request trace failed on the old command on all
three arms. The audit runner reintroduces that command as a regression
test. The release comparison checks the recorded sample fields independently.

## Compiler update 7

The previous implementation passed all 193 replays on 3214567e. The
first invocation of the vendor check stopped at the snapshot marker.
All five base modules were already byte-identical to 007. The baseline
was measured on a separate archive with the marker refreshed and the
previous mutation results carried forward. The same 1,426 sites now
have 980 approvals, up from 972. Both original ignored table failures
are recorded separately from K compilation and replay.

All shared records are declared in requests.lsrk. The import check
combines the pre-existing private vendor helpers on the application
side and compiles that application against the actual requests module.
The native, Pilot and Wasm runs use the declaration-order join so the
same private helper implementations serve every entry. The compiler
emits the Rust layouts and checks the field offsets. No handwritten
struct mirror or Rust cache of phase names is needed.

* Drive writes a bounded command stream and lends the typed request
  rows to cc_route. The argument writer emits label, method, path and
  payload offsets. K selects measured and unmeasured variants and
  optional frame retention before the host enters a bracket.
  cc_advance records the previous take, charges the sample, chooses
  the next effect and formats its label. An overflow still publishes
  earlier successful fields in the Rust order. Rust executes Engine
  methods and open observers and retains the public Sample.
* Notes keeps a packed label buffer in release order. Removing a
  capability moves the last opaque handle into its former slot.
  cc_release shifts the labels and fixes the surviving slot index.
  The duplicate reply path leaves both stores intact. The original
  rebuilding of a label list on every search is gone. The K writer
  formats log lines from host Debug and Display fragments. Rust still
  converts malformed response text with from_utf8_lossy.
* Calibration stores CCCapture in the thread-local cell. CCRoot retains
  the slot, generation and original constraints across flushes. The
  driver asks K for the widened width without changing the saved
  width. The real poll and LayoutDelta emission are scoped Rust calls.
  The empty capture is a portable differential. Linux cannot establish
  a nonzero retired-instruction reading.
* Classes restores the item index after the destructive traversal
  check. K writes the roots, children and side lines and supplies the
  49 probe coordinates in order, then finds the first mismatch.
  Rust invokes Snapshot.hit, supplies typed side Debug output and
  formats the final scene-specific diagnostic.
* The library uses CCCount offsets and writes fully qualified names
  into the caller's byte loan. cc_missing handles the shape of the
  result from DYNAMIC.admit. Its coverage excludes the actual admission
  decision and Plan decoder, which remain in the dependency.
* Launch uses CCLaunch to select Hello, issue the measurement request,
  prepare the printed bytes and retain the handle. The recorded
  executable comparison invokes both mains with the same clock and
  drop observer. The live example runs in baseline mode on Linux.

The coverage file uses rung 2 for the portable portions of calibration,
classes and lib. The reference observations in oracle/facts.tsv cover
the empty thread-local capture, binary32 coordinate pairs and the
three work counter groups before and after the Rows press. Each is
regenerated with the stock crate and with the staged adapter. These
observations are separate from physical footprint and instruction
measurements. The generated float corpus uses exact result bits,
including NaNs on this host. The arithmetic comparisons use Rust
expressions for the projected fields and the original grid source.

The mutation driver hashes each source and its focused replay including
the transitive calls. A change to a vector or shared helper can update
the sweep of a caller whose own source is unchanged. The retained
entries identify their original compiler. New controls also disable
individual calls for the typed storage and launch paths. Evidence
records the controls that actually ran.

The handoff run on 3214567e approved 1,206 of 1,682 sites. All 226
replays passed on the three compiler arms and Wasm. Each Cargo workspace
passed 25 original tests and ten supplemental cases. The release heap
runs agreed on all 15 live readings. The adapter's list-reply peak was
15,282 bytes higher at 1,000 rows and 44,238 bytes lower at 10,000 rows.
All 27 bypass checks rejected the intended faults. The check still
exits 1 for the two table failures in each workspace. The exact law
and fixture diagnostics are in evidence.json.

## Round 3

The reviewer found one observable difference on the complete rows.
A label spelled `take ` contributes to input. With the reviewer's
other charges, work overflows while the individual kinds still fit.
An earlier layout assertion must win. The pre-fix comparison of the
reported phases produced the wrong panic text at case zero. K now
accumulates by kind before asserting layout and attempt count, then
computes total work in input order. A checked overflow within a kind
still wins over the layout assertion. No checked arithmetic is required
to detect a bad layout or a wrong number of changes.

The Rust compiler can override the default overflow behavior independently
of debug assertions. The wrapper recognizes both split and attached
codegen flags, with the last explicit setting winning. The focused
comparison builds both settings with and without debug assertions.
The normal Cargo runs test the unmodified public API. The generated
comparison uses the original phase classifier and pre-JSON map in the
reference and the actual adapter fragment in the candidate. A caught
panic is compared by message, including the left and right counts.

A K slice has a 32-bit length. The source adapter supplies consecutive
windows of at most one MiB. K retains enough bytes to cover a split
anchor and distinguishes a first-only edit from an exactly-once edit.
The next offset comes from K and can advance past the retained suffix
when it contains the end of a match. Slices may split UTF-8 code points
because the public input is already a str and every anchor is ASCII.
Generated windows of 64 to 95 bytes exercise this on all eight modes.
Whole byte inputs still reject malformed UTF-8. Numeric options can
carry a sign and value between calls. The list writer starts from a
64-bit row offset and emits at most 16,384 rows per loan. The adapter
tests cross two loan boundaries. No four-GiB allocation was made.

For row names and descriptions K expands positions from a four-row
template. That size gives four distinct values for head, middle,
last and append. K uses full-width counts when choosing a position,
including the checked subtraction at zero and wrapping addition at
usize::MAX. The original matrix and names are compared on both
sides of the u32 range in each Cargo profile.

The new CCSettlement record keeps the revision count and next action
through callbacks. K requests the last frame even if acknowledgement
fails, stops at 64 takes and then collects work, cancellations and URL.
The Notes sweep accepted changes to the scene-refusal prefix, the type
prefix and the missing-node suffix. The fixed replay now checks every
line tag directly, including both press and type with and without a node.

The checkout still lists cl_DYNAMIC and cl_admit as planned in
engine/core-link. A Plan and its selected links have no shared admission
operation for the K host. An open Engine still supplies the capability,
scene projection, layout future and observation callbacks. The K
records can store the numeric progress of these operations. They cannot
retain an arbitrary borrowed Rust engine or invoke its associated types.
The host-specific tests still require macOS, and no package depends on
exact-core-cost at this pin.

### Costs and mutation coverage

The twenty current sweeps sampled 480 faults, with 470 rejected and
ten surviving equivalent changes. Each survivor has a location and
reason in mutation-survivors.tsv. The independent replays also reject
A1 through A8 and all seven earlier changes in audit.py. The new
vendor closure and harness changed the replay key for all twenty
files. In a separate cache check, changing only the compiler pin or
any one of the recorded laser, kmutate, mutation driver, parity driver
or API viewport hashes changed the judge key.

The updated grid baseline runs 1,660,000 calls ten times per arm.
Median elapsed times were 24.95 ms for Rust and 20.33 ms for K.
Both median high-water marks were 12,416 KiB. Each pair returned
the same checksum. This machine is shared and the measurements
include contention. The numbers are a comparison point for future
runs without a speed gate.
