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
materializes public collection views, translates graph attributes, stores
history, clones snapshots and dispatches foreign calls. K controls the
registration loop, island lookup and history transitions. Slot deltas use
a tape of key, scalar tag and value. Old and new rows share one byte
pool. The index retains the last occurrence for publication, and K
compares each intermediate value with its predecessor using sw_value_equal.
A duplicate patch that reverts a slot can still make the frame dirty. The strip of code around ABI calls is
substantial. A passing integration run cannot establish full K ownership.

No substitute for CoreSession or SubArenaTable is linked. The core port
exports identity but no replacement for the transactions used here. The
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
Files touching the Android/JNI platform exclusively are left untouched.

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
not cross this trace. No symbol is required for the invalid-JNI-handle
refusal test or for server tests that never invoke the host.

## Direct scope and quota case

The seeded cross-arena test calls core directly after WidgetHost::new.
The stock recorder captures both verdicts, the text and property bytes,
the two local limits and the observed final charges. sh_scope_turn in
oracle/replay.lsrk stands in only for a text create followed by a label
write in that case. It publishes neither counter on refusal. Replace
it with the core lane implementation when SubArenaTurn lands. Rung 3
keeps core untouched and runs the original assertions against it. No
coverage is claimed here for the core source.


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
