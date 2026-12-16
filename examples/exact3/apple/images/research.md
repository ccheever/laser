# Apple image companion

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Interop
**Author:** Codex
**Date:** 2026-12-15

## Consumer exports

[observed] The [paired baseline](oracle/baseline.json) uses the real snapshot
input. Each round times 100 transformations with a fresh returned String,
rotating the order of shipping Rust, K with its Rust binding and a repeat
of Rust. Compare paired elapsed times after a warmup, retain all samples.
Median times were 5.57 ms Rust and 16.05 ms K. All pairs regressed.
The range includes host load. Process peak RSS in separate runs includes
startup and code. It cannot isolate heap cost. No integrated timing claim.

[observed] The generator borrows a UTF-8 slice, normalizes into one arena,
indexes names by span in another and writes into a lent buffer. Both arenas
die on return. The high word distinguishes success, diagnostics and resource
failure. Short outputs are unpublished until retry. The host binding
adds a copy and validation. Rust uses a BTreeSet, K scans preceding names.
Large symbol counts can therefore cost quadratic work. This is a baseline.
Use the shared base snapshot 006 validator unchanged. The build helper
links separately from the Rust library. The embedded tests supply the
missing and duplicated anchors. See [evidence](evidence.json).

[inferred] Keep K unchanged for this step. Byte loans suffice for the
normalization pass. Try indexing names and measuring boundary copies in
the integrated optimization pass. No proposed language change. The lane
brief disallows reviewers, so all three seats remain open.

## Build protocol

[observed] The K build step emits the same three watch directives and
three files as the original build executable. The host uses ordinary
Rust file operations and propagates I/O failure immediately. A failed
completion cannot advance. The adapter stages a string between read and
write. The export measurements above cover the transformation only.
Filesystem time and memory are unmeasured. No syntax change proposed.

## Scene and queue

[observed] The original scene_bridge.rs probe exercises both enum maps,
accessible projection, a live first publication, a repeated take, wrong
session, stale generation and revision, acknowledgment and reuse. See
[the vectors](oracle/runtime.tsv). Private K tests cover refused
completion, retained credit, pairing gates, inserted and removed sizes,
wrap and failed growth. A dedicated native owner uses the same arena
functions as the portable tests. Compiler-generated owner bindings
allocate the session shell. K owns slot identifiers and the dimension
index. A Rust Vec holds opaque engine events by slot until released.
The K owner retains high-water capacity until destruction.

[observed] The image projection uses typed field transfers between the
two Rust scene variants. K selects accessible values and remaps the
two ordinals around Image at 6. K rejects nonfinite floats where the
original JSON conversion would fail. The adapter enumerates tables
and builds typed Rust destinations. This remains a mixed projection.
The separate consumer implementation in apple/src is still Rust.

[inferred] A caller-lent state block permits explicit completion and
rollback without moving an engine borrow across the ABI. The ten words
cost 80 bytes per scene before native arena storage. This does not
establish integrated allocation cost or a speed comparison. The
sorted dimension map has linear movement on out-of-order insertion.
Keep the reference. No syntax change proposed. See BLOCKERS.md in
the lane workspace for the host import reproducer.

## Integration timing rule

[inferred] Measure the full-queue scroll test as a second workload.
Use 11 paired samples after a warmup, rotate K, original Rust and
a repeated Rust control. Compare paired median elapsed changes and
their range. Retain every wall time and process peak RSS. Both versions
compile the crate with rustc -O. Cargo supplies the same test-profile
dependencies. Results include process startup, the engine, fixture
compilation, publication and the checking code. These costs preclude
a parity claim for individual decisions.

## Session and entry checkpoint

[observed] K now decides reservation, front disposition, retry, drain,
turn and report verdicts. The adapter transfers engine payloads, delegates
captured operations and makes Rust records from validated spans. K chooses
diagnostics for image errors. Rust retains the private construction stamp,
callbacks, ABI and dependency errors. Five initial surviving session
mutations concerned ordinary, nested and shown text. Explicit tests of
all three and unknown generation now reject those mutations. The
[negative integration](oracle/integration.py) returns refusal directly
instead of entering the K scroll step. The unmodified scroll-end test
fails as required. The unmodified native configuration remains blocked.

[observed] In [the paired run](oracle/paired.json), 100 exports took a
median 5.76 ms in Rust and 15.97 ms via K. The paired median change was
+173.7% (range +79.6% to +198.5%). The integrated trial had a paired
median change of −6.6% (range −46.4% to +27.0%) and a Rust repeat
change of −9.8% (range −40.9% to +81.0%). Median integrated process
peak RSS was 42,631,168 bytes in Rust and 42,041,344 bytes through the
mixed adapter. The control spread overwhelms the apparent difference.
No performance substitution is justified.

## Dependency and ownership limits

[observed] The [build order](order) joins unchanged Apple types and
revision requests, Apple input policies, engine API types and model,
scene types, symbol style and row matching, and base snapshot 006 text. The check
compares the vendored bytes to this checkout. Scene producer code is
also vendored for reference. Its trace over numeric table identifiers
does not provide the image producer's typed walk or snapshot interface.
The available engine and Apple K modules cover only parts of their
Rust APIs. The joined owner needs private records, arena arguments and
a generated ABI, so a public numeric record import alone cannot replace
the joins.

[observed] Local implementations and dependencies still needed

