# SDUI host experiment

## Role lookup

The reference is the unmodified Exact3 crate. The recorder runs the two
host fixture builders and mounts their frames, then checks every NodeKind
decoded by the wire crate. K groups the contiguous tags, with an explicit
exception for Each, PreviewCard and the two first-party kinds. The role is
a scalar with no heap or retained state. This checks lookup independently
of the core transaction. It cannot establish slot or rollback correctness.

The native linker on the first attempt rejected an SDK target named
arm64e.x1-macos. The local link path in check.sh uses the SDK's linker.
A deliberately incorrect Text role must fail by name on the replay.

The first seven alternating pairs for 1,000,000 lookups per side had
median 605,791 ns for Rust and 1,475,208 ns for K. Both use zero heap
per invocation by inspection. The shared driver retains twenty enum
values during timing. The K binding is an extra call and status check.
The host was shared and the Rust samples ranged from 602,750 to
1,839,250 ns. This is an inconclusive microbenchmark.

## Leaves

The byte format uses offset/length spans like the sdui/wire port, raw
f32 bits, and a seven-word row for each text run. The wire lane's tree
walk and proportional layout generate positions in K. The vector lane
owns record encoding and runtime validation. The 256-node AST bound
permits stack scratch, but this spends far more space on a single glyph
than the Rust implementation. Rust collects foreign arguments and copies
the returned spans into owned String/Vec fields. A storage failure or
trap cannot publish a partially assembled scene.

Initial integration preparation ran concurrently with a scratch rebuild.
The old Cargo process had discovered the manifest before build.rs was
present. It failed with `Undefined symbols for architecture arm64:
_laser_sh_leaf, _laser_sh_role, _laser_sh_sdv_decode` in math_and_diagram
and `_laser_sh_role` in widgets. The reproduction command serializes
installation and Cargo. The original host tests passed on that path.

Vendor files are unchanged. The join selects whole declarations referenced
by the lane or other selected declarations. The published base is snapshot
006, including libm. No copy of Directory or LayoutGraph is needed.
Single-owner value updates and deliberate publication after reservation
follow those examples. K source here has no dependency on the Rust tree.

## Projection and parsers

A 29-word node retains fields invisible to PRJ1, including slot generation,
the semantic tag and the hash of the chart series. The K commit plan
removes obsolete slots, sets quota, and emits ordered writes inside one
core turn. It uses a zeroed 65536-word direct index, trading 512 KiB per
commit for constant-time keyed lookups. The adapter supplies the borrowed
storage and calls CoreSession through the existing Rust API. There is no
K sub-arena transaction implementation at the initial merge base.

The original mark mutation survived because the chart vectors supplied
tags directly. Replay now exercises sh_mark too. Initial rejection log
was an unexpected success (15 passed, 0 failed, all three arms). A
second batch added u16 capacity cases, duplicate sinks, visibility,
nonfinite flags, empty overrides, a one-sector pie and a stale cancel.
The JSON encoder emits keys in the workspace's serde_json map order using
the vendored quoted string and shortest decimal routines.

Native parser replay uses xorshift seed 0x1222facecafe with mutations
of four harvested inputs. It verifies errors and successful output, with
a separate comparison against Rust libm 0.2.16 for trigonometry and pie
wire. On arm64 Darwin the initial sample had 2697 sine differences
(maximum 1 ULP), 2733 cosine differences (1 ULP), and 26146 tangent
differences (3 ULP). The K values matched libm on all 196608 inputs.

## Runtime ownership and dependencies

The delivery and filesystem protocols motivated short request loops. A
mount first checks profile, queries quarantine, begins an attempt and
decodes. It checks the skeleton and style before graph construction. A
remount can migrate matching cells. Only request 11 publishes. On an
initial refusal the command sequence can quarantine and evict. A remount
leaves the live graph and slots in place. The edit controller snapshots,
orders assignments before event evaluation, elides a no-op turn and
requests graph restoration on failed projection or commit.

