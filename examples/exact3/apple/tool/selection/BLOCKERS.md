# Apple tool selection

## Friction

The K boundary for callbacks is a cursor and an explicit reply.
The port uses at_selection_style_visit with a three-word cursor and
an accepted flag where the source takes a predicate. A synchronous
borrowed callback would remove the resume protocol. This is the
documented function-parameter limitation in WORKAROUNDS.md item 15.
No compiler change is needed for this implementation.

## selection_tests.rs holds back 1,473 lines

The missing capability is inspection of the real release-linked
objects. The 41 active macOS tests and both Linux registry inputs
already run against K. The two list forms in
[the minimal K case](repro/selection_tests.lsrk) end at the exact
ordered names passed to the Linux registry. Only a Linux release
link with section collection and nm can establish which symbols
survived in the executable. The macOS checks also inspect archive
members, constructors and linked driver sizes. One of them builds
an archive without a selection call. A K prediction of symbol
presence would bypass the assertion.

The existing paired controls in ../archives.json show two Canvas
builds stopped at apple/inputs/captured.rs:728 with E0308 and a
session build without the requested static archive. These controls
predate this run. They describe missing host artifacts, with no
unsupported K construct. The group does not own those builds.

## clock_selection.rs holds back 326 lines

The missing capability is observing a built Apple product on the
target platform. The four plan queries run through K. The host still
needs the release link map and xcrun llvm-nm output, then execution
in an Apple simulator to observe reply, continuation and clock
behavior. The first two runner lists in ../clock-archive.json are
empty for both stock and linked builds. At line 84 Rust requires
exactly one qualified runner for each product. The
[minimal K case](repro/clock_selection.lsrk) checks the recorded
empty result and the count and spelling boundaries. Neither
simulator test ran. One opens a TCP listener and simulator creation
also writes outside the lane.

From selection, source the lane environment and ../oracle/environment.sh,
then run `python3 -B repro/host_inputs.py`. It joins the production
row and key functions and the base search routine in scratch. It
also checks both recorded lists on both sides before running the
two K tests. Passing these tests reproduces the boundary. It does
not establish successful linking or simulator behavior.

## Integration and host scope

The stock ignored suspension case at suspension_selection_tests.rs:72
reports missing header and Swift registrations for clock, request, app
call and image. Six inputs are in the replay. No registry rule changed.
The Apple library test that sends SIGTERM to PID 1 is excluded by the
lane fence and the lead instructions. No process outside this lane was
targeted.

The lead recorded three failing macOS archive tests and the missing
runner symbols at clock_selection.rs:84 on both builds. See archives.json
and clock-archive.json one level above selection. One case requires the
Linux release linker. The other two clock tests require a simulator,
including a listener for one test. They cannot run inside the lane
with the given host and network restrictions. Plan and row inputs are
replayed independently. No whole-file credit for these two files.

The first stock exact-macos run failed at navigation_insets.rs:60 with
main.swift:2895, Precondition failed: only the resting offset is due.
It runs an AppKit Swift snippet. Keep this outcome even on a clean retry.

## Recorded outputs

* stock-library.log and linked-library.log at ratchets_tests.rs:119
  both include “Swift has 23066 lines, ceiling 23000”. Each reports
  “FAILED. 423 passed; 1 failed; 43 ignored; 0 measured; 1 filtered out”.
  This source and the ceiling are outside the selection group.
* For both explicit suspension runs the diagnostic at line 72 is
  `[("clock", true, (false, false)), ("request", true, (false, false)), ("app call", true, (false, false)), ("image", true, (false, false))]`.
  The identical six input plans are compared even though this one
  ignored Rust assertion fails.
* The two prior Canvas archive failures report “error[E0308]:
  mismatched types” at apple/inputs/captured.rs:728, CoreDrawing
  versus CoreEngine. The session release failure reports “Cargo
  reported no static archive for exact-apple-session”. The clock check
  reports “clockless-vector links a clock-capable or unqualified runner”
  and the same for clockless-image-list. These outputs come from the
  lead's paired archive receipts. Their test hashes still match.
* The first stock dependent finished 127 passed, 1 failed and 77
  ignored. A repeat of just its unmodified navigation binary gave five
  passes and the same failure. The selection replacement passed 128
  with 77 ignored. The Swift probe concatenates fixed host sources and
  runs xcrun swift. It does not invoke the Rust selection interface.
* The first two npm checks stopped at “LLP references and metadata:
  spawnSync python3 ETIMEDOUT” under the 60-second budget. Running the
  reference scan alone returned 0 errors and 0 unchecked. The unchanged
  npm check then passed in 36.81 seconds.
* A first scratch join reported “LSR0102” for the missing base_compare
  declaration. Restoring the existing provider gave 33 passes. The
  first mutation sample accepted the wire length change and missing
  rectangle width. Both now fail the comparison. The initial drawing
  audit was invalid after “expected exclusive upper bound '..<'” and
  “TimeoutExpired(['./trial'], 9.998122208)”. The <= offset change
  survived. The test now checks progress directly and the repeat
  rejected 186 of 186 without a timeout. These were test harness
  findings. They required no change to the compiler.

Full current logs are in scratch/target/at_controls/selection. Prior
coverage, unfinished mutation runs and historical errors are retained
in selection/oracle/previous.json.

A fresh isolated stock build of exact-macos subsequently passed all
128 active cases, with 77 ignored in 14 suites. The test name and
outcome hashes agree with the linked build. The first comparison
reported a dependent mismatch and remains recorded as failed.
Reprocessing the complete test lists separates identical test names
from the initial difference in outcomes. The cause of the intermittent
AppKit assertion is unresolved.

## Update 7 control

The pre-change stock exact-macos run passed 128 active tests. The
linked run passed 127 and failed
appkit_navigation_scroll_keeps_native_range_and_indicator_clearance
at navigation_insets.rs:60. The full linked repeat failed there too.
Both reported main.swift:2895, “only the resting offset is due”.
This reverses the side of the disagreement recorded before the
rerun. See oracle/baseline.json and oracle/pre-steer.json. Neither
failure is suppressed. This fixture runs Swift host code and does
not call the selection adapter.

Two repository runs reported “LLP references and metadata:
spawnSync python3 ETIMEDOUT” at 60.01 and 60.02 seconds. The direct
scan reported 337 documents, 2,371 references, zero errors and
zero unchecked. The unchanged gate passed in 51.28 seconds.

The revised adapter reproduced the dependent discrepancy in its
first comparison. The full command returned 1 with
`RuntimeError: {'dependent': ['passed', 'failed', 'exit', 'failures', 'outcomes_sha256']}`.
The failure output is retained in evidence.json. The unchanged
fixture runs a Swift run loop for 0.2 seconds and checks for one
reported position. A subsequent pair of complete dependent runs
passed 128 cases each with 77 ignored. The test names, outcomes and
the five input source hashes match. See oracle/paired.json. The
cause of the intermittent failure is unresolved.

The new K cases hit LSR1003 when a test borrowed an empty slice of
the count table and then changed the table before its last use.
The test now borrows a separate zero-length loan. A typed empty
slice literal would avoid that extra local. The draft key probe
also failed inside a test fixture when it supplied an unknown key.
It now substitutes a valid key of the same length. The detector
requires a changed answer and rejects a panic.