| Need | Implementation and limits |
|---|---|
| Rust lines, replacen and BTreeSet | export.lsrk normalizes once and compares previous names by range. |
| Apple captured text reader | admission.lsrk uses base_validate, renders the error and compares session and generation. Rust supplies the private stamp comparison and validates the str loan at the boundary. |
| VecDeque and BTreeMap | storage.lsrk and owner.lsrk use a ring of slot numbers and a sorted arena of dimensions. Rust holds the external event objects. |
| Image size and image API | session.lsrk and scene_bridge.lsrk implement range, batch and applied size decisions. Rust constructs ImageSize and invokes the engine. No separate engine/api/images K API was present. |
| Image scene projection | scene_bridge.lsrk implements the local enum mapping, finite-field check, accessibility, image flags, tint and identity rules. The adapter moves typed rows across the two generated Rust scene variants. The tested variants avoid serde_json entirely on this path. No full scene/images K producer was present. |
| Image list pairing | The unmodified K scene matcher consumes the adapter's contiguous packet. The adapter extracts the rows and materializes Replace values. |
| Apple entry and session plumbing | entries.lsrk, entry_flow.lsrk, events.lsrk and session.lsrk select factories, carriers, outcomes and next operations. Rust calls the selected dependency factories, compares private stamps, constructs native payloads and invokes callbacks. The loader and most shared consumer operations still use Rust. |

[inferred] A scoped foreign call or a typed request and completion ABI
would reduce repeated scalar unpacking. A direct foreign function declaration
fails at the first line. The lane blocker file records the compiler output
and the explicit state machine used instead. Grouped edit parameters also
required separate annotations. No language change is proposed in this trial.
The lane excludes reviewers. Astra 6.3, Fable and Neon have no review here.

## Failure boundaries

[observed] [Original native diagnostics](oracle/native-errors.txt) show
six take calls passing None to a bool and one conflicting borrow inside
navigation logging. The unmodified reports configuration excludes those
modules. A separate [compatibility probe](oracle/native_probe.py) in
temporary copies accepts None as false and reads the revision before
the conflicting borrow. Neither the Rust tree nor the original assertions
change. With the ignored timer enabled, both copies pass six of seven
fixtures and fail the input-order assertion at line 191. Independent
invocations of each of the twelve combinations in that loop pass ten.
Only deliberately reordered Text fails at 8 and 64 rows.
[Recorded output](oracle/compatibility.txt) normalizes paths, thread
numbers and elapsed time. These cases get no rung credit.

[observed] Running the two ignored default cases explicitly produces
[the same failures](oracle/ignored-errors.txt) in each arm. Replacing one
half of the companion and core pair can run an obsolete press or publish
a revision. The tests call for an additional companion construction
identity. Changing only K would diverge from the reference. The scroll
file also includes a core-only control that exercises no image decisions.

[inferred] The native ABI is still experimental. Only the exercised
layouts and feature selections were compared. The side-table conversion
has no exhaustive oracle for every generated field and feature. In
particular exact_vectors and alternate typography were not run. The
portable indices cannot represent a single span beyond u32. Allocation
failure at a typed Rust boundary can still abort. The captured engine,
subscriber and callback lifetimes remain Rust responsibilities. These
limitations rule out a whole-crate replacement.

## Evidence at the admission checkpoint

[observed] These earlier measurements predate the expanded entry and scene
checks. The current [evidence file](evidence.json) supersedes them.
At that checkpoint the portable program
including dependencies verified 72 of 110 functions. Lean approved
330 of 587 sites. The 257 residual sites retain run-time checks.
The separate native owner test covers reuse after destroy, empty
access, a wrapped queue that grows, and dimension insertion and removal.
No proof of the ABI or the whole session follows from those checks.

[observed] The Rust harness compares 28 export inputs, all three consumer
files and 273 runtime records. A native observer independently reproduced
202 scene records from that set. All 60 tests passed in the optimized
build, sanitizer build, Pilot and Wasm. The deterministic generator ran
one million export transformations, one million UTF-8 subranges and one
million entry text comparisons including the exact rejection text.
Seven named source faults failed K replay. Disabling the export, text,
shown admission, scroll or size operation individually in a separate
binary failed the corresponding unmodified Rust test in each case.

[observed] The archived kmutate sample covers all eight implementation
files with 40 faults apiece where available and 17 in the owner. Of
297 edits, 296 were refused. For the [remaining edit](mutation-survivors.tsv)
the extra assignment in the ring growth loop is immediately overwritten.
The sample leaves other mutations untested. The normal check
verifies the archived source locations. The long audit repeats the run.
An earlier shell invocation finished writing all admission results and
then hit an unexpected end of file after the driver changed during its
run. The stable driver was run separately.

[observed] The default suite passed 14 cases. With native reports the
image suite passed 16 unit cases plus one gesture test. The real
exact-apple-development suite passed 14 cases. Names and outcomes match
the original Cargo runs. The two image suites overlap. The adapter
also links retained Rust code and real dependencies. It is thin only
for the specific K operations listed in [coverage](coverage.csv).
No claim that every dependent case invokes an image operation.

## Earlier paired baseline

[observed] After integrating the K matcher and text admission, the
[admission checkpoint pairs](oracle/final-paired.json) gave the following results.
Times are medians. Changes and ranges use within-pair elapsed ratios
relative to Rust. The ranges are the observed extrema, not confidence
intervals. Peak RSS is in bytes. Export RSS is a separate process run
per arm. Integrated RSS is the median of the eleven process peaks.

| Workload | Rust ms | K path ms | Paired change and range | Rust repeat and range | Rust RSS | K path RSS |
|---|---:|---:|---|---|---:|---:|
| 100 snapshot exports | 5.366 | 14.741 | +184.0% (+136.2 to +470.0%) | +1.3% (−11.9 to +47.4%) | 3,227,648 | 2,916,352 |
| Full queue fixture | 75.363 | 78.250 | +4.7% (−9.6 to +22.8%) | −0.9% (−13.0 to +10.0%) | 42,500,096 | 42,057,728 |