The three remote modes share the cursor and frame controller. A finite
stream stages dirty state until its final completion. A push skeleton
waits for matching Done. A sequence-only advance consumes no revision.
The decoder and cell graph now use the vendored wire K code in the
integrated tests, including display, event framing and formula evaluation.
The adapter supplies typed arguments and completion storage. It also
materializes public collection views, translates graph attributes,
retains the public keep snapshots and dispatches foreign calls. K controls the
registration loop, island lookup and history transitions. Slot deltas use
a tape of key, scalar tag and value. Old and new rows share one byte
pool. The index retains the last occurrence for publication, and K
compares each intermediate value with its predecessor using sw_value_equal.
A duplicate patch that reverts a slot can still make the frame dirty. The strip of code around ABI calls is
substantial. A passing integration run cannot establish full K ownership.

No substitute for CoreSession or SubArenaTable is linked. The merged core port supplies
accounting for replay. The host integration uses Rust transactions. The
local sh_arena and sh_commit plan registration and ordered slot requests.
They do not simulate core verdicts. The real Rust dependency supplies
them. The quota test calls core directly after constructing WidgetHost.
The other host tests exercise projection, remote or rendering operations.

The durable ledger driver retains PathBuf, OS path conversion, the file
descriptor, pointer value and process ID. K generates the temporary name,
formats the pointer, requests the read and checks the host size before
narrowing. It encodes the image, increments the sequence, orders the operations, chooses
cleanup on write/sync/rename failure and makes directory sync best effort.
The registered JVM and native pointer surfaces remain platform code.
The Android macro example remains untouched. JNI helper decisions use K.

At the storage boundary K receives spans into one UTF-8 buffer or numeric
columns. The transparent public Rust interfaces still require Rust-owned
String, Vec, BTreeMap, graph and session values across invocations.
Indices avoid retained loans. An exported Arena return and an edit
Arena parameter still yield C-only bindings. A native owner builds but
does not accept the portable target options. The lane blocker log has
tested reproducers. These constraints prevent an ownership claim for the persistent
session through the generated Rust binding. Private FFI lookup uses
K lower-bound and shift logic with caller-supplied physical value storage.
The native import improvements allow a flat ShDomain. The wire graph
still needs the shared private declarations, so the declaration join stays.

## Cost and correctness limits

* The scratch tape for a projection index occupies 524288 bytes. The
  leaf path reserves several hundred KiB per lowering and the chart
  record alone reserves 294912 bytes. These are material costs on small
  mobile stacks. The wasm suite uses an 8 MiB stack.
* Chart scrub is logarithmic on the K slice. The Rust adapter first
  gathers the abscissas in a linear allocation. Frame staging clones
  the current region on the first patch. History, event storage and
  duplicate-key comparisons incur additional copies. No end-to-end
  speedup or mobile memory qualification is claimed.
* Seven new role lookup pairs at one million calls had medians 635833 ns
  for Rust and 1534708 ns for K. Both checksums were 4200000. See
  bench.json for the individual samples. Neither function
  allocates, and process RSS was not isolated.
* The fixture observer copies the two Rust test modules into an example,
  leaves the library unchanged and records frame construction in test
  order. It captures 152 frame constructions, plus checksums and errors
  for three large projection inputs. It does not transcribe all pointer
  calls, core transactions or 10000 slider edits as independent vectors.
  Integration runs the original files unchanged with a per-thread trace
  after successful generated calls. Each direct binding has a skip
  control before K entry. A failed caller is required for each. No Android device was exercised.
* One generator mutates four seeds with replacements, truncations,
  appended words and fills. A second composes PRJ1 flags and payloads,
  bounded and over-limit run lists, nested math and text with arbitrary
  bytes, UTF-8 and control characters. The durable reader comparison
  reuses a scratch path and exercises lengths through 1025 entries. The other generated workloads
  compare stream operations, sorted handle updates against BTreeSet and
  scrub indices. They are deterministic samples. The libm sweep covers
  65536 inputs for each of three functions, with a second check of 120
  complete pie records and their hit strings. No claim about other
  platforms follows from the macOS measurements.

## Failures found during construction

