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
scene types and row matching, and base snapshot 006 text. The check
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
| Apple entry and session plumbing | entries.lsrk and session.lsrk select outcomes and next operations. Real Rust constructors, private stamps, native payload types, carrier selection, callbacks, loader and consumer operations remain. The original code retained by the assembly scripts is also Rust. |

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

[observed] The [evidence file](evidence.json) records rustc 1.100.1,
compiler and source pins, commands and counts. The portable program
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

## Final paired baseline

[observed] After integrating the K matcher and text admission, the
[final 11 pairs](oracle/final-paired.json) gave the following results.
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