[inferred] The export regression is consistent. The integrated change
overlaps the Rust repeat spread and changed sign across runs. Treat it
as unresolved. These peaks include the harness and runtime. No isolated
allocation savings can be inferred. Keep Rust for both workloads. A
later integrated profile should separate arena growth, symbol lookup
and boundary copying from process startup and engine work.

## Compiler update 4 and entry integration

[observed] The merged checkout includes the compiler pinned at 9d7587d8.
The two K builds have no duplicate top-level names or Slice[i64] uses.
Checking both joins found no unbound call. The dimension checks compare
floating inputs directly. Reorder geometry and styles retain their bits.
No arithmetic on fractional literals is needed. Equality at a variable
needle occurs in the export parser and vector comparisons. Equal-length
mismatches, including the last byte of a name, exercise the corrected
comparison. An exact two-byte normalization budget succeeds, a one-byte
budget refuses and a short output preserves the required count. See
[capacity cases](oracle/build_cases.lsrk). Both deployment and test
paths ran on wasm32. The largest fixed array in the implementation join
has 1,024 elements.

[observed] The entry body can use a closed table of twelve constructors.
The K request names the factory and then, on success, the carrier. A
tagged field reply distinguishes submit from captured text, including
receiver and secure-field checks, a failed probe and the reserve action.
The dialog validator from apple/inputs checks the whole list before any
callback. K owns the pending prefix search, transfer order, four publication
modes, acknowledgement and refusal routing, wake and alert sequencing.
The host still performs the captured-session library calls and converts
typed completions. The original macro signatures and feature gates stay
in place. No factory choice comes from parsing a Rust body into a K table.

[observed] The session now chooses whether to query posted inputs, loan
a source row or an empty string, transfer a revision or record failure.
The scene selects the payload conversion, revision rewrite, projection
continuation, paired source and scroll cursor. The unchanged scene symbol
helper produces all 18 style words. Twenty additional Rust records cover
five palette lengths with and without a tint and both source kinds.
Table field transport still depends on the generated Rust variants.
The image index uses an arena and numeric node keys. A tight arena test
exercises allocation refusal before any output row is changed.

[inferred] The request protocol kept loans scoped to individual calls.
A fieldless sum and a reply record made the input state transitions
testable without storing a borrow. The generated bindings still leave
a large handwritten host for typed payloads. In lib.rs the consumer
includes and shared owner declarations occupy 27 of 570 lines. In
scene_bridge.rs the mixed producer and conversion span 119 of 676 lines.
These are interface ranges, not an estimate of K completion. The lane
blocker file lists the exact ranges and five minimal examples. No new
language change is necessary for the closed decisions. The remaining
integration requires compatible captured and typed scene owners.

## Evidence before the standalone audit

[observed] The integrated [check](evidence.json) ran on the compiler
above and rustc 1.100.1. Lean approved 374 of 633 sites and verified
95 of 134 functions. The other 259 checks remain active. The separate
native owner passed its lifecycle test. The 85 cases passed under
optimization, ASan with UBSan, Pilot and Wasm. All 34 export records
and all three build outputs matched. Of the 293 runtime records, 222
were also observed with native reports. The three generators each ran
one million comparisons, including refusals. Test counts for the
original suites and the separate upstream failures remain as at the
admission checkpoint. The integration harness now rejects eleven
independent bypasses. Eleven targeted source mutations failed replay.

[observed] The [mutation driver](oracle/mutate.sh) uses the copy under
test for all ten implementation files. The complete build and export
sets contain 50 and 141 edits. The owner has 17, and each remaining
file has a sample of 40. The final records contain 487 refusals and
[one equivalent edit](mutation-survivors.tsv). The count does not
include earlier attempts. An earlier export scan timed out when its
mutated cursor never advanced. The bounded range removed this hang.
Short buffers, a distinct anchor of the same length, a five-byte name
and result packing now catch the other export changes. The scene sample
initially missed four changes. A nine-word flight buffer, a node beyond
the last key and a one-byte index budget now reject all four. The
regular check verifies the archived edits against the K source and
runs the targeted mutations. Use the long audit for fresh kmutate runs.

## Paired measurements before the standalone audit

[observed] The new [paired samples](oracle/steer-paired.json) use the
same rotation and warmups. Times are arm medians. Changes are medians
of within-pair ratios minus one. Ranges are observed minima and maxima.
Peak RSS in bytes uses separate runs for export and the median of
eleven process peaks for the integrated fixture.

| Workload | Rust ms | K path ms | Paired change and range | Rust repeat and range | Rust RSS | K path RSS |
|---|---:|---:|---|---|---:|---:|
| 100 snapshot exports | 4.200 | 14.380 | +242.0% (+180.3 to +261.8%) | −0.2% (−3.6 to +93.4%) | 3,096,576 | 2,801,664 |
| Full queue fixture | 97.351 | 95.722 | +0.9% (−14.8 to +26.2%) | −1.0% (−6.5 to +20.4%) | 42,532,864 | 42,139,648 |

[inferred] Every export pair regressed. The queue arm medians and paired
changes have opposite signs. The repeat spread overlaps the measured
effect, so parity is unresolved. The mixed build still shares engine
work and includes process startup. The measured RSS difference cannot
be attributed to one allocator. Keep shipping Rust. Profile export
name lookup and copies separately before revisiting the integrated cost.

## Standalone audit