An early Cargo run attempted to build the scratch comparison example
again during integration. It reported E0433, unresolved libm. The example
receives its explicit --extern only during comparison. Keeping the
recorder and comparison in a separate stock workspace fixes this. A
second scratch location with the same target reused engine wire without
its accessors (E0599, missing sw_credits and sw_commit). The final script
uses a single integration workspace. A first trace regex matched zero
functions, failing its count assertion. The corrected trace hooks the
successful status check after the unsafe call. An attempted mutable lookup
from const FFI handles failed E0596. Read-only sh_lookup now takes an
immutable slice. The first fixture replay reported LSR0102 for sw_encode
and sw_decode because the join included only host-reachable helpers.
The integrated library and the tests now include all wire declarations.

The paired benchmark executable, run separately under `/usr/bin/time -l`,
reported maximum resident set size 2080768 bytes and peak memory footprint
1442152 bytes. These are whole-process figures for the shared driver and
both implementations. They cannot isolate per-side memory consumption.

The generated stream test accepted 86829 begin requests in one million
operations. It checks the public stream generation and active ID after
every operation. One million sorted index operations and lookups matched
a BTreeSet model. One million scrub queries included ties, duplicate
coordinates, empty ranges, arbitrary float bits and nonfinite pointers.

## Fault audit

The main [run](evidence.json) requires all 28 substitutions listed in
[mutations.tsv](oracle/mutations.tsv) to fail by test name. A separate
[kmutate inventory](oracle/mutation-audit.tsv) retains 216 historical samples
across all ten implementation files, in addition to those substitutions.
Samples used seed 1, one job and isolated copies. The initial leaf,
shape, role and type batches used 40, 40, 40 and 16 faults with the
three-arm replay. The chart, PRJ1, runtime, remote and FFI batches used
12 each with replay. JSON used 20 with the Wasm sample command. These
runs span several checkpoints, so line numbers refer to the sampled
revision and the source column records the matching statement.

The initial samples rejected 171 faults. Of 45 survivors, 33 were
subsequently rejected on Wasm with additional fixtures or private checks.
The JSON optional-fields test is now called by test_sh_private_boundaries.
Two more survived a second time. One disabled the final SDV1 size check
when no labels follow. An oversized backing buffer now distinguishes
the format ceiling from output capacity. The other delayed vector
validation until after label decoding. A truncated label and invalid
vector together now check error precedence. Both faults were refused on
all three builds. [Equivalent changes](mutation-survivors.tsv) account
for the other ten, including four redundant header stores. No exhaustive
mutation or independent audit claim follows from the sample.

The stock constructors are tapped at frame creation including repeated
values. The integration trace records each distinct K call once per test
thread. For each binding a fresh process skips the call and must fail.
The control uses Cargo's compiler-artifact executable paths. The
supplemental example separately compares stock output with integrated
output. It accounts for any remaining public calls. Internal K calls do
not cross this trace. The invalid-handle test now calls K. Server tests which never
invoke the host have no corresponding call requirement.

## Direct scope and quota case

The seeded cross-arena test calls core directly after WidgetHost::new.
The stock recorder captures both verdicts, the text and property bytes,
the two local limits and the observed final charges. The first version used
a local accounting model. The second audit follow-up replaces it with
the merged [core implementation](vendor/engine/core/isolation/arena.lsrk).
The fixture supplies the slot owner, creates the arena, requests
admission, charges the slot and asks core to replace the field. It
invokes core rollback on a failed replacement and checks the resulting
live slot and byte counts. Only the test unit links these additional
functions. The integrated tests use the original Rust transactions.
No coverage for core source is claimed here.

## Updated compiler and mutation sample

The previous sample used compiler 9d7587d8. The joined declaration scan found no
duplicate or unresolved names and no signed 64-bit slice. The tests now
distinguish a matching dynamic URL from a same-size mismatch and a prefix,
test both format signatures, check bar and pie multipliers at binary32
precision and execute the large chart and leaf locals on an 8 MiB Wasm
stack. The first new SDV1 success input failed because it omitted the
six-byte empty vector. The corrected fixture carries that header. The
first storage test required explicit parentheses around a shift. The
reserved word out was replaced by cursor in the remote controller.

The widget chart loop must lower a chart before evaluating the next
node. Building a list first could let a later expression error mask a
lowering refusal. sh_walk pauses on each evaluation and on each chart
in node order. The boundary test checks the error path, hidden children,
a malformed chart mark and a missing graph.