[observed] The checkout now records regenerated artifacts under the
Cargo target directory. The main check, vector capture modes and mutation
driver leave tracked files alone. The standalone K command uses the same
source order, owner bindings, Lean checker and Wasm runner as the full
check. Both compile with the pinned toolchain. The only decimal floating literal in the local K implementation
appears in a comparison against zero on a double. No single-precision arithmetic needs literal
promotion. Snapshot 006 still matches the text dependency. The Rust
workspace supplies Cargo artifacts through JSON, including its actual
library paths.

[observed] [Per-test calls](oracle/calls.tsv) were collected in the
generated bindings immediately after the native status check. Each
entry names a distinct successful operation on that test's thread.
The driver checks that a subsequent run retains each recorded operation
for the matching fixture. Of 14 passing default tests, 13 enter K.
Of 16 passing native reports tests, 15 enter K. Both exceptions are
the plain core scroll control. The gesture test reaches aim_reorder.
Two of 14 development tests reach K, one for settling edits on a
design change and one for checking the construction of a resident
alert. The other twelve contribute dependency compatibility evidence.
Build scheduling runs separately in the build executable. The trace
cannot count internal calls between K functions or assign worker threads
to a particular test.

[observed] The [additional probes](oracle/entry_probe.rs) run in separate
copies of the native reports crate. They reuse its field fixture with
the original functions in one arm and the adapter in the other. The
[21 results](oracle/entries.txt) cover every constructor, each publication
mode, acknowledgement or refusal, image-source borrowing, key and hover
input, a missing submit receiver, ordinary and secure text, invalid UTF-8,
stale targets and queued field search. A dialog-only action returned no
new image revision in the stock crate. When the action also updated a
label, both arms delivered one modal callback, then refused the duplicate
acknowledgement. This observation replaced an incorrect assumption in
the new probe that any dialog action must publish a revision. No original
fixture was changed.

[observed] The failure comparison runs both build executables with one
successful input followed by a failing second input. Missing source,
invalid UTF-8, no exports, missing anchor before a wrong prefix, wrong
prefix alone, duplicate before a missing anchor and a failed write all
agree on the panic reason, emitted watch directives and retained first
file. The host submits the failed completion before raising the error.
Scalar tests cover the largest u32 length, one past and the largest u64
before a packed diagnostic can be returned. Those tests do not allocate
a multi-gigabyte source. Single loans beyond the ABI limit remain
unsupported. The stock NaN scroll input compares a refusal status. No
arithmetic NaN output is compared by payload.

[observed] An initial clean run caught an error introduced by the
length audit. The pairing adapter tried to fit the entire removal key
in a u32. The reference uses the low word for the node ID and the high
word for its generation. The adapter now extracts the low word before
conversion. The original paired-list test exercises a nonzero high
word. The failure is recorded in the lane report.

[observed] The [mutation plan](oracle/mutation-plan.tsv) records the
available and attempted edits reported by kmutate. It tried all 50
build, 145 export and 17 owner edits, plus the default 40 per file
for seven more files. There were 491 refusals and one equivalent queue
copy. During a driver edit three shells failed after kmutate completed.
All three files were rerun with the driver fixed. The independent
validator checked each fresh edit and result against the archive.
The regular check runs eleven targeted K faults. Eleven bypasses
must fail a stock test. Five more bypasses must change the supplemental
probe output or fail an assertion. The complete run keeps the probes
separate from the passing stock fixture counts.

[observed] A fresh git archive of fdb484534 passed the K-only build,
the full comparison and the paired benchmark. All 85 files under the
crate had the same SHA-256 digests before and after the checks. No
Linux machine was used. The repository-wide npm wrapper timed out
at 60 seconds during reference validation. Its four commands passed
individually, including 22 budget tests and 1,889 references.

[observed] See the [current evidence](evidence.json). Lean approved
375 of 636 sites and verified 97 of 136 functions. The remaining 261
checks stay active. All 89 cases passed on the three test arms and
Wasm, plus the native owner lifecycle check. The oracle compared 37
export records, the three real build outputs, 293 runtime records
including 222 native scene records, and three million generated inputs.
The integration results above count completed calls separately from
suite outcomes. See the [raw pairs](oracle/audit-paired.json) for the
two workloads below.

## Clean archive measurements

The archived build used K 9d7587d8 and rustc 1.100.1 on macOS arm64.
The eleven rotating pairs per workload include the repeated Rust control.
Elapsed times are arm medians. Changes are medians of the within-pair
ratios minus one and the ranges are the observed extremes. Peak RSS
is in bytes. The export peaks are separate runs. The integrated peaks
are medians across the eleven processes per arm.

| Workload | Rust ms | K path ms | Paired change and range | Rust repeat and range | Rust RSS | K path RSS |
|---|---:|---:|---|---|---:|---:|
| 100 snapshot exports | 6.508 | 15.892 | +147.0% (+33.5 to +351.5%) | +0.2% (-42.7 to +36.4%) | 3,260,416 | 2,998,272 |
| Full queue fixture | 117.428 | 104.646 | -11.0% (-34.7 to +111.0%) | +14.7% (-43.3 to +236.0%) | 42,582,016 | 41,910,272 |

Every export pair regressed. The integrated median favored the mixed
build, but the control varied from −43.3% to +236.0%. That variation
precludes a parity claim. Keep shipping Rust. The process peaks include
shared engine and test work.

## Independent audit follow-up

[observed] The independent Linux run of 74a884c05 found no differing
output. Its generation mutation passed both replay and integration.
Its read mutation returned Rust's result after a genuine K call. The
first [response](AUDIT-RESPONSE.md) reproductions used copies under the
lane scratch directory. The original generation edit now fails the
replay and the paired entry probe. A variant returning Rust's result
only for present buffers matched all ordinary observations and failed
the changed-reply experiment. Per-test operation presence and dependence
on its answer are different properties. Testing both was necessary.

[observed] Earlier in this pass the shared compiler changed. A sample
build failed with `failed to spawn laser-lean-check: No such file or
directory` during the update. The same sample passed with the rebuilt
checker. The implementation mutation runs were restarted after that
update. The first size trace comparison failed on missing aim_span.
Comparing both configurations showed exactly that removal and the new
aim_size_range check for the identity test. It checks the actual end
of each source in u64 instead of rejecting an entire wide arena.

[observed] The previous dimension index shifted all later rows at each
descending insert. The new index grows at half capacity and reuses its
dense row storage. An allocation failure rolls the bucket count back
before disturbing any existing slots. Changing a rollback comparison
from greater to greater-or-equal previously caused a timeout on an
empty arena. The rollback now counts only successfully appended slots
and a bounded test checks that a failed second growth leaves four rows
readable and updatable. The export index keeps chains of spans and uses
full equality even for colliding names. The first wide mutation sample
missed a partial marker, an exact declaration width and malformed
candidate state. The added K cases reject all three.

[inferred] The ordinary rewriter spends four additional bytes per
normalized line on buckets and one more u32 link per declaration,
excluding allocator slack. A dimension table of capacity C uses 4C
logical bytes for its index plus the dense records. It keeps capacity
after removals. Insertion and lookup are expected constant time for
well-distributed keys. Deliberately clustered hashes can still degrade
both indices. These are storage calculations, separate from process RSS.

[observed] This pass keeps the typed Rust engine, producer and payload
boundaries described above. The size, dialog and export changes remove
specific whole-input width checks. Host Vec allocation and the u32
capacity of the K queue and dimension arenas are still finite. Physical
multi-gigabyte end-to-end inputs, alternate typography and exact_vectors
remain unmeasured. No test results for the stock native configuration
without reports are inferred from the supplemental fixture edits.

[observed] A subsequent forward-growth fault suppressed allocation and
another held capacity at eight. Both led to timeouts. Growth now has a
counted bound and the test verifies the doubled capacity at the fifth
insert. The final run checks the storage cases and committed Rust queue
trace first, then runs the full Wasm replay for any surviving edit.
The two equivalent changes are recorded in
[mutation-survivors.tsv](mutation-survivors.tsv). The second only
rewrites the last record and its own index before deleting them.

[observed] A clean archive of the crate and its vendored input sources
built without RUST_TREE on compiler 91ed8193. All 129 tests passed in
the Pilot, optimized native code, sanitized native code and release
Wasm. The owner smoke and 40,000-key comparison passed. Lean approved
479 of 799 sites and verified 100 of 151 functions. The 320 residual
checks include dynamic window and slot bounds. Runtime checks remain
enabled. These totals cover the joined portable library. The separate
native owner also builds with Lean enabled.

## Measurements after the audit changes

The fresh runs used compiler 91ed8193 and rustc 1.100.1. The archived
crate and its reference inputs came from 93ed0d9f7. [Raw scale
times](oracle/scale.json) use 11 rotating triples per size on macOS
arm64. The table shows wall time medians and medians of per-triple
ratios. Parentheses give the smallest and largest ratios. The second
Rust measurement indicates shared-machine variation. The map workload
includes construction, descending insertion of distinct u32 keys with
eight-byte payloads, and destruction through the public owner binding
or BTreeMap. The export workload includes the complete source rewrite
through the production adapter or the pinned Rust helper.

| Input | Count | Rust median ms | K median ms | Paired K/Rust median (range) | Rust repeat median (range) |
|---|---:|---:|---:|---:|---:|
| map | 5,000 | 0.093 | 0.073 | 0.78 (0.69–1.36) | 1.00 (0.86–1.04) |
| map | 10,000 | 0.185 | 0.164 | 0.89 (0.84–1.21) | 1.00 (0.91–1.01) |
| map | 20,000 | 0.374 | 0.362 | 0.97 (0.70–1.05) | 1.00 (0.94–1.02) |
| map | 40,000 | 0.760 | 0.702 | 0.80 (0.49–2.72) | 1.00 (0.37–1.73) |
| exports | 10,000 | 2.711 | 3.965 | 1.45 (1.20–2.29) | 1.00 (0.88–1.35) |
| exports | 20,000 | 7.039 | 8.160 | 1.25 (0.59–3.15) | 0.98 (0.34–1.36) |
| exports | 40,000 | 11.630 | 18.482 | 1.49 (0.69–2.81) | 1.02 (0.46–2.67) |
| exports | 80,000 | 23.735 | 36.939 | 1.51 (1.05–1.79) | 1.00 (0.86–1.66) |

[observed] Doubling from 40,000 to 80,000 exports approximately doubled
median K time. At 80,000 every pair favored Rust. The K map median
was lower at 40,000 but the paired ratios ran from 0.49 to 2.72. The
earlier audit timings came from another machine and cannot establish
a speedup factor here. These workload results leave parity unproven.

[The snapshot and integrated pairs](oracle/review-paired.json) use the
same eleven-triple schedule. Changes are within-pair ratios minus one.
Peak RSS is in bytes, measured in separate runs for snapshot exports
and as the median of the integrated processes for the queue fixture.