The [earlier inventory](oracle/mutation-steer.tsv) uses the default
seed and bound with a fresh copy per change, and the development Wasm
sample command documented in the README. Each of the seven files used
by the complete source rows was sampled. These records predate the explicit binary32 locals.
Sampling spans test-suite revisions. Of 264
faults, 219 were refused immediately. The remaining 45 break down into
32 refused after new tests and 13 equivalent changes documented in
[mutation-survivors.tsv](mutation-survivors.tsv). Rechecks repeated
every occurrence when the operator appeared twice on a line. No timeout
was counted as a refusal. The historical sample above is separate.

## Pre-review checks

The host adapter asks sh_extent to validate a packed span before writing
the payload. An out-of-range offset fails first, and the length must fit
the remaining space. Checks include both ends of the u32 range and an
offset or length at u64::MAX. Column counts use checked conversions.
Truncating a PRJ1 string at a Unicode boundary, limiting ledger entries
and saturating a push tally remain format operations required by Rust.

The supplementary caller now exercises ChartVectorLowering::scrub_lookup
on an actual two-point bar chart and compares the serialized hit text
and base64 output on both implementations. The public Rust call surface
retains the ownership limits listed above. In particular a file reached
on rung 3 can still be partial. A successful skip control demonstrates a
runtime dependency, without establishing complete behavior for that row.

Mutation follow-ups check each header predicate on a short prefix,
wrong magic and wrong version. A failed initial commit can change the
reported widget status while the same failed remount must retain its
original refusal. The push tests check publication counters, rejection
generation, unchanged patches, missing actions and a mismatched cold
completion. The negative cases inspect the resulting state as well as
the command word.

The clean-run source was git archive 1c013e3eb on macOS arm64.
A sorted manifest recorded mode, relative path and content digest for
regular files, literal symlink targets and the directory entries. Its
46,470 entries were identical after the full check, benchmark, and
standalone replay and sample. The checks used the existing Cargo target
cache and a separate standalone output directory. The K input hash in
all four scratch reports agreed. Linux x86-64 was not run locally.

The new seven-pair role run measured medians of 644,042 ns for Rust
and 1,579,958 ns for K per million lookups. Both returned 4,200,000.
There were outliers over 8 ms on each side on the shared host. This
benchmark measures a scalar function and includes the binding call.

The [pre-review inventory](oracle/mutation-review.tsv) covers all ten
implementation files with the default kmutate seed and up to 40 faults
per file. Each job joined its own copy and compared the committed inputs
under development Wasm. Of 400 seeded changes, 362 were refused on the
first run. This count includes build refusals. The 24 newly covered
changes in runtime, remote_runtime and ffi failed targeted rechecks.
Fourteen equivalent changes are explained in the survivor table. No
job timed out. Each follow-up applied the recorded edit again at every
matching operator position where the line was ambiguous. This sample
spans revisions of the tests as new cases were added.

## Independent audit follow-up

The reviewer found two sign errors that ordinary floating-point equality
could hide. Replaying the Line and Bar examples against the old loop
returned false in both Wasm exports. Both minima now have the binary32
word 0x80000000. The loop compares finite binary64 encodings only on
ties. PRJ1 has the opposite requirement. The Rust delta test uses
numeric equality, so identical NaNs count as changed and the two zero
signs count as unchanged. The new tests inspect the frame itself.

The [audit response](AUDIT-RESPONSE.md) links each failure to a check.
The first clean archive after those fixes was ad96f1802. With compiler
91ed8193 and Rust 1.100.1, the unchanged vectors matched 425 observations
from 152 frames. The three native test arms and release Wasm passed
all 37 cases. The sanitizer stall seen by the reviewer did not recur.
The new generated comparisons matched one million calls per writer.
PRJ1 produced 375,000 full frames, 624,968 deltas and 32 refusals.
Across the six marks the two implementations agreed on 966,043 successful
charts and 33,957 refusals. The platform Pie comparison also found zero
different charts on this macOS arm64 host. The trig functions in isolation
still differ from the platform on some inputs, as recorded in the evidence.