| Workload | Rust ms | K path ms | Paired change and range | Rust repeat and range | Rust RSS | K path RSS |
|---|---:|---:|---|---|---:|---:|
| 100 snapshot exports | 5.517 | 18.797 | +221.0% (+189.0 to +989.2%) | +0.7% (-66.4 to +46.4%) | 3,211,264 | 3,096,576 |
| Full queue fixture | 110.421 | 103.249 | -5.6% (-33.6 to +14.0%) | -6.4% (-44.8 to +29.4%) | 42,598,400 | 42,450,944 |

All snapshot pairs regressed. The mixed queue median improvement is
smaller than the median variation between the two Rust arms. Process
RSS includes shared engine and harness work. Keep shipping Rust.

## Update 7, scene ownership

Before editing the implementation I merged through 03cc742837. The first
check rejected stale captured input and row-pair dependencies. After
copying both from the merged providers, the unmodified implementation on
3214567e verified 101 of 152 functions and approved 483 of 825 sites.
The earlier run on 91ed8193 verified 100 of 151 and approved 479 of 799.
The new denominator includes the provider changes. The baseline matched
129 tests on all three arms and Wasm, 293 runtime observations, 222
native scene observations and the three million generated cases.

The ten flight words now live in AimStore. The transition functions are
compiled as private functions in the native owner build and retained as
exports in the independent portable trace. The engine gets an inner
acknowledgement on a short edit loan. The owner chooses between refusal,
acknowledgement and native dialog delivery. For reports it indexes the
last authored role for each new node, adjusts child offsets and filters
node removals. This eliminates the reverse scan for every new node.
The original typed snapshot, table construction and walk remain Rust.
See NOTES.md for the required provider interface.

The first owner sweep found 33 survivors because the new assertions were
only called by the scaling executable. They now run during every owner
check, outside the timed region. An initial negative control shadowed a
binding inside a conditional. The revised control changes the returned
node IDs in the edit slice. Native acknowledgement controls return
modified replies after the generated status check.

The scene gate matched 65,536 projections including 1,025 errors, 1,600
scroll row comparisons and 100 scroll steps. It retained 129 three-arm
and Wasm cases, all three million generated inputs and 45 entry records.
The mixed default suite passed 14 tests. The reports configuration passed
16 image tests, one gesture test and 14 dependent tests. Each configuration
still ignores two scroll tests. All 40 edited-owner mutations were refused.
The archive retains the original pin for each unchanged implementation.

## Update 7, the image session

The private queue previously kept the complete Pending value in Rust
after K assigned the slot. The new owner stores a vendored engine
EaEvent together with an imported AimEnvelope. AppleTarget and AppleSpan
come unchanged from the lead's module. The engine types are private in
their source, so the build includes that file unchanged in the native
entry. It imports the public records by name from sibling files.
A separate owner method stores the displayed session and generation.
The Rust adapter retains the exact ReplyStamp, a private NonZeroU64
newtype with no public numeric constructor. It lends raw components to K
and rebuilds the value only for a consumer. No design panel was convened
under the lane's reviewer restriction.

K stages variable data before publishing a queue slot. Each event carries
its own observed byte span or UTF-8 bytes and an iterative list of any
surrounding Shown revisions and generations. The physical offsets advance
modulo 2^32. Each live range must fit its arena. Retiring the front
occasionally moves the remaining contiguous data and advances the base
by the same amount. Retired slots fail subsequent reads. The ordinary
owner test compares 4,096 packets with a VecDeque, including exact retained
lengths. A second build limits each payload arena to 4,096 bytes and
tests failure before and after an earlier insertion.

K's checked records help inside the owner. At the native boundary the
adapter still decomposes variants into scalar fields and lent slices.
The generated owner checks each slice against i32::MAX. The two arenas
use u32 positions. No multi-gigabyte queue was exercised and capacity
exhaustion is not a claimed equivalent public outcome. A retained typed
loan to the shared captured loader remains the source-level blocker.
Original fixtures directly access the displayed identity and inject
faults through swap and back_mut. The first scratch build without that
field produced E0609. The final fixture view reads its identity back
from the owner and can stage a test-only edit. The initial use of a cfg
attribute on a bare boolean expression produced E0658. A scoped argument
block fixed it. No upstream test source changed.

### Paired measurements

[Raw measurements](oracle/update7-paired.json) include eleven rotated
Rust, mixed and repeat-Rust trials per workload. The table gives the
median of each time series, median of the within-trial ratios and the
95% percentile interval of the paired median from 50,000 resamples with
seed 3214567. The control divides repeat Rust by the original Rust run.
RSS is peak bytes from a separate process for each export arm and the
median of process peaks for the integrated test.

| Workload | Rust ms | Mixed ms | Mixed / Rust | Control | Rust RSS | Mixed RSS |
|---|---:|---:|---:|---:|---:|---:|
| Snapshot exports ×100 | 7.84 | 19.10 | 2.71 (2.20–3.77) | 1.04 (0.73–1.25) | 3,112,960 | 2,867,200 |
| Companion press at capacity | 233.01 | 237.64 | 1.02 (0.81–1.27) | 0.88 (0.81–1.11) | 42,614,784 | 42,057,728 |

The export regression remains. The integrated interval includes both
slowdown and speedup. Its timings include test process startup, plan
compilation and the shared engine. The Rust side uses rustc -O for the
measured crate and the same Cargo-built dependencies as the mixed arm.
These are experimental comparisons. No shipping adoption follows.

### Final gate

The session commit kept all ten coverage rows at their previous rungs.
The full run matched 37 export vectors, 293 runtime rows, 222 native scene
rows, 129 tests on each of the three arms and Wasm, three million
generated cases and the scene float counts above. All 123 entry records
matched the reference, including the 78 queue cases. The generated call
trace matched all 45 test rows. The stock exercises rejected 11 bypasses,
14 altered replies and the separate changed pair-row result. Entry probes
rejected five bypasses and distinguished nine altered replies including
the queued bytes and header. The latest owner sweep rejected 40 of 40
sampled edits. The full archive has 593 refusals and two documented
equivalents across 595 edits. See evidence.json for the per-file pins.

Repository checks on the staged files passed the seven budget categories.
The npm wrapper hit its shared 60-second limit. Standalone checks passed
22 budget tests, issue formatting and 2,305 references in 337 LLP
documents across 60,869 files. No errors or unchecked references remained.

## Review of the remaining adapter work on 3214567e

### Queue and map limits

[observed] The generated portable binding converts lengths to u32.
The native owner binding also rejects lengths above i32::MAX. A single
enqueue therefore needs two checks. Both loans must fit the binding,
and both retained arenas must have space for the new spans. K now tests
both bounds before the host lends any data. It selects each successive
part by its remaining u64 length. An oversized message uses a K header
and K owners for the successive parts. Rust holds those opaque handles
alongside the private stamp, releases them with the slot and assembles
the typed value on read. The common path does one additional owner call
per enqueue. An empty Vec of handles adds three machine words per slot
on this host. The rare split path adds an owner per part. Its physical
cost at multi-gigabyte sizes has not been measured.

The small-window test compares all 123 observations with the stock
VecDeque path, including splits through a UTF-8 scalar and a shown layer
pair. The native test compares lengths through u64::MAX without creating
a huge Rust slice. A first sweep let a failed enqueue on a reused slot
remove a live neighbor. Another mutation accepted an out-of-order
packet if only one offset was wrong. The new 4096-byte budget cases
expose both. All 40 sampled owner edits now fail.

[observed] A half-full open-addressed table can no longer double once
it reaches 2^31 slots. Growth now saturates at u32::MAX. Lookups stop
after one lap, so a full table can report a miss and erase an entry.
An actual seven-slot full table exercises deletion and reuse. Scalar
tests check the last growth steps. The storage sweep rejected 38 of 40.
The two [equivalent changes](mutation-survivors.tsv) retain their reasons.

### Dependency controls and mutation evidence

The [controls](oracle/entry-controls.tsv) cover 51 local entries and
two generated Apple consumer operations. The inventory checks declarations
and all twelve constructor expansions. The pure Rust producer and engine
pass-through are outside that claim. Two binaries per fixture family
share compilation work. A fresh process enables each entry in isolation.
The stock body still computes the answer after a discarded call. A
perturbed reply must distinguish the adapter from that control. Thirteen
observations changed, including destructor counts. Forty invalid replies
triggered a protocol or fixture assertion. This tests dependency on one
selected reply per entry. It does not establish dependency on every
helper or branch inside that entry.

The archive uses the historical sweep sources at 93ed0d9f7c for the
nine unchanged implementations run on 91ed8193. A report's input key
includes its compiler and report, the executed driver prefix, K sources,
fixtures, vectors, generators and the entire vendor tree. The checkout's
inventory is checked independently. The older 515 trials remain historical.
Only the two new sweeps, 78 refusals and two equivalents in 80 trials,
match the current inputs. Changing a vendor, test, runtime vector, export
vector, implementation, compiler record or report in a scratch copy
invalidated the audit. A different active pin selected zero trials.

[observed] The ported Rust functions do not use floating min or max.
There is no zero-tie selector to tune for the target. The existing float
checks still include both zeros, infinities, NaNs and subnormals. No
moved arithmetic relies on a debug assertion to select overflow behavior.
The export comparison repeats the 37 vectors with overflow checks on
and debug assertions off, then with those settings reversed. It compares
stock, direct and windowed paths. The ignored and supplemental failures
are matched by test name in addition to the saved diagnostics.

### Repeated paired comparison

The [raw samples](oracle/review31-paired.json) repeat the eleven rotated
triples on the same machine. Each ratio below is the median of paired
ratios. Intervals use the middle 95% of 50,000 resamples of the eleven
pairs, Python Random seed 3214567, in table order with K first. Times
are arm medians in milliseconds. RSS is process peak in bytes, one run
per export arm and the median of eleven runs for the integrated fixture.

| Workload | Rust | Mixed | Mixed / Rust | Rust repeat / Rust | Rust RSS | Mixed RSS |
|---|---:|---:|---|---|---:|---:|
| 100 snapshot exports | 7.074 | 29.501 | 3.07 (1.26–5.33) | 0.91 (0.50–1.02) | 3,244,032 | 3,293,184 |
| Capacity queue fixture | 192.746 | 145.590 | 0.76 (0.66–1.05) | 0.86 (0.81–1.13) | 42,598,400 | 42,336,256 |

The queue trial includes startup and the shared engine. One Rust sample
took 1.48 seconds. Other checks ran on this shared host during measurement.
The queue interval admits a slowdown and the export path regressed.
Keep shipping Rust. A separate optimization pass should measure the
extra owner crossing and scratch copies before changing the API. No
language change is proposed for splitting lengths or capping growth.
The lane brief precludes external reviews. All panel seats remain open.

The [scaling samples](oracle/review31-scale.json) repeat the same
resampling method in the order below with a fresh seed of 3214567.
Map rows use descending inserts and a BTreeMap control. Export rows
use generated unique declarations. Each interval compares paired
times. These microbenchmarks did not collect separate RSS.