The new sample exposed six more chart gaps. A typed Rust string cannot
exercise invalid UTF-8, and the public adapter provides a full wire
buffer. The private K tests can supply raw bytes and short slices.
They also test the two viewport limits independently, each delimiter
and the error text for the size and coordinate failures. Repeating
the edits against those tests left 14 explained equivalents in 400
changes. This sample cannot establish exhaustive mutation coverage.

The final archive 2f9c54c2e included the expanded private boundary unit.
All 54,691 manifest entries matched after the full check, benchmark,
standalone replay and development Wasm sample. The archive used the
existing Cargo cache and a separate standalone target. The native
build had 2,150 approved sites and 1,800 residual checks. The release
Wasm suite had 3,334 approved and 1,879 residual. The separate boundary
unit had 2,389 approved and 1,815 residual. These units overlap.
All 17 host and 40 server tests passed. Every direct K entry used by
the adapter had a failing skip control across those tests and the
supplemental public caller.

The [seven paired samples](bench.json) measured medians of 634,750 ns
in Rust and 1,619,125 ns in K per million role lookups. Each run returned
4,200,000. The K call includes crossing the binding, which is costly
relative to a scalar lookup. The benchmark does not measure end-to-end
chart or projection performance.

## Second audit and the current compiler

The reviewer confirmed the signed-zero result and the three complete
files. The check stopped on a stale vector wire copy after integration.
At the newer merge the core types had changed too. Both were copied
from the same tree. All 20 base files matched snapshot 007. The binary
reported compiler 3214567e, the pin selected by the environment after
the changes described in compiler update 6. The [audit response](AUDIT-RESPONSE.md)
gives the added inputs and the first failures for A1, A2 and A6.

### Ownership changes

A mount now holds one event loan alongside its widget. The old second
map of event payloads is gone. K encodes into the loan, records the
published length, retains it across probes and clears it on take or
remount. Unmount releases it with the widget. The allocation can retain
the largest event capacity until the widget drops. Unused bytes do not
form part of the published event.

The private remote stage holds numeric rows and a compact byte pool
instead of a second BTreeMap. K validates the patch first, records which
rows changed, merges in slot order and rewrites live string spans. A
failed write cannot publish a partially built stage. The host lends
initialized buffers up to the combined size of the inputs. Each patch
currently copies the preexisting packed data into temporary input and
allocates separate output. Peak scratch grows with the old state plus
the batch. A zero-write batch can have a nonempty old prefix. A
surviving mutation rejected that equality case, now covered in replay.

The widget edit loop packs old and new cells and asks K whether a
press changed them. The vendored wire comparator canonicalizes signed
zeros and NaNs here, as Rust ScalarValue requires. PRJ1 compares
projected numbers with IEEE equality instead. The public Rust graph
is mutable between calls. Its wire adapter uses K snapshot operations
and retains typed Rust mirrors of cells, calculations and points.

The JNI helper layer keeps raw pointer conversion in Rust and sends
the handle bits and the actual target alignment to K. K preserves
aligned high-bit handles and rejects null or unaligned ones. A second
entry checks signed indices including the u16 ceiling. The sized-copy
operation returns a request for one copy or a final status. The shim
calls the original FFI closure at most twice. That closure captures
the host handle and arguments, and a remote revision provider may
mutate external state. The direct function parameters in update 6
cannot store these Rust closures. The JVM exports and Android macro
remain platform code.

Cross-file arena loans work for one invocation. The four owner probes
on this compiler still do not provide a Rust owning arena type for a
public mutable graph, a region, a portable session or a reexport.
The changes above put the transferable state in K-managed arrays
and keep the Rust-facing objects explicit in coverage.

### Comparison costs

The ledger stream still writes every generated image and invokes the
stock FilePoisonLedger reader one million times. Resizing one scratch
file repeatedly caused substantial delays under concurrent disk load.
A local 4,000-write probe with a read after each write took 1.61 s
with truncation and 0.096 s when reusing one file per length. The check
now reuses separate files for the finite set of generated lengths.
It rewinds and overwrites the entire file on each case. The tradeoff
is more live file descriptors during this part of the check.

### Prior review results on 3214567e

The full check, benchmark, standalone replay and sample ran from a
clean archive of 6e111108d1 on macOS arm64. The source manifest
matched on all 67,146 entries after the four commands. The native
library had 2,181 approved sites and 1,824 residual checks. The release
Wasm suite had 3,596 and 1,921 respectively. Its separate boundary
unit had 2,420 and 1,839. The two Wasm units overlap.

All 44 cases passed on every arm, and the 40 named faults each failed
their designated test. The combined host and server suites reached 75
direct entries. The supplemental caller reached three more. This time
all 78 bindings had a failing first skip attempt. The generated checks
matched the original 563,252 nonempty ledger results and the new
million-case streams described in the audit response. In seven paired
role samples the Rust median was 642,542 ns and K was 1,560,334 ns
per million calls. Both checksums were 4,200,000. The K measurement
includes crossing the binding. It remains slower for this scalar call.

## Update 7 ownership pass

The unchanged run at bb36866944 on 3214567e repeated the 44 K cases
and 40 named faults. The three Lean count pairs matched the prior
archive. The two host suites still passed 17 and 40 cases. The
unchanged benchmark medians were 645,959 ns in Rust and 1,556,459 ns
in K for one million role calls. Update 7 was already installed for
the previous review.

The FFI layer used to clone two typed ProjectedScene objects on each
publication. A handle now lends one word buffer and one byte buffer.
ShHistory stores the lengths of the current prefixes and the writer
capacity. K moves only those prefixes, adjusts the profile span and
nine possible string fields per node, then replaces the current image.
The last generation falls out of the live range. All other words stay
bit-identical, including NaNs. This adds packing to the write path,
including for scenes never exported. A combined pair must fit the
slice ABI. The original public typed APIs remain in the adapter.

ShPush replaces three private Rust fields, including optional rejection
state. ShPatch returns the decision and both publication lengths after
validation and compaction. Public fields remain externally mutable.
The graph checkpoint reuses the actual wire snapshot operation, keeps
the full series and calculation image, and selects the cell rows for
comparison in K. Only a failed turn has to rehydrate the public graph.
The scratch wire adapter has two extra accessors to borrow the live
image and install the returned image. Its vendored source is unchanged.

The JNI route uses each workspace's actual helper module. The JVM is
absent from the test. The same native arguments exercise refusal, empty
event, consumption, a second take, digest authorization and a successful
action. The K tests additionally vary the measured length and the size
reported by the second call. The 16-bit name length saturates. The
assignment count in PRJ1 uses the same expression, so the old PRJ1
fault now targets its source file explicitly.

The [four sweep roots](oracle/mutation-update7-inputs.tsv) record
the original sample commits. The digest starts with the compiler pin
and LF. In sorted relative path order it then includes each SHA-256,
two spaces, path and LF for all vendor files, K files, Python and MJS
files, order and check.sh in that commit. The other eight files retain
their previous sample with its original pin. Additional tests replay
survivors individually. No interrupted run contributes a refusal.

### Clean Update 7 rerun

The archive at 4546d4e054 ran on macOS-27.0.1-arm64-arm-64bit.
The 69,956 manifest entries matched after all four modes. The
stock recorder matched 15 fixtures, 152 frames and 425 observations.
All 50 K cases passed in native O3, sanitizer and Pilot runs and all
50 passed on release Wasm. All 45 named faults failed their
intended tests. Lean approved sites and residual checks were
native 2,188 / 1,868, Wasm suite 3,727 / 2,006, Wasm boundaries 2,448 / 1,883. The Wasm units overlap.

Stock and integrated case lists matched for 17 host and 40 server tests.
The suites reached 75 bindings and the additional caller covered
5 more. For each of the 80 bindings, a caller failed when the harness
skipped the call and when it replaced a successful K result with an error. The stock programs
produce the expected answers without any K trace. That fails the call
coverage gate for all 80 entries. These controls check calls and
error propagation. They cannot rule out a hypothetical adapter that
unwraps the result and then recomputes the answer in Rust.

The four new samples refused 150 of 160 faults on the first pass.
The additional stream, ledger, chart traversal and asymmetric buffer
tests refused eight more. The last two only assign a value to itself
at equality. Across the mixed-pin inventory, 465 of 480 are rejected
and 15 have equivalence arguments. The eight unchanged files retain
their previous records and compiler pins.