| Workload | Rows | Rust ms | K ms | K / Rust | Rust repeat / Rust |
|---|---:|---:|---:|---|---|
| map | 5,000 | 0.086 | 0.074 | 0.86 (0.81–0.92) | 1.00 (0.99–1.01) |
| map | 10,000 | 0.169 | 0.154 | 0.91 (0.88–0.98) | 1.00 (0.99–1.01) |
| map | 20,000 | 0.382 | 0.413 | 1.08 (1.07–1.14) | 1.00 (0.99–1.01) |
| map | 40,000 | 0.783 | 0.916 | 1.16 (1.14–1.19) | 1.00 (1.00–1.00) |
| exports | 10,000 | 2.698 | 4.039 | 1.50 (1.42–1.58) | 1.01 (0.96–1.09) |
| exports | 20,000 | 5.388 | 8.184 | 1.52 (1.46–4.06) | 1.01 (1.00–1.07) |
| exports | 40,000 | 11.143 | 16.964 | 1.52 (1.47–2.31) | 1.00 (0.87–1.29) |
| exports | 80,000 | 23.561 | 44.017 | 1.68 (1.43–2.99) | 1.02 (0.99–1.32) |

The map advantage at 5,000 and 10,000 rows reversed at 20,000 and
40,000. Measure probing and growth separately before changing the
algorithm. All four export sizes regressed.

### Check diagnostics

The first combined run reached integration and stopped with a missing
stage 3 command list. The control step now initializes it before the
first build. The repository wrapper passed seven budgets, 22 budget tests
and issue formatting, then timed out during reference validation after
60 seconds. Running the reference check separately covered 337 LLP
documents and 2,305 references in 60,877 files with zero errors and
zero unchecked references.

## Reproduction at the second audit revision

The independent audit confirmed three complete rows on 31a620780c.
It found no different answer and no surviving seed. Before the changes,
a standalone K run failed on the Apple revision vendor, and the archive
validator succeeded when given a deliberately unrelated compiler pin.
The [audit response](AUDIT-RESPONSE.md) records the corresponding
controls. The lead's revision file and engine API types are now direct
copies from that revision. The base text matched the newest snapshot.
The resulting standalone replay passed 130 cases on all four backends.
Lean verified 102 functions in both runs. The total grew from 153 to 154. Lean approved 491/836 sites, up from 485/826.
The four extra residual checks follow the change of provider code.

### Captured text and parked events

The adapter queried field hints after capture had already established
that text was secure. Counting the query in both disposable fixture
copies showed an extra call on the third of five inputs. K now decides
whether capture settles the result. Only the uncaptured, valid text case
asks the producer for a privacy hint. The five query counts match stock.

During a captured dispatch the old adapter retained a Rust Vec of posted
events. The new K queue takes ownership of that input before dispatch,
appends the callback's events in FIFO order and lends the result for
restoration to CoreEngine. An empty transfer skips the second owner.
The engine and its callback still have their original Rust types. The
engine boundary allocates a return vector and reconstructs owned strings.
The second owner adds packing, allocation and decoding cost. An input
with text, a press and a callback posting Back compares the restored
order. Corrupting the first text byte on return from K initially left
the parked value unchanged. This control now distinguishes both a
regular queue read and the restored parked text.

### Borrowed revision rows

The lead's apple_revision_loan takes a catalogue of address and length
pairs. The image consumer now lends this catalogue from the live typed
Revision and lets K select the header and row request. A fixture checks
pointer identity within each arm and compares the counts. The native
build has 66 defined positions and two probes just beyond the array
range and at u32::MAX. Changing one completed K loan initially had no
effect. It now changes exactly the corresponding count. The additional
borrowed view costs one stack catalogue and a pass over the table kinds
per read. No isolated timing was taken for that path. This protocol
does not return the producer's borrowed Snapshot or a scoped
Session<CoreEngine>. Both Rust source rows remain partial.

### Performance and adoption

The [second audit measurements](oracle/audit2-paired.json) use the same
eleven rotated triples, optimized measured crates and Rust repeat.
Each ratio is the median of the paired elapsed-time ratios. The middle
95% of 50,000 bootstrap resamples uses Python Random seed 3214567,
workloads in table order and the K ratio before the repeat. RSS is
process peak bytes, a single measurement per export arm and median of
eleven integrated measurements. Times are medians in milliseconds.

| Workload | Rust | Mixed | Mixed / Rust | Rust repeat / Rust | Rust RSS | Mixed RSS |
|---|---:|---:|---|---|---:|---:|
| 100 snapshot exports | 5.314 | 25.558 | 3.76 (3.24–6.35) | 1.11 (1.01–5.16) | 3,244,032 | 3,145,728 |
| Queue at capacity | 181.700 | 199.396 | 1.01 (0.88–1.28) | 0.91 (0.82–1.20) | 42,598,400 | 42,401,792 |

This was a loaded host, with mutation workers active. One Rust queue
sample reached 1.57 seconds. The export measurements show substantial
regression. Queue parity remains unresolved. Keep shipping Rust and
profile the event conversions in the separate optimization pass.
No language change is proposed for this reuse of the queue or loan
interface. No panel was convened under the lane restriction.

### Second audit checks

A clean export from the Git index passed the full audit using the existing
offline build cache. The [results](evidence.json) include 21 rejected
archive changes and 438/440 refusals on the current pin. The two survivors
are equivalent. All 55 discarding controls were rejected. The normal and
small-loan paths each matched 125 observations. The separate shared
descriptor test covered a short output, a zero address, boundary
ordinals and a u64 count above u32::MAX on the three native and Pilot
test arms. The identity fixtures now require the K header operation.

The repository wrapper passed its budget scan but timed out after 60
seconds during budget tests. Standalone runs passed 22 budget tests,
issue formatting and 2,475 references in 337 LLP documents across 74,411
files. Reference validation reported zero errors and zero unchecked.