Seven pairs of 1,000,000 role calls gave median times of 612,292 ns in Rust
and 1,485,042 ns in K with binding overhead. Both checksums were
4,200,000. The role lookup allocates no heap memory. This measures
the small scalar path. It gives no timing or memory conclusion about
the whole host.

## Third audit

The pre-fix reproduction used the reviewer's eight x86-64 Rust results
and eight local arm64 recordings. The combined replay failed only
A1–A7 and A12 for x86-64, with 58 passes and eight failures. All three
arms returned false on each of those eight. See AUDIT-RESPONSE.md for
the input list, the target rule and the exact PRJ1 boundaries. The
first test draft used a reserved name and the first ABI draft missed
the grouped mark and series declaration. Both compiler rejections
preceded the successful runs.

The initial chart sweep refused 31 changes with the fixed chart tests
and five more in the combined suite. The remaining four exposed the
need to test the exact pie cutoff, a negative pie weight, the radius of
a narrow bar and a disjunction in the malformed-input guard. The new
recorder uses a weight of 1e-5 divided by TAU with a positive total
of one, plus the next higher binary64 weight. A negative weight must
leave that denominator alone. The bar uses a 22-pixel viewport. Guard
tests separately exercise the tag, format, odd point tape and invalid
UTF-8. A first follow-up missed one of three possible operator positions
because an error could be returned later. The final test checks for
early refusal before output publication and the precise code. All
three operator positions and all other survivors then failed on replay.

The PRJ1 sweep refused 37 in the focused replay and the other three
in the combined suite. Both sweeps had 40 sampled edits, two jobs and
zero timeouts. The ten other source files retain their earlier results
and pins for historical reference. The full check verifies hashes of
the original sweep inputs and the extended tests. Earlier explanations
for chart edits remain in mutation-survivors.tsv for the older samples.

### Third review verification

As a separate check, Cargo type-checked sh_record and sh_compare, then
the integrated host and server libraries and their tests, for
x86_64-unknown-linux-gnu in release mode with the lockfile offline.
The integrated check initially lacked x86_64-linux-gnu-gcc. Zig
rejected Cargo's four-part target name, then succeeded with its
x86_64-linux-gnu spelling and llvm-ar. The host emitted warnings.
This step checks the target-specific Rust code without linking or
running a Linux executable.

The clean archive at 321beb6260 ran on macOS-27.0.1-arm64-arm-64bit.
All 84,658 manifest entries matched after the four modes.
The stock recorder matched 15 fixtures, 152 transport frames and
433 common observations, plus 8 aarch64 domain cases.
Both target tables ran in K. The main suite passed 67 tests and
the separate private boundary unit passed 1. All 68 passed in Pilot,
native O3, ASan/UBSan and release Wasm. Standalone replay and sample
both passed 68 with RUST_TREE unset. Each of the 61 named faults
failed the designated test. Each named run links that test with its
transitive K declarations.

| Lean unit | Sites |
|---|---|
| Native host | 2,188 approved and 1,868 residual |
| WebAssembly suite | 3,850 approved and 2,010 residual |
| WebAssembly boundaries | 2,448 approved and 1,883 residual |

These units overlap. The stock and integrated lists matched for
17 host and 40 server tests. The suites reached 75 bindings and the
supplemental caller reached 5 more. For all 80 bindings the harness
confirmed a caller failed both when skipping K and when replacing
a successful result with an error. The stock control without K traces
failed the call coverage gate for every binding. These controls
demonstrate calls and error propagation. Recomputing results in an
adapter after unwrapping a successful K call would require separate
inspection.

The two new sweeps rejected 76 of 80 edits initially. All four
remaining edits failed the additional chart tests. No new equivalences
or timeouts were counted. The hash check covered 89 files.
Separate scratch edits to chart, PRJ1, the x86-64 vectors, replay,
Wasm driver, result table and a vendored declaration each caused the
hash check to fail. The ten unchanged implementations retain their
older compiler pins and samples only as history.

Seven pairs of 1,000,000 role lookups yielded medians of 654,916 ns
for Rust and 1,702,542 ns for K with binding overhead. Each checksum
was 4,200,000. The scalar role lookup allocates no heap memory. This
benchmark does not measure whole-host performance.
