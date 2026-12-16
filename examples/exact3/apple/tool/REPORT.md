# Apple tool lead handoff

The crate remains **below rung 3**. The 34 groups partition all 274 Rust
files. Catalogue, dialogs and forms are done at rung 2. The lead retains
navigation with two partial rows. The other 30 groups are open and ready
under the single-writer manifest. See [GROUPS.tsv](GROUPS.tsv) and
[aggregate.csv](aggregate.csv) in examples/exact3/apple/tool.

| Highest rung | Files | Rust lines |
| --- | ---: | ---: |
| 0 | 169 | 76,749 |
| 1 | 4 | 1,523 |
| 2 | 101 | 39,394 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |
| Total | 274 | 117,666 |

By status there are 29 complete files with 10,936 lines, 64 replayed
test paths with 23,224 lines, 12 partial paths with 6,757 lines and
169 untouched paths with 76,749 lines. Each path belongs to one writer.
The aggregate is a generated view. No path receives extra credit for
appearing in a combined build.

## Current checks

The Exact3 archive is fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
The compiler pin is 3214567e49a7c269f30b969994aa3e2fde1541a2.
The restored binary and checker hashes are recorded in the new receipts.
The frozen types digest matches PLAN.md. Inventory verified every path,
line count, group dependency and landed coverage assignment.

* Navigation has 18 files and 5,223 lines at rung 2. Sixteen test paths
  have replayed inputs. Two helpers or cases still require live results.
  The fresh Rust comparison and isolated build with an absent Rust tree
  each passed 2,206 per arm on optimized native, ASan/UBSan, Pilot and
  Wasm32. The helper, scroll, phase, plan, sheet, controller, fixture and
  paint suites passed 118, 74, 1,358, 3, 93, 96, 66 and 398 respectively.
  See navigation/evidence.json and navigation/oracle/recorded-build.json.
* Ten bounded mutation sweeps rejected 385 of 392 changes. Seven equivalent
  changes are explained in navigation/mutation-survivors.tsv. No timeout
  counted. The first paint sweep missed a dimension fault. Exact-size
  malformed shapes now catch it. Earlier helper misses and their controls
  are recorded in research.md.
* The native and Wasm graphs include 537 sources from 17 groups. Lean
  approved 17,658 sites and retained 9,727 checks per target. Five Wasm
  smoke calls passed with 985 exports. The records check edited 97 records
  with 646 fields. All 201 interface checks in 98 suites passed on both
  targets. The second graph reused matching native reports from the first
  run. It rebuilt the Wasm suites. The recipe, entry and lock suites passed
  40, 65 and 36 each. See joined-navigation.json.
* Stock and linked navigation targets each passed 13 tests and ignored
  51. The linked exact-macos library passed 13 and ignored one. The
  unmodified size check failed in both builds at ratchets_tests.rs line
  119. Both Cargo calls exited 101. The integration driver exited 1.
  See navigation/oracle/linked-navigation.json for full output.

      Swift has 23066 lines, ceiling 23000; reduce its source

* The broader Apple tool runs each passed 419 tests, failed five,
  ignored 43 and filtered the signal case. Stock and linked Cargo
  exited 101 and the driver exited 1. Both had the same failures.
  The framework fixture lacked the simulator SDK. ChronoBounce,
  Darwin overflow and Plant Life lacked Metal. The fifth failure
  was the Swift ceiling. Libtest output matched after removing
  process IDs and elapsed times. One Metal scratch path contained a
  different process ID. See navigation/oracle/linked-libraries.json
  for the complete named failure blocks and compiler errors. This run
  used the selection, hook and catalogue store adapters. All 13 enabled
  navigation and 13 enabled macOS library tests passed again.

      xcrun: error: SDK "iphonesimulator" cannot be located
      ld: library 'System' not found
      xcrun: error: unable to find utility "metal", not a developer tool or in PATH

* The repository check passed 22 budget tests, issue formatting and
  2,475 references across 337 LLP documents. I left the npm update
  notifier enabled on its first run. It issued an unauthorized GET for
  npm version metadata at registry.npmjs.org outside the Cargo exception.
  No package was installed. The log entry is in the lane's BLOCKERS.md.
  The final check uses offline mode with update notifications disabled.

The final 21 paired extraction samples measured medians of 344,541 ns in
Rust and 27,087,916 ns in K per 300 calls. The paired median increase
was 7,568 percent. The repeated Rust control fell 4.35 percent. Rust
requested 1,590,100 bytes in 900 allocations and the K adapter requested
522,500 in 300 with exact preflight sizes. This measures the extraction
path alone. Keep shipping Rust. See navigation/oracle/pairs-final.csv.

## Remaining work and blockers

* Seventeen groups have no landed coverage at this revision. They own
  148 files and 64,755 lines. They are sources, capture, windows, swift,
  distribution, prebuilt, origin, core, link, publication, products,
  measure, access, appearance, typography, fields and lists. Another
  21 untouched files belong to selection, catalogue_inputs, devices,
  canvas and admission. Their writers retain those paths. The remaining
  partial production paths need host handling and provider integration
  in canvas, catalogue_inputs, packages and devices. The packages tests
  also need simulator and native framework coverage. Full substitution
  depends on those implementations and adapters landing.
* Navigation needs an actual UIKit reference height and live label and
  screenshot completions. The restored Command Line Tools lack the
  iphonesimulator SDK. The installed Xcode refused to run before license
  acceptance. The pinned compiler lacks the aarch64-apple-ios device
  libraries. A live lease or resident service would cross the workspace
  boundary. No device or license action was taken. The signal test
  attempts to terminate PID 1 and a second PID the lane did not start.
  It remains excluded.
* Earlier checks also recorded an iOS resident diagnostic mismatch,
  Canvas type and session archive build failures, and a Linux linker
  requirement. Ignored suspension, clockless runner and compiler
  environment assertions failed. Four forms anchors were absent in the
  original fixtures and K matched the original refusals. See BLOCKERS.md
  at the lane root and the historical evidence below for individual
  diagnostics and host context. These were not counted as new passes.

The next integration step is to join newly landed writer groups and
repeat the original tests once the required SDK, isolated services and
upstream fixes are available. The earlier running-check notes below are
historical and do not describe additional current verification.

## Historical checks and handoffs

The following entries retain their original merge, compiler and ownership
context. The aggregate above and aggregate.csv give the current totals.

After merging 549c1a092f, 216 paths and 96,645 lines remain at rung 0.
Rung 1 has 11 paths and 4,385 lines, one complete and ten partial.
Rung 2 has 47 paths and 16,636 lines, 17 complete, 23 replayed and seven
partial. Rungs 3 and 4 remain empty. The 17 partial paths total 9,392
lines. See aggregate.csv and SEAMS.tsv. All six cases of image_hit_selection_tests.rs and both
cases of registry_selection_tests.rs are replayed. Both account tests
and the six border inputs ran through K in the joined archive. All six
suspension inputs were replayed with the baseline failure below.

## Current checks on 335a4d45

The 12-group archive now builds 328 sources with 13,188 approvals and
7,672 residual checks. All 97 frozen records remain editable. The
previous six-group joined archive passed 169 tests across seven filters,
including 11 original catalogue store tests. The two graphs have separate
results. Earlier, the combined archive included 238 sources. The later spelling build passed 4,994 selection checks per native arm and on Wasm. Lean approved
8,279 of 13,265 joined sites. The five linked filters passed 158 tests.
See targeted_names in selection/evidence.json.
The separate controls check matched 240 vectors and 127 plans per
target, one million generated events and one million handler lists.
It rejected all nine directed changes, 87 of 88 automatic changes
and six adapter bypasses. The sole survivor extends an unused buffer.
The hook filter passed 52 tests. The dependent library passed 13 with
one ignored. See evidence.json. These counts do not establish rung 3.

Across 21 alternating pairs of 920,000 predicate calls, median Rust
time was 1.283 ms and median K time was 1.499 ms. The median paired
difference was +16.75%. Neither arm recorded a host allocation.
C-internal allocations are outside this measurement. See
benchmark-update6.json and oracle/pairs-update6.csv.

## Earlier runs and integration details

The 513a16a27 retry after restoring the label helper built 185 sources.
The selection, macOS, account and label filters passed 125, 13, 13
and one test. The combined command still exited 1. The unmodified
ratchet control and the linked tool both reported “Swift has 23066
lines, ceiling 23000; reduce its source”. The linked tool passed 420,
failed five and ignored 43. The dependent passed 122, failed six and
ignored 77. Swift loaded _DarwinFoundation1 from two spellings of the
same module cache. Resolving the group work path before invoking Cargo
removed all ten additional failures. The same checks then passed 424
tool tests and 128 macOS tests, with 43 and 77 ignored. Only the tool
ratchet failed on that retry. The symbols guard still reported
“RuntimeError: stale evidence mutations.json” on the old compiler pin.
See merge-retry-update5.json for both diagnostic commands, the control,
failed test names, the retry and the following clean 186-source build.

The 180-source archive now decodes app_sources directly in K. I compared
14 valid images, including one with 13 source names, and 91 rejections
across nine error categories. The first Wasm run stopped at
laser_test_at_selection_952 because heap growth detached the runner's
memory view. A fresh view after every call passed on the same binary
and in a full rebuild. The first bypass run stopped on an unexpected
success in unwrap_err. Reporting the bad answer before the assertion
lets the probe verify the mismatch and the exact assertion failure.
The Rust harvest matched again. All 97 bypasses were rejected.
The separate 151-source merge build passed all four build commands.
npm run check passed 22 tests and the issue and reference checks.

On 91ed8193 the fresh Rust harvest matched 3,825 selection vectors.
The 3,830 checks per arm, 96 refused bypasses and four Rust filters
passed. Both tool binaries kept the same SHA-256 throughout that
comparison. See targeted_uikit5 in selection/evidence.json. The new
controls run matched 240 vectors, all 127 plan fixtures and two million
generated cases. It rejected nine directed changes, 87 of 88 automatic
changes and six adapter bypasses. The original hook and macOS library
filters passed 52 and 13 cases. The broader runs below retain their
original compiler scope. The latest full check still failed diagnostics
on the label link, after 128 macOS passes, and reproduced the Swift
ceiling in both tool runs.

The compiler changed from 9d7587d8 to 91ed8193 during the first
0b618a2e6 combined check. Its mixed results are excluded. The initial
new-pin build failed the Lean cutpoint check on base_scale10. See
oracle/repro/rem.lsrk. The small example and the unchanged joined
sources passed after the installed Lean checker changed at 09:20:11
Pacific. The 151-source build approved 5,328 of 8,481 sites.

The diagnostics macOS retry passed 128 cases, ignored 77 and failed
none in 14 suites with the SDK override removed. In a disposable
overlay, invalidating the Cargo build script on DIAG_ROOT changes
also fixed the label link. The one test reported six calls to each
of three K functions. This isolated check reused the earlier 9d7587d8
archive after the new Lean gate stopped its rebuild. The group has since added the DIAG_ROOT rebuild directives.

Merge 74a884c05 built all 136 production sources with 5,115 of
8,111 check sites approved. Diagnostics reports the same Swift ratchet
failure in its Rust control and linked suite. The latter passed 424,
failed one and ignored 43. It checks the TERM arguments and uses
signal zero to query permissions and existence in the process test.
The earlier lead run excluded that test. Neither run establishes rung 3.

The next coordinated run inherited macOS 26 in a Swift navigation test
that uses a macOS 27 override. It passed 127 macOS cases, failed one
and ignored 77. navigation_insets.rs:60 reported “method does not
override any method from its superclass” for beginDraggingSession.
The same test executable passed with SDKROOT unset. With SDKROOT
unset the diagnostics native replay instead failed in ld64.lld on
arm64e.x1. The root checker now clears the compatibility override for
Cargo test executables on this host while keeping it for Laser.
The six navigation tests passed on rerun. The original failure stays
in merge-failures.json as a diagnostics exit of 1. In that run symbols
passed 571 replays per target and selection passed 3,758 per target.
The selection probe rejected 93 bypasses. The joined library filters
passed 125 tool cases and 13 macOS cases.

The scratch runner for targeted comparisons printed the current test
results but reused an earlier JSON summary. A direct comparison with
the printed records matched all fields in both summaries for each of
18 runs from box through origins. The runner now writes and checks
fresh summaries on each run.

The first four-group join failed at line 3029 with “mixed indentation”.
The scratch join now converts leading pairs of spaces to tabs. The
100-source native archive built with 3,115 Lean approvals and 1,748
residual checks. Both new groups also passed their own build commands.
Diagnostics passed 46 native replays. The first symbols run failed to
link against macOS 27. LLD reported “unknown architecture” in
libSystem.tbd at 4:20 for arm64e.x1-macos. Propagating the installed
macOS 26 SDK fixed the link. The original symbols checker passed
one Rust test and 275 native and Wasm replays each. The first joined
command returned failure for symbols. The other three groups and both
joined library filters passed in that run. The full rerun of
./check.sh joined passed all four groups on 103 sources. That run passed 3,219 selection replays
on each target, detected all 84 bypasses and passed the 125 and 13
library cases. The later merge check in merge-check.json includes the
Canvas entry wrappers, presentation policies and diagnostic retries.
All four groups passed on 117 sources with 3,737 selection replays
per target and 89 detected bypasses. Both
library filters again passed 125 and 13 tests.
The later native catalogue check adds 306 inputs, with 86 positive
and 220 negative results. A synthetic Boolean initially used the numeric
operand width and caused the oracle to report Malformed at pc 2.
Separate Boolean and numeric inputs now exercise both widths.

Compiler 9d7587d8 passed the 151-source build, controls, shared imports,
targeted selection replays and joined library checks below. The latest complete
sweep on this compiler covered the 64-source archive. It passed 1,734
selection replays per arm, rejected all nine directed mutations and
2,750 of 2,771 automatic mutations, and rejected 72 adapter bypasses.
The other 21 mutations preserve the result. The newer targeted runs
use separate entries in selection/evidence.json. The broader host tests were repeated on 9d7587d8. The old 59-source sweep was stopped when
the compiler changed. No mixed run contributes to these totals.
The first new full run stopped at the generated helper with E0425
and E0422 for KindRefusal. The helper now includes the harvested type. The generated comparison
then passed alongside 1,623 vectors and five private checks. The 84-source
results add 106 vector and promotion cases, 192 box transform cases and
106 drawer rosters. K matched all 26 accepted results and 80 rejections.
The initial comparison excluded the text of parser errors. A further 94
Canvas inputs exercised the roster request and the typed result. Of these,
41 requested the worker and six emitted GPU warnings. Another 24 cases
checked the drawing worker's request order and target. Twelve included
build failures. The tests replayed host effects. Eighteen fetch cases and
15 final-result cases covered command status, stderr and error composition.
The linked original Canvas colour case also passed. Both pan tests passed.
The comparison covered 48 plans with 142 sites for each product, one
style table with 257 entries and two more box transform plans. The 488
admission cases covered 2,730 sites twice. Both modes excluded 578 SVG
sites. Tier 2 added 260 glyph conflicts, 20 inside excluded subtrees.
For 199 handle inputs, K matched all 121 transform and 16 height
diagnostics in order. A separate pan sweep rejected 94 of 95 changes.
The remaining change failed after a new 32-byte boundary test.
For 70 plans in four product and tier combinations, K issued 4,016
stamp requests and emitted 1,380 ordered style, pan and handle refusals.
The new transform cases exposed a mismatch for a malformed byte
after a completed NativeProps. K now submits the successfully decoded
prefix to the gesture evaluator, preserving the earlier result. The
expanded set has 212 transform cases and 115 rosters. The old transform
sweep left 20 of 249 changes undetected. The new tuple visitor left 14
of 193. Two old mask expressions have changed. Of the other 32, the
expanded comparison detected 11. The other 21 were retained for the separate review below.
The first adapter probe looked for three Rust helper names at the ABI.
The corrected probe checks the actual K entry points. The
worker and drawing sweeps rejected all 106 and 172 changes respectively.
The initial roster decoder detected 212 of 228 changes. A single
visitor now handles decoded tuples and diagnostic retries. All 106
payloads matched the reference including the full error bytes. The
generated helper first failed with E0425 for Plan. Importing the
harvested plan type fixed it. The rerun matched another 2,197 payloads,
including the prefix and byte position of all 2,163 errors.
Across 11 plans the selector dispatched 10 of 44 application calls and
all 22 resident calls. Five directed changes to the entry, parser and
selection cases were rejected. The first scratch script requested a
missing source fragment for the fifth change. The corrected script
repeated all five and required each to compile before comparison.
The repository checks also passed on the decoder commit.
The initial drawer sweep rejected 330 of 353 changes. The diagnostic
writer rejected 154 of 192. The expanded suite now includes 138 Canvas
selections with 65 roster requests and 40 colour refusals, 123 raw
rosters with every shorter diagnostic length and 213 transform cases.
The earlier sweep counts have not been applied to these new cases.
Reapplying 87 previously missed changes to the expanded comparison
produced 37 value mismatches. Of the remaining 50, the survivor table
gives the reasons for 48 equivalent changes. The two others failed
after adding a skipped instruction before a decoding error and a
successful roster diagnostic with an empty scratch buffer. Both
changed programs compiled and returned 1. The unchanged program
returned 0. With the 214th transform case, all 3,759 replays on
each target passed. The 136-source archive passed all four filters
with 125 tool cases, 13 macOS cases, 13 account-origin cases and one
plain-label test covering six style inputs.
Seven collection fixtures crossed with all three archive modes added
21 comparisons. The first harvest assumed every envelope would decode.
The mapped fixture instead reported ProductLinks. The corrected harvest
records five successes, that refusal and the paged FormatDigestMismatch.
It uses the development reader separately to check all seven plans.
The first joined comparison failed with E0425 for at_origin_recipe in
the extracted registry constructor. Including the linked helper fixed it.
The account_origin_tests filename initially matched zero tests. Using
build::account_origin::tests:: passed all 13 original tests through the
same archive in addition to the two main filters.
The standalone origin sweep rejected 111 of 116 mutations. The
remaining five preserve every constructor mask and length byte.
The filter and presentation expansion passed 3,804 cases per target,
94 bypasses and four Rust filters (125, 13, 13 and 1). The first adapter
install raised ValueError while looking for a Rust foreground_blur
definition. Appending the new helper separately fixed it. The expanded
suite has 335 catalogue cases and 5,432 style requests.
The theme and metric comparison initially missed ten neutral-only
header metrics. A zero Web cell now means unset. A first indentation
error failed with LSR0102 for value. The corrected 150-source archive
passed 3,816 checks per target, 95 bypasses and all four Rust filters.
The expanded cases detect nine of the 17 missed presentation changes
from the earlier 166-of-183 sweep. The other eight are documented.
The six-test navigation_insets filter passed separately. The first
0b618a2e6 diagnostics run still failed the override. Both groups now
choose their own compatibility SDK, so the lead only passes AT_SDKROOT.
The diagnostics label test also failed with eight undefined selection
symbols. Cargo retained the standalone search path when DIAG_ROOT
changed to the joined archive. The symbols group passed 575 replays
per target, then rejected stale mutations.json. Its two evidence files
name the earlier source. LEAD-NOTES.md lists both requests.

The 151-source UIKit comparison used the previous diagnostics and
symbols inputs from 74a884c05. The first native comparison trapped on
a field shorter than the border_ prefix. The guarded comparison passed
3,830 checks on each target, rejected 96 bypasses and passed all four
Rust filters. Its 444 style cases compare all 256 style bits across
6,504 requests, including 3,046 ordered refusals.
The first classifier covered 4,016 style requests, matching 2,842 positive
answers including 398 outside the basic UIKit catalogue. The joined
probe called the classifier 560 times. The initial build reported
a missing return type and then read-only slice writes. Explicit helper
return types and an edit qualifier per mutable loan fixed both errors.
The wider run included 5,336 style requests. K parsed 620 accepted
presentation bindings and matched 72 planar rotations. The first
projection stopped at an internal blank line and gave LSR0105 in the
two decimal inverse functions. Keeping complete declarations fixed it.
The enlarged native C comparison exceeded the Mac stack and exited
139. Splitting it into a function per style case fixed that at the
default stack size. The full replays then passed on native and Wasm.

* All 97 shared declarations and their 646 fields passed across modules
  on three native arms and Wasm. The 237-file joined archive had 8,244
  approved and 4,957 residual Lean sites. In that overlay, 125
  Apple tool tests passed with 6 ignored and 13 macOS library tests
  passed with 1 ignored. The filters cover selection and Swift hooks.
* Selection passed 4,615 differential vectors and five private checks
  on each native arm and Wasm. Lean approved 6149 with 3956 residual in the
  library and 85,274 with 25,565 residual in the Wasm tests. All 106 adapter
  bypasses were rejected. Four role queries agreed on a million generated
  expressions. The 378 style cases each exercise eleven queries. The standalone
  style sweep rejected all 271 changes. The grid sweep rejected 45 of 48
  changes. The other three encode the same fixed
  length. See selection/mutation-survivors.tsv.
  The generated comparison passed one million
  typed plans. The base 006 registry refresh passed. The corrected
  generator also checked one million symbol lists and one million
  Canvas manifest and colour queries. A separate million generated
  link scans matched every output and 864,472 account consultations.
  The exhaustive comparison matched 4,608 valid row sets. All 52 row
  mutations failed. Twelve additional cases rejected five missed link
  changes. A sixth mutation originally stalled and was stopped. It failed
  by value on rerun. These targeted checks extend the last recorded
  combined run. The base 005 sweep subsequently rejected all 286 link changes without a timeout.
* K emitted 703,496 C header and Swift string pairs and 296,504 errors
  matching Rust. Of 242 registry mutations, 235 failed at first. Two
  further writes failed on retest after moving the length store. Five
  changes are equivalent. All 493 native and Wasm replays passed again.
  The later 1,072-case join and generated comparison include that change.
* The 240 oracle vectors passed all three native arms and Wasm. A further
  127 plan cases passed on all native arms and Wasm with borrowed and
  materialized storage. One million generated individual events and one
  million handler lists matched the untouched Rust methods.
* Lean approved 30 sites with 14 residual in the library, 951 with 60
  residual in the plan graph, and 501 with 14 residual in the Wasm test
  graph. The private Wasm plan replay has 1,083 approved and 60 residual.
  These graphs share code.
* The checks rejected 87 of 88 automatic mutations, all 9 explicit
  mutations and all 6 adapter bypasses. The surviving mutation adds
  a third, unused word to a private two-word cursor.
* All 52 Swift hook tests and both date-picker tests passed with the
  overlay. The full default exact-macos dependent passed 128 with 77
  ignored. This includes its 13 library passes and one library ignore.
* The 21-pair repeated predicate workload measured Rust 1.209 ms and K
  1.458 ms per 920,000 calls. Median paired change was +19.10%.
  Both host allocation counters were zero. They exclude C allocations.
* The repository gate passed, including 22 budget regression tests.
  See evidence.json, integration.json and research.md for scope, commands,
  the original baseline, the additional probes and corrected failures.

The older 38-source refresh failed in both macOS overlays with
"path must be shorter than SUN_LEN" at resources_tests.rs:136. Each
had 12 passes, 1 failure and 1 ignore. With a shorter temporary path
each rerun passed 13 and ignored 1. The original failure is preserved
in research.md. The later 40-source combined check on base 005 passed
with 37 selection bypasses rejected, 374 replays on each arm and the
same 125 and 13 library passes. The base 006 registry check then passed
on 41 sources and 493 replays per arm. It rejected 38 bypasses, nine
directed changes and 1,328 of 1,337 automatic selection mutations.
All nine equivalents are documented. The earlier full 46-source
check passed all 1,072 replays per arm, rejected 55 adapter bypasses
and refused 1,899 of 1,913 selection mutations across 16 units. The
remaining 14 are equivalent. Newer targeted results appear alongside
the complete sweep in selection/evidence.json.

## Blockers and remaining coverage

* Explicitly enabling the ignored suspension test failed on both stock
  Rust and the joined adapter at suspension_selection_tests.rs:72.
  Each run had 0 passed, 1 failed and 467 filtered out. The result was

      suspension registry (expected, header and Swift): [("clock", true, (false, false)), ("request", true, (false, false)), ("app call", true, (false, false)), ("image", true, (false, false))]

* The Apple tool library passed 423, failed 1, ignored 43 and filtered 1.
  The pinned unmodified Rust baseline also failed with "Swift has 23066
  lines, ceiling 23000; reduce its source". The lane cannot execute the
  test that sends a termination signal to PID 1.
* The exact-session-ios library passed 44, failed 1 and ignored 38.
  Its replacement compilation test expected a captured-input recovery
  message and got a forma-unreadable OS error with a local path.
  The update 4 refresh first had two extra failures. Clearing the stale
  carrier dependency fixed the duplicate exact-canvas paths. A shorter
  temporary directory fixed the iOS socket bind. Both reruns retained
  all original assertions.
* Both pan inputs reach K, including the product-specific conflict check.
  K classifies UIKit styles and emits the list in product and tier order.
  K owns presentation policy, theme classification and the Web metric
  value. K derives support flags from the scene lists and schema.
  The date-picker timezone case runs Swift alone. The other two test
  files depend on simulator XCTest or Swift with a live device.
* K dispatches both Canvas entry paths. The carrier build is an upstream operation. No live worker build is claimed. The scene
  catalogue uses a documented local K mapping pending its upstream port.
  K selects accepted SVG roots, marks their descendants and excludes
  them from text promotion. K also computes the typed collection
  facts. The typed link scanner receives separate columns for ordinary
  code and write arguments. K selects the columns and computes the flags.
  The coordinator can staff the remaining writers from GROUPS.tsv.
  No crate-wide rung 3 or independent review is claimed.

## Additional selection checks on 91ed8193

The conflict sweep rejected all 95 changes. The foreground blur sweep
rejected 77 of 83. After correcting a too-small scratch loan, a separate
retry rejected five more. The sixth preserves the one-row capacity.

The unmodified tier2_selection_tests.rs passed all 21 active cases and
the explicitly enabled app build. The first standalone command missed
gesture.h and abi/apple_tool.rs because I pointed AT_WORK at the parent
of joined. Pointing the build at joined passed both binary assertions
on the 3,921,312-byte Hello executable. No simulator ran. See tier2.json.

On 91ed8193 the same gesture benchmark measured 1.220 ms in Rust and
1.486 ms in K per 920,000 calls. The median paired cost was +21.85%
over 21 pairs. Neither arm recorded a host allocation. See
oracle/pairs-update5.csv.

The 513a16a27 join built 184 sources in five groups. Lean approved
6,558 of 10,398 sites. The diagnostics group's Rust control failed
its one selected test. Its overlay passed 424, failed one and ignored
43. Both reported “Swift has 23066 lines, ceiling 23000; reduce its
source”. The symbols ledger now records 19 replayed test cases.

The four-group development archive with the byte-level link query
passed all four filters (125, 13, 13 and 1). It matched 3,959 Rust
vectors and five private cases on three native arms and Wasm. It
rejected 98 bypasses. Among 28 good images, eight selected account
classification. The two entry points matched on all 91 errors. The
contract compiler refused the cookie fixture at source level. Replacing
the header references in a compiled plan let both decoders exercise it.
The separate 184-source build passed all five group build commands,
including four seed cases. The compiler and checker hashes were stable.

The first joined run after adding wire_links built 185 sources with
6,613 of 10,593 sites approved. Diagnostics stopped at
diagnostic_labels.rs:41 with E0425, “cannot find function stamp_inputs
in module views”. Its reference uses an older lead adapter. Symbols
passed 27 Rust cases, 620 replays on each arm and Wasm, 20 adapter checks
and 14 bypasses. It then reported “RuntimeError: stale evidence
mutations.json”. The source hash now matches. Both stored compiler pins
are still 9d7587d8. These failures remain separate from the Swift ceiling.

Restoring the Rust reference helper for diagnostics reproduced its six
original rows byte for byte. The wider Rust capture contains 3,983 rows.
The focused label replay passed all six cases on all three arms. The
carried-flag fault failed cases 0, 2 and 4. The lookup rejected 24
corruptions. The first local draft placed the helper after the generated
label table and failed its exact suffix check. Moving it before the
table preserved that check. A missing scratch selection directory was
also created before the clean capture.

The 185-source run is recorded in merge-failures-update5.json. The
controls, selection and seeds commands passed, all four linked filters
passed, and diagnostics and symbols returned 101 and 1 respectively.
On the diagnostics retry the macOS suites passed 122 cases and failed
six. Swift reported “module '_DarwinFoundation1' is defined in both”
for the same cached module reached through groups/diagnostics and
parents/run/groups/diagnostics. The second path was my temporary link
to the same target. The root now passes a canonical group target.

The ordinary registry byte entry passed the four Rust filters (125,
13, 13 and 1), all 99 bypass checks and 4,004 checks per native arm
and Wasm. The development archive used all five groups, 186 sources
and 6,633 of 10,631 Lean approvals. Compiler and checker hashes matched
before and after. The Rust capture includes 36 accepted images, ten
account decisions and four routers, plus 91 errors. The repository gate
passed 22 of 22 tests and its issue and reference checks.

The theme mutation sweep rejected 206 of 228 changes. New delimiter,
kind and offset checks rejected three more on replay. The remaining
19 changes and the reason for each are in selection/mutation-survivors.tsv.

The 201-source collection build approved 7,203 of 11,496 Lean sites.
All 35 envelope comparisons and 100 adapter bypass checks passed.
Admission covers the ordinary projected reader and account frames.
The account header and partition validation are local K until the
plan provider publishes decode_with_account.

The 203-source origin registry archive approved 7,291 of 11,733 sites.
The 4,058 vectors and five private checks passed on each native arm
and Wasm. The four Rust filters passed 125, 13, 13 and one case.
All 101 bypasses failed as expected. The first clock comparison
incorrectly selected a monotonic opener for served-products (670
bytes instead of 588). Reading the stdlib ID from the first operand
fixed that result. All ten accepted frames and 34 refusals matched.

The 204-source typed query build approved 7,312 of 11,805 sites.
All 4,111 checks passed on each native arm and Wasm. The Rust probe
refused 103 bypasses. The five unchanged Rust filters passed 125,
13, 13, one and six cases. The six additions include write arguments,
wakes, product order and account registration. Classification uses
fresh table loans without copying the upstream memoization state.

The 201-source combined retry in merge-collection-update5.json passed
the four original joined filters and 4,039 selection checks on each
target. The physical group directory fixed the Swift module-cache
conflict. The unchanged ratchet still reported “Swift has 23066 lines,
ceiling 23000; reduce its source” on stock Rust and the overlay.
The symbols group still reported “stale evidence mutations.json”.

The first SVG comparison disagreed on 120 of 265 cases. Fixing the
binding range offset removed all differences. The combined archive
initially failed with unknown SvgEllipse and SvgAffine. Joining the
two providers' declarations by union fixed both errors. The 235-source
archive approved 8,191 of 13,098 Lean sites. All 4,376 checks passed
on the three native arms and Wasm.
All 104 bypasses were rejected. The original filters again passed 125,
13, 13, one and six cases. These are targeted comparisons. The last
full mutation counts refer to the earlier snapshot identified above.

Of 73 UIKit catalogue mutations, 70 were rejected and three were
equivalent. No comparison timed out. Of 256 pinned schema fields,
17 begin with border_ and the shortest of those has 14 bytes. All three
heading labels already set bit zero. The scene table validator checks
both equivalence assumptions at harvest time.

The updated 235-source archive approved 8,212 of 13,142 Lean sites.
All 4,394 checks passed on three native arms and on Wasm. The SVG
cases grew to 283, of which 145 had accepted roots. The native
comparison and all 105 adapter bypass checks passed. The five Rust
filters passed 125, 13, 13, one and six tests. npm run check passed
22 of 22 tests and checked 2,092 references with no errors.

The combined 204-source check is in the typed_registry_rerun section
of merge-collection-update5.json. All five joined filters passed.
The diagnostics check passed 26 iOS and 128 macOS tests, with 77
macOS cases ignored. The same Swift ceiling failed on stock Rust and
on the overlay (424 passed, one failed, 43 ignored). The symbols check
again rejected stale evidence for mutations.json.

Four more collection fixtures exercise served order, composite keys
with and without mapped fields and the combined case. The updated
235-source check passed 4,414 tests per target, 105 adapter bypasses
and all five Rust filters. Removing eight unused Rust helpers first
produced E0432 in selection/canvas.rs, “unresolved import
super::scene_table”. Removing that unused import from the generated
overlay restored the build. No Rust test changed.

The typed link comparison used 52 admitted plans, including 16
collections. All 4,414 checks passed on three native builds and Wasm.
The first adapter build failed with E0425 for svg_roots. Restoring
svg.rs alongside the new converter fixed the omission. The pre-merge
archive approved 8,208 of 13,156 Lean sites, rejected all 106 adapter
bypasses and passed the five Rust filters. The diagnostics merge at
7ed7c602a is a separate combined run.

At 7ed7c602a the ordinary and collection wire readers now use the
plan provider's code units and account classification. See targeted_pro
in selection/evidence.json. The 4,415 Rust vectors include 56 typed
link cases and the two Linux-only registry inputs. All 4,420 checks per
target passed. The 237-source joined archive approved 8,242 of 13,199
sites and passed 125, 13, 13, one and six tests across the five filters.
The selection probe refused 106 bypasses. Both executable hashes were
stable. The Linux archive assertions remain untested.

The 50 unchanged mutation builds all passed with 208 disjointly
partitioned exports on the earlier 4,409-vector tree. Fault detection
is incomplete. The first svg_roots sweep rejected 186 of 241 changes.
The first stamp sweep rejected 282 of 432. Neither run timed out.
The post-provider npm run check passed 22 tests, issue checks and
2,123 references across 310 LLP documents.

The first label and clock extension ran while the compiler changed
from 91ed8193 to 335a4d45. Although it printed 4,604 passes for each
arm, those counts and the Lean totals are excluded from pinned
evidence. The publish helper piped shasum into cut, which masked its
failure. The new guard checks both executables directly. The partial
151-source mutation sweep was stopped at links.lsrk after the update.
Its completed controls comparison remains scoped to 91ed8193.

Update 6 also passed 97 cross-module edits and all 646 field checks
before and after the edits. Both the private provider and the
imports-only library root still failed in isolation. The previous
combined check exited with diagnostics, symbols and a changed
compiler. See merge-rollout-update6.json for the two Swift failures,
the stale symbols receipt and the excluded filter results.

The 335a4d45 rebuild after merging b6a8643bd passed every build
command for controls, diagnostics, symbols, selection and seeds.
The 237-source archive had 8,242 approved and 4,957 residual sites.
All 4,604 selection checks passed per native arm and on Wasm. Controls
passed 240 vectors and 127 plan comparisons per target. See
merge-build-update6.json. The first archive tests ran on a previous
joined build and remain outside this build-only result.

The three explicitly enabled macOS archive tests failed identically
on the unchanged Rust and 235-source linked trees. Two Canvas builds
failed at apple/inputs/captured.rs:728 with E0308, expected CoreDrawing
but found CoreEngine. The Hello session test reported “Cargo reported
no static archive for exact-apple-session” at selection_tests.rs:339.
The two receipts in archives.json include the diagnostic text, source
hash, joined archive hash and the actual build pin, 91ed8193.

The visitor and archive-input extension passed 4,620 checks per arm
and on Wasm, with 106 bypasses rejected and 158 joined tests passed.
A disabled clock adapter first triggered the expected mutation-clock
assertion before a mismatching row was printed. The probe now requires
the exact failure and a different answer row. The three visitor seeds
were rejected. The repeat stamp run rejected 363 of 432 changes and
left 69 survivors. See targeted_visit in selection/evidence.json.

The vector lowerer and the K SVG walker accepted 65,534 and 65,535
group children, then refused 65,536. Six changes to the cutoff, increment
and root exemption failed the native matrix. One million cases each
passed for typed plans, link scans, registries and accessibility roles,
plus 4,608 row sets and 2,197 presenter rosters. The generated checks
ran separately from the older 4,604-check full run.

The gesture extension retained all 4,615 earlier rows and added 48.
The first scratch attempt had changed the pools of 228 prior rows and
was excluded. The isolated inputs passed 4,668 checks per native arm
and on Wasm. Four sets of 32 synthetic provider masks also passed the
native matrix. The first linked fixture read failed at
selection.index("macro_rules! presenter") with “ValueError: substring
not found”. Taking just the static name table from the linked copy fixed
the probe. The original Rust still uses its complete catalogue. All 106
runtime bypasses were refused and all five linked filters passed 158 tests.
The structural check separately rejected 84 restored Rust bodies.

The application input extension matched 243 controls rows and 130
materialized plan comparisons on all three native arms and Wasm.
Hello and the date input have no gesture commit. The gesture app selects
one from 18 handlers. See app_inputs in evidence.json. These three
additional inputs do not extend the scope of the earlier mutation or
linked runs. The platform tests retain their previous status.

At 37f0442c4 the repository check passed 22 tests, issue format and all
2,172 references across 328 LLP documents, with no unchecked entries.

The first ten selection files completed under 335a4d45 on the frozen
4,604-check snapshot. All nine directed changes failed. The automatic
sweep rejected 757 of 761 changes. Four Canvas changes matched the
documented equivalents exactly, including occurrence counts. Two
increase unused array capacity. The other two change uppercase and
minimum width for a nonempty decimal number. See targeted_early_sweep6
in selection/evidence.json. Later files are outside this receipt.

## Link keys and constructor arguments

The new K exports choose every byte of all 13 link keys and all three
constructor recipes, including Cargo feature flags. Across 101 link
rows and 48 origin cases the checks compare bytes, lengths and buffer
limits. Three application inputs were added without losing any of the
4,663 older rows. The linked adapter called the key writer 201 times
and the argument writer 96 times. All 108 bypasses and 84 attempted
restorations of Rust bodies failed as intended.

The first native C comparison ran out of stack and exited with SIGSEGV.
A diagnostic run with a 32 MiB stack passed. Splitting link and origin
cases into separate functions let the comparison pass on the default
stack. The first linked Rust build reported “error[E0425]: cannot find
value NAMES in this scope” at selection_tests.rs lines 97 and 1010.
A test-only module now provides the original input names. Production
has no Rust name or presenter table. All five filters passed on retry.

The preceding generated run separately compared node and dynamic paint
counts of 65,534, 65,535 and 65,536. The first two sizes succeeded and
the last was refused for both limits. All four changes to the dynamic
paint counter were detected. See targeted_paint_limit.

## Clockless archive check

The original ignored release test ran on both the visitor build and
unmodified Rust. Both plans passed the no-wake predicate. Both products
linked, using identical archive hashes across runs with a shared
catalogue cache. Both tests then failed at clock_selection.rs:84:5.

    clockless-vector: libexact_apple_images_shown.a: []
    clockless-image-list: libexact_apple_image_reports.a: []
    "clockless-vector links a clock-capable or unqualified runner"
    "clockless-image-list links a clock-capable or unqualified runner"

Xcode llvm-nm exited 1 with “Unknown attribute kind (105)” in Rust
compiler_builtins. The assertion reads only stdout. The matching Rust
LLVM tool exited zero and found 35,976 and 36,057 symbols, also without
a boot_inner match. These results leave runner identity unresolved.
The release builds target the simulator but launch no device. Neither
live observation ran. See clock-archive.json for the two failures.

## Initial whole check on 335a4d45

The 4,604-case tree finished with four reported failures. See
joined-update6-initial.json. Diagnostics reached the 23,066-line Swift
ceiling failure. Symbols reported “RuntimeError: stale evidence
mutations.json”. The earlier clock probe treated the disabled adapter's
assertion as an unexpected failure at at_clock_1/app.contract, with
left false and right true. The later probe requires that exact failure
and all 108 bypasses were rejected on the argument build.

The first eleven selection files refused 1,046 of 1,051 changes.
Four Canvas survivors are documented. Line 76 of links.lsrk accepted
an unconditional scan of collection write arguments on ordinary plans.
The sweep stopped on that undocumented survivor. Added a nonempty
write argument containing format and geometry calls to the 47 ordinary
typed projections. The reference answer must remain unchanged in each.
The new native comparison passed without the edit and returned 1
with the edit. All eight directed name and recipe changes separately
returned 1 on the 4,671-case build.

## Catalogue entry points for non-Unix targets

The original catalogue_remote.rs was compiled as a module on macOS.
Its eight calls returned the environment error and left arguments
unchanged. The K adapter matched every byte and failure tag. The eight
rows plus one invalid-entry case passed on Native -O3, ASan/UBSan,
Pilot and Wasm. All 21 mutations were rejected, with zero timeouts.
There is no non-Unix runtime result. The first generated K test used
the reserved name out and failed with “LSR0002 expected binding name”.
Renaming its scratch buffer fixed the build. See catalogue/evidence.json.

## Typed code ranges

The argument-era combined run passed its 4,671 selection checks and
158 linked tests. Only diagnostics and symbols failed. The Swift ceiling
and the stale mutations.json identity are unchanged. See
joined-update6-arguments.json. A separate stamp sweep with the stronger
matrix refused 406 of 432 changes, up from 363. The 26 survivors are
listed under targeted_stamp_arguments.

The following typed traversal kept all 4,666 rows and added 63 comparisons
against Plan::each_code. Fourteen plans require reordering. The original
plans have no route guard or resource page rows, so a private sixth
check supplies two rows for each of all eleven tables. The native arms
and Wasm each passed 4,735 checks. The first harvest hit AssertionError
in scene_tables.validate because the new helper followed the checked
suffix of views.rs. Moving it before the unchanged table fixed that
assertion. The five linked filters passed 158 tests. All 109 bypasses
were detected. The probe observed 5,287 calls to the new export.
The linked projection no longer uses the Rust each_code callback.
The remaining Rust opener and style name tables keep selection.rs partial.

## Link and stamp mutation follow-up

The link rerun rejected 290 of 290 edits with no timeout. This includes
the unconditional scan at line 76 that stopped the initial whole check.
It used the argument build's 4,666 rows and the new ordinary-plan checks.

Fourteen independent provider and ancestry checks raised the stamp
result to 417 refused of 432 changes with no timeout. Fourteen surviving
changes have equivalence arguments in selection/mutation-survivors.tsv.
One addition-to-subtraction change in the parent binding lookup on
line 61 still passed. See targeted_linkgate and targeted_stamp8.

## Selection labels and clock opener text

The combined run with catalogue_remote kept the five linked passes
for 158 tests and caught 109 disabled calls. Diagnostics and symbols
failed again. See joined-update6-catalogue.json.

The subsequent spelling build kept 4,729 rows and added 259 exact
comparisons. It passed 4,994 checks on each native arm and on Wasm.
The first joined attempt failed with KeyError 'style_label' because
the new helper was visible outside its module. Restricting that visibility
to the private probe restored the overlay census. All 84 attempts to
restore Rust bodies were rejected. The five linked filters passed 158
tests. All 111 bypasses were detected. The probe saw 12,789 style label
calls and eight opener spelling calls. The selection catalogue sweep
refused 109 of 117 changes. All eight survivors have pinned schema
arguments in selection/mutation-survivors.tsv.

Selection.rs is complete at rung 2. Two unchanged accessors return flags
from K and four calls forward arguments and results. The inline Rust
test stays unchanged. This does not cover every ignored platform test
or resolve the failures in the combined check.

## Catalogue arguments

The original Cargo helper bodies and the linked archive agreed on 48
inputs, including the eight non-Unix calls. Two invalid-input probes
brought the native and Wasm totals to 50 each. The new argument sweep
refused 207 of 208 mutations with no timeout. The unused initial slash
state is documented in catalogue/mutation-survivors.tsv. Remote refused
21 of 21. Catalogue.rs remains partial. This does not execute Cargo
recipes or verify a publication.

The first argument sweep failed. Two surviving edits only changed
ignored internal return values and one changed the initial slash state.
Changing the flag loop to increment by zero hung both native binaries.
I stopped those two verified scratch processes. Their exits are excluded
from the new totals. The revised implementation uses a bounded range
and no ignored Boolean result. See catalogue/research.md.

## Rechecked selection mutations on 4,988 rows

The new parent case starts its first binding at two. It rejects the
line 61 subtraction that survived the previous sweep. Stamp now rejects
418 of 432 mutations. Origin rejects 151 of 158. Together with the
selection catalogue, 678 of 707 were refused. All 29 survivors match
the documented occurrences, including both edits on catalogue line 69.
No process timed out. See targeted_names.sweeps in selection/evidence.json.
The repository gate passed 22 of 22 checks, as well as issue validation
and 2,172 reference checks across 49,169 files at 1fc540581.

## Catalogue store and eviction

The reference and linked examples agreed on 183 rows, including 38
eviction outcomes. Native, sanitizer, Pilot and Wasm each passed 189
checks. The private overlay passed 10 original tests, then separately
passed the ignored 256-entry limit test. The examples used the original
check, digest, build_lock and prune bodies. The adapter lent only
file bytes, metadata, physical storage and filesystem operations for
those decisions. The store lifecycle is still partial.

The first store sweep refused 323 of 326 mutations. Initializing the
two counter words to distinct nonzero values caught both faulty resets
on individual rerun. The remaining change leaves one padding byte
for the subsequent length write. The prune sweep rejected 123 of 129.
Its six equivalent changes are recorded in catalogue/mutation-survivors.tsv.
The combined rerun was interrupted. The four unchanged files retain their original results and pins in catalogue/oracle/sweeps.json.

Early builds reported mixed indentation, LSR1003 on dst and a reserved
out binding. The first large-read Wasm build reported "stack frame size
(131728) exceeds limit (65536)". The test module now uses 262144
bytes. A first eviction fixture failed with OS error 17, "File exists",
when two names differed only in case. A distinct mixed-case name fixed
the input on this volume. See catalogue/research.md for details.

## Shared store and 12-group merge

Published the single-store and arena interface for two waiting files
(1,750 lines). No new complete row yet. At 549c1a092f the seed writer
has completed the 189-line seed registry. The refreshed SEAMS.tsv lists
109 dependencies of 18 partial rows. Counts overlap.

The full catalogue checker compared 219 original and linked rows, ran
228 cases on each native arm and Wasm and passed 10 ordinary store cases
and the ignored capacity case. The standalone store tests passed twice
on each target. The shared sweep rejected 50 of 51 mutations. The
machine sweep rejected 284 of 302, then six more after exercising dirty
request words and an advanced sequence. The 12 equivalent changes have
individual explanations. The first reference harness emitted 183 rows
before the environment cases were wired into main. The corrected output
compared byte for byte. See catalogue/evidence.json and shared/evidence.json.

The six-group archive passed all seven filters and 111 selection bypass
checks. Its first Wasm catalogue build refused an exported arena. A direct
sibling import then rejected the explicit stack argument. The final checker
uses the two unchanged single-row declarations for this large-read fixture
and tests the complete module independently on both targets. Neither
failure is a passing run. See joined-update6-store.json.

The first 12-group build reported duplicate plan predicates and conflicting
13-word and 16-word TOML readers. The corrected archive built at
13,188 approved and 7,672 residual sites. The group copies also lacked a
base/snapshot sibling, now provided in scratch. The packages runner failed
on laser_test_at_91. With the same Wasm and slot, a fresh view after memory
growth passed 142 of 142. The failing original runner is still recorded.

## Shared recipe rows

The first 2,926-line dependency after 549c1a092f is published. Job arenas
retain the nested command order, spans and bytes. Forty argument vectors
compared every byte, span and flag index on three native arms and Wasm.
Two cross-file tests on each target check malformed and empty inputs.
The first mutation sweep exposed two unobserved allocation-error returns.
The final append accumulates the success of each push and publishes the
row only on success. The new sweep rejected 59 of 61 changes. The two
remaining mutations weaken preconditions outside the supported domain.

The 329-source archive passed both release builds. Lean approved 13,201
of 20,882 sites on each target. The Wasm check invoked five functions or
operations through the actual host ABI. See joined-recipe-rows.json.
These storage calls alone do not complete either catalogue row.

## Ordered recipe names

The two BTreeSet collectors share one implementation. The two dependencies
cover the same 2,926 lines. Both use byte ordering and keep the first
representative of a duplicate. Five tests passed on each target, including
byte, span, recipe and set allocation refusals. The 330-source joined
build passed on both targets with 13,210 approvals and 7,695 residuals
each, followed by five direct Wasm calls.

Two deliberately damaged loop steps stopped making progress. I terminated
the four corresponding optimized and sanitizer processes. Those results
are excluded. The replacement uses bounded loops for search and insertion.
A further prefix case caught backward indexing. The final sweep refused
73 of 78 changes. Four changed comparator magnitudes without changing
their signs. One weakened a precondition outside the supported domain.

The combined 328-source rerun passed ten of twelve group commands.
Packages retained the stale Wasm view. The haptics overlay reported the
stock Swift ceiling and a second resident failure caused by Cargo paths
from two copies of exact-canvas. Its standalone launcher re-sourced the
lane environment and lost the per-group target. The combined launcher
now runs the same Python entry with the isolated target. The original
failures remain in joined-update6-328-build.json.

## Input publication

The input row shared by 2,926 lines is published. Both cross-file tests
passed on native and Wasm, including allocation failure and late bypass.
The sweep rejected 29 of 30 changes. Only a weaker caller precondition
survived. The 331-source build passed on both targets with 13,213
approvals and 7,695 residuals. Five ABI calls passed. See
joined-catalogue-inputs.json. No row status changes for this interface.

## Watched reads

The read callback shared by the two catalogue files (2,926 lines) now
has a typed continuation and a named predicate for each policy. Two tests
on both targets cover duplicates, stale completions, watch failure, raw
errors and absent tracked inputs. The sweep rejected 92 of 93 changes.
The remaining change admits an invalid policy excluded by construction.
The 332-source release builds each recorded 13,374 approvals and 7,540
residuals. The five Wasm calls passed. See joined-recipe-read.json.

## Snapshot observations

The 333-source release builds passed with 13,378 approvals and 7,542
residuals per target. Two cross-file tests passed per target and five
joined Wasm calls passed. The sweep rejected 33 of 34 changes. The other
relaxes the slot precondition. The two 2,926-line consumers still require
path and metadata integration. See joined-catalogue-snapshot.json.

## Publication lifetime

The publication interface covers 1,750 waiting lines. The two lifetime
tests passed per target. The sweep rejected 27 of 28 mutations, with
one equivalent precondition change. The 334-source native and Wasm
builds passed with 13,378 approvals and 7,542 residuals. Five Wasm ABI
calls passed. See joined-store-publication.json.

## Restore decision

The 335-source joins passed on native and Wasm, with 13,384 approvals
and 7,542 residuals each. All three callback tests passed per target
and the Wasm ABI smoke passed. The sweep rejected 89 of 91 changes.
Both remaining changes weaken a precondition outside the supported
domain. See joined-store-restore.json. The 1,750 waiting lines overlap
the publication and store counts. The host integration remains partial.

The isolated haptics library run passed 423 cases, failed only the
original Swift ceiling, ignored 43 and excluded the PID 1 case. The
separate resident failure cleared. All 128 dependent cases passed.

## Staging cleanup

The temporary directory guard passed its cross-file test on each target
and all 14 mutations were rejected. Both 336-source builds passed with
13,385 approvals and 7,542 residuals. Five Wasm calls passed. The
1,750 waiting lines still need lifecycle integration. See
joined-building.json.

## File lock and store I/O

The 1,750 waiting lines remain partial. Both shared cases passed natively and on Wasm. All 40 lock mutations were rejected. The store I/O sweep rejected 209 of 217 changes, including three on directed rerun. Eight equivalent changes are documented. The first simulated lock-failure fixture expected the close error. The original operation retains the lock error, so the fixture was corrected. The standalone check passed 251 native and Wasm cases, 235 linked comparisons and 10 regular Rust tests plus one explicit capacity test. Both 338-source joined builds recorded 13,423 approvals and 7,546 residuals and five Wasm calls passed. See `joined-store-lock.json`. The separate group failures recorded above remain open.

## Store adoption at 549c1a092f

The 311-line store is complete at rung 2. Eight dependencies moved to
adopted, including three private to the store. The five shared ones each
retain 1,439 waiting lines for catalogue.rs. No test-file promotion.
The current standalone evidence records 265 native and Wasm comparisons,
235 linked vectors, 10 regular store tests and one explicit capacity case.
The filesystem comparison matched 22 observations, three diagnostics and
16 paths. Skipping and then replacing each of 19 K entries produced 38
rejections. Six directed reruns caught changed identifiers. The new three
sources rejected 432 of 436 mutations with four equivalent changes.

The 341-source native and Wasm graphs each recorded 13,487 approved and
7,557 residual sites. Five Wasm calls passed. The seven joined Rust filters
passed 169 tests including 13 dependent tests. The selection probe
rejected 111 bypasses. See joined-store-lifecycle.json. This is scoped
evidence. The group-wide failures above still preclude rung 3.

## World product

Published the archive and per-surface rows for world.rs and world_tests.rs
(1,688 lines). Both cross-module cases passed on both targets. Of 143
mutations, 140 were rejected and three weaken preconditions only. The
second sweep included the largest admitted name and directory handles.
The 342-source graph passed `./check.sh targets` with 13,492 approvals,
7,562 residuals and five Wasm calls. This mode checks the combined graph
without launching independent group suites. See joined-world-product.json.
The separately launched full build retains group results. No world
coverage row changed before the owning lane adopts the interface.

## World lockfile

The Cargo.lock handoff is published for the same 1,688 lines. The original
branch generated 36 real filesystem observations. App, game and output
files, directories and absence, plus a blocked output parent, all matched
on native and Wasm. Three protocol cases passed on each target. Of 133
mutations, 131 were rejected. Two weaken preconditions only. The
343-source target check passed with 13,502 approvals, 7,563 residuals
and five Wasm calls. See joined-world-lock.json. The world writer still
owns adoption and the whole-file check.

## World staging

Nine staging tests passed per target. The suite rejected 116 of 119
mutations. Two relax preconditions, and the extra separator in the third
is overwritten by the first suffix byte. The 344-source joined graph
passed with 13,515 approvals, 7,570 residuals and five Wasm calls.
See joined-world-stage.json. Product, lockfile and staging now have
published interfaces. Their 1,688 lines overlap and remain with the
world writer.

## Twelve-group build after store adoption

The full build at 342 sources passed ten group checks and failed two.
The package runner stopped at laser_test_at_91. Its exact Wasm module
passed 142 cases through the fresh-view runner. This additional observation
does not change the original failure. The haptics library reported 423
passes, 43 ignored, one filtered signal test and one failure. Stock Rust
and the overlay both reported 23,066 Swift lines against a 23,000 ceiling
in a_proxy_far_above_earlier_readings_passes_and_remains_in_the_result.
The scoped 11 and 2 haptics cases, 13 macOS library tests and 128 full
dependent tests passed. Both 469-case replays passed. See
joined-update6-342-build.json. Future runs also retain flat suite
failures from haptics alongside the existing diagnostics format.

## Catalogue entry

The two waiting rows total 1,545 lines. Fourteen direct cases and 65
Rust argument comparisons passed on both targets. The first oracle used
pointer identity for an empty name. Two empty arguments shared the same
address, so the corrected oracle uses the original flag position. One
fault in a prior reverse loop ran indefinitely. The interrupted sweep
is excluded. The bounded forward scan rejected 77 of 78 mutations. The
remaining one weakens a constructor precondition. The 345-file target
check recorded 13,518 approvals, 7,580 residuals and five Wasm calls.
See joined-catalogue-entry.json. Neither waiting row has been promoted.

## Recipe execution

Published the callback for catalogue.rs and catalogue_recipe_runner.rs
(1,545 overlapping lines). Two native and Wasm cases cover serial and
worker failures, bad identities, duplicate completions and wide job shares.
The shared import rejects a u64 precondition. The constructor now rejects
a zero share with status 4. The suite rejected 79 of 81 changes. The other
two relax preconditions. The 346-source target graph passed with 13,524
approvals, 7,580 residuals and five Wasm calls. See joined-recipe-execute.json.
The host worker and publication caller still need adoption.

## Recipe outcomes

Published the worker result and publication totals for the same 1,545
lines. Both tests passed on both targets and all 77 mutations were
rejected. The 347-file graphs passed with 13,527 approvals, 7,583
residuals and five Wasm calls. See joined-recipe-outcomes.json.
The ordered join requires the active runner writer's adoption.

## Archive command

Published the shared plan for 1,505 waiting lines. The first sibling-only
Wasm test failed the position helper's allocation certificate. Joining
the six unmodified provider bodies passed. The first root join could
not resolve render.lsrk. The explicit world provider mapping fixed it.
Two cases passed per target and 82 of 85 mutations were rejected. Three
equivalent changes are documented. Both 348-source builds recorded 13,545
approvals and 7,595 residuals. Five Wasm calls passed. See
joined-archive-command.json. The active group still owns process execution.

## Host artifact selection

All 21 cross-module tests passed on both targets. All 207 mutations
were rejected. The 349-source graphs recorded 13,563 approvals and
7,600 residuals and five Wasm calls. See joined-host-inputs.json.
The 1,505 waiting lines overlap the command interface. The handoff
begins with decoded fields. The complete Cargo JSON pipeline and the
device-input test file remain unclaimed.

## Cargo metadata and workspace membership

Published `catalogue_inputs::Metadata` for the same 1,487-line catalogue_inputs.rs row. 2 cases per target, 67 mutations refused. The combined `./check.sh targets` joined 350 files on native and wasm32, with 13569 Lean approvals and 7607 residuals on each. Five joined Wasm calls passed. The first sweep admitted three mutants. Added invalid-range cases and made inclusion report push success directly with count derived from arena length. Adoption and the row’s bypass and replacement checks remain with catalogue_inputs. No coverage change.

## Cargo package rows

Published `catalogue_inputs::Package` for the same 1,487-line catalogue_inputs.rs row. 1 case per target, 31 mutations refused. The combined `./check.sh targets` joined 351 files on native and wasm32, with 13572 Lean approvals and 7609 residuals on each. Five joined Wasm calls passed. The initial mutation run used the earlier body of the unused `at_metadata_include`. The joined checks used the published body. All referenced provider code was identical. Adoption and the row’s bypass and replacement checks remain with catalogue_inputs. No coverage change.

## Cargo targets and source normalization

Published `catalogue_inputs::Target` for the same 1,487-line catalogue_inputs.rs row. 2 cases per target, 69 mutations refused. The combined `./check.sh targets` joined 352 files on native and wasm32, with 13579 Lean approvals and 7612 residuals on each. Five joined Wasm calls passed. The initial mutation run used the earlier body of the unused `at_metadata_include`. The joined checks used the published body. All referenced provider code was identical. Adoption and the row’s bypass and replacement checks remain with catalogue_inputs. No coverage change.

## Coordinator merge e8e8008207 and compiler 3214567e

Five writers updated catalogue inputs, devices, diagnostics, packages
and world. The 274-path aggregate remains 117,666 lines. Rung 0 has
212 paths and 95,204 lines, rung 1 has 2 and 838, rung 2 has 60 and
21,624. There are 22 complete, 25 replayed and 15 partial rows. Three
partial integration tests need environmental or fixture work. They
have no separate Rust-held source seam. World now implements the
archive and audit boundaries in its own K. Its zero-waiting entries
record that implementation, without claiming use of shared/world_*.

The compiler guard rejected an interrupted resolve join. The first
join after the merge failed with LSR0102 on base_toml_get, base_toml
and base_toml_sorted and cascading LSR0105 errors at the i64 bounds.
Both readers now have SHA-256 d6f006aaa4cdc20083c7b6554fbc1810fdab301c4231283d60f122385497f7f7.
Retired the private prefix and shared their identical declarations.
The clean native and Wasm build joined 368 files with 13,913 approvals
and 7,800 residual sites per target. Both Lean summary formats parse.

## Cargo resolution ranges

Published `catalogue_inputs::Resolve` for the same 1,487-line catalogue_inputs.rs row. 1 case per target, 31 mutations refused. The combined `./check.sh targets` joined 368 files on native and wasm32, with 13913 Lean approvals and 7800 residuals on each. Five joined Wasm calls passed. The unchanged source and test sweep finished under 335a4d45. Both targets were rebuilt on 3214567e. Adoption and the row’s bypass and replacement checks remain with catalogue_inputs. No coverage change.

## Cargo graph nodes

Published `catalogue_inputs::Node` for the same 1,487-line catalogue_inputs.rs row. 1 case per target, 26 mutations refused. The combined `./check.sh targets` joined 369 files on native and wasm32, with 13916 Lean approvals and 7802 residuals on each. Five joined Wasm calls passed. The first sweep missed two precondition boundaries. The new case uses the last valid ID. Adoption and the row’s bypass and replacement checks remain with catalogue_inputs. No coverage change.

## Cargo dependency rows

Published `catalogue_inputs::Dependency` for the same 1,487-line catalogue_inputs.rs row. 1 case per target, 30 mutations refused. The combined `./check.sh targets` joined 370 files on native and wasm32, with 13918 Lean approvals and 7804 residuals on each. Five joined Wasm calls passed. Boundary tests for both identifiers rejected the four initial survivors. Adoption and the row’s bypass and replacement checks remain with catalogue_inputs. No coverage change.

## Cargo dependency kinds

Published `catalogue_inputs::Kind` for the same 1,487-line catalogue_inputs.rs row. 1 case per target, 31 mutations refused. The combined `./check.sh targets` joined 371 files on native and wasm32, with 13920 Lean approvals and 7809 residuals on each. Five joined Wasm calls passed. The initial backward-index survivor is rejected by a dev-only range preceded by a non-dev row. Adoption and the row’s bypass and replacement checks remain with catalogue_inputs. No coverage change.

## Archive verification inputs

Published `catalogue_inputs::ArchiveInputs` for the same 1,487-line catalogue_inputs.rs row. 1 case per target, 44 mutations refused. The combined `./check.sh targets` joined 372 files on native and wasm32, with 13923 Lean approvals and 7809 residuals on each. Five joined Wasm calls passed. Adoption and the row’s bypass and replacement checks remain with catalogue_inputs. No coverage change.

## File observations and optional digests

Published `catalogue_inputs::FileState` for the same 1,487-line catalogue_inputs.rs row. 1 case per target, 56 mutations refused. The combined `./check.sh targets` joined 373 files on native and wasm32, with 13935 Lean approvals and 7813 residuals on each. Five joined Wasm calls passed. Adoption and the row’s bypass and replacement checks remain with catalogue_inputs. No coverage change.

## Discovery settings

Published `catalogue_inputs::Settings` for the same 1,487-line catalogue_inputs.rs row. 1 case per target, 35 mutations refused. The combined `./check.sh targets` joined 374 files on native and wasm32, with 13936 Lean approvals and 7813 residuals on each. Five joined Wasm calls passed. Adoption and the row’s bypass and replacement checks remain with catalogue_inputs. No coverage change.

## Compiler loader dispatcher

Published `catalogue_inputs::Dispatcher` for the same 1,487-line catalogue_inputs.rs row. 1 case per target, 56 mutations refused. The combined `./check.sh targets` joined 375 files on native and wasm32, with 13938 Lean approvals and 7813 residuals on each. Five joined Wasm calls passed. A target-only case now rejects the original flag mutation from 4 to 5. Adoption and the row’s bypass and replacement checks remain with catalogue_inputs. No coverage change.

## Update 7 verification, 3214567e

The 371-file native and Wasm join passed with 13,920 approvals and
7,809 residuals each. See joined-update7-371-build.json. The shared
archive command gained one approval (548 to 549). Its unchanged
mutation result retains the 335a4d45 toolchain identity.

The first combined build passed 10 of 12 groups. The packages writer
now takes verify for the archive, native, Wasm and fault checks. The
former build argument produced only usage and exit 1. Routed the
combined build to verify. Its isolated rerun passed 364 cases per
target and rejected all 38 hand-seeded faults, including the writer's
fixed Wasm runner. See joined-update7-packages-verify.json.

The haptics check retained the unchanged Swift assertion. Both stock
and linked builds report 23,066 lines against 23,000. Linked library
counts were 423 passed, 1 failed, 43 ignored and the PID 1 case
filtered. All 469 haptics replays, 11 library cases, 2 playback cases,
13 macOS library cases and the complete 128-case macOS run passed.

All lead-owned Laser test invocations previously named a single file.
The updated checker requires a complete version 2 entry for that path,
the expected count where known, and all three arms. Invalidated runs
retry once. Negative controls require a failed test with the correct
name prefix. Four report tests passed. Real one-case pass and failure
programs were recognized, and the compiler's rejected empty file did
not count as a detected fault. Long runs use a 3,600,000 ms timeout.

## Package name lookup

Published `catalogue_inputs::Inputs::packages` for the same 1,487-line catalogue_inputs.rs row. 1 case per target, 61 of 66 mutations refused, five equivalent mutations documented in `shared/mutation-survivors.tsv`. The combined `./check.sh targets` joined 376 files on native and wasm32, with 13947 Lean approvals and 7822 residuals on each. Five joined Wasm calls passed. The earlier mutation runs exposed unverifiable allocation-failure branches. Insertion now shifts only newly allocated slots and directly returns push success. Adoption and the row’s bypass and replacement checks remain with catalogue_inputs. No coverage change.

## Path coverage by package roots

Published `catalogue_inputs::Inputs::covered` for the same 1,487-line catalogue_inputs.rs row. 1 case per target, 55 mutations refused. The combined `./check.sh targets` joined 377 files on native and wasm32, with 13949 Lean approvals and 7826 residuals on each. Five joined Wasm calls passed. Adoption and the row’s bypass and replacement checks remain with catalogue_inputs. No coverage change.

## Target library inputs

Published `catalogue_inputs::Inputs::targets` for the same 1,487-line catalogue_inputs.rs row. 1 case per target, 29 mutations refused. The combined `./check.sh targets` joined 378 files on native and wasm32, with 13950 Lean approvals and 7827 residuals on each. Five joined Wasm calls passed. After an initial survivor, publication now requires both the row append and the name insertion to succeed. Missing non-host directories are covered by a separate case. Adoption and the row’s bypass and replacement checks remain with catalogue_inputs. No coverage change.

## Snapshot file map

Published `catalogue_inputs::Snapshot::files` for the same 1,487-line catalogue_inputs.rs row. 1 case per target, 45 mutations refused. The combined `./check.sh targets` joined 379 files on native and wasm32, with 13956 Lean approvals and 7832 residuals on each. Five joined Wasm calls passed. The revised append sequence propagates the state-store result before recording a path. Adoption and the row’s bypass and replacement checks remain with catalogue_inputs. No coverage change.

## Library directory snapshots

Published `catalogue_inputs::Snapshot::library_directories` for the same 1,487-line catalogue_inputs.rs row. 1 case per target, 43 mutations refused. The combined `./check.sh targets` joined 380 files on native and wasm32, with 13960 Lean approvals and 7838 residuals on each. Five joined Wasm calls passed. Both shared modules must import the nested `AtSpan` type directly. Adoption and the row’s bypass and replacement checks remain with catalogue_inputs. No coverage change.

## Manifest set verification

Published `catalogue_inputs::Snapshot::manifests` for the same 1,487-line catalogue_inputs.rs row. 2 cases per target, 80 mutations refused. The combined `./check.sh targets` joined 381 files on native and wasm32, with 13976 Lean approvals and 7845 residuals on each. Five joined Wasm calls passed. The first sweep left an unused initial length and two unchecked errors. The new scan retains the last filename match and propagates append errors. Adoption and the row’s bypass and replacement checks remain with catalogue_inputs. No coverage change.

## Common input membership

Published `catalogue_inputs::Inputs::common_files` for the same 1,487-line catalogue_inputs.rs row. 1 case per target, 34 mutations refused. The combined `./check.sh targets` joined 382 files on native and wasm32, with 13979 Lean approvals and 7848 residuals on each. Five joined Wasm calls passed. Adoption and the row’s bypass and replacement checks remain with catalogue_inputs. No coverage change.

## Source root ordering

Published `catalogue_inputs::Inputs::source_roots` for the same 1,487-line catalogue_inputs.rs row. 2 cases per target, 84 mutations refused. The combined `./check.sh targets` joined 383 files on native and wasm32, with 13989 Lean approvals and 7856 residuals on each. Five joined Wasm calls passed. The original sweep missed the one-byte root path. Added its explicit component encoding. Adoption and the row’s bypass and replacement checks remain with catalogue_inputs. No coverage change.

## Update 7 combined build on 376 sources

The guarded build on compiler `3214567e49` exited 1. Eleven of twelve groups passed, including packages with its current `verify` command (364 native, 364 Wasm, 38 mutations refused). The stock and linked haptics ratchet both counted 23,066 Swift lines against 23,000. The linked library had 423 passes, one failure, 43 ignored and the PID 1 test excluded. The dependent macOS runs passed 13 library and 128 full tests. Both targets joined with 13,947 Lean approvals and 7,822 residuals, and five joined Wasm calls passed.

A separate run against this same joined library passed 169 original tests across seven invocations (125, 13, 13, 1, 6, 10, 1) and refused all 111 selection field bypasses. See `joined-update7-376-build.json` for both runs. Later per-seam checks use `targets`. They leave the combined failure and coverage in place.

## Local source ownership

Published `catalogue_inputs::Inputs::source_owners` for the same 1,487-line catalogue_inputs.rs row. 1 case per target, 42 mutations refused. The combined `./check.sh targets` joined 384 files on native and wasm32, with 13991 Lean approvals and 7860 residuals on each. Five joined Wasm calls passed. Adoption and the row’s bypass and replacement checks remain with catalogue_inputs. No coverage change.

## Locked package identities

Published `catalogue_inputs::locked_packages(hashes)` for the same 1,487-line catalogue_inputs.rs row. 2 cases per target, 47 mutations refused. The combined `./check.sh targets` joined 385 files on native and wasm32, with 13994 Lean approvals and 7862 residuals on each. Five joined Wasm calls passed. Adoption and the row’s bypass and replacement checks remain with catalogue_inputs. No coverage change.

## Shared path watches

Published `catalogue_inputs::Inputs::shared_watch` for the same 1,487-line catalogue_inputs.rs row. 1 case per target, 44 mutations refused. The combined `./check.sh targets` joined 386 files on native and wasm32, with 13998 Lean approvals and 7868 residuals on each. Five joined Wasm calls passed. A survivor at the end of the key arena prompted an explicit lookup of its last key. Adoption and the row’s bypass and replacement checks remain with catalogue_inputs. No coverage change.

## Canonical exempt roots

Published `catalogue_inputs::Inputs::exempt` for the same 1,487-line catalogue_inputs.rs row. 1 case per target, 43 mutations refused. The combined `./check.sh targets` joined 387 files on native and wasm32, with 14002 Lean approvals and 7873 residuals on each. Five joined Wasm calls passed. Added end-of-buffer loans, including an empty span, after three initial survivors. Adoption and the row’s bypass and replacement checks remain with catalogue_inputs. No coverage change.

## Loader path capture

Published `catalogue_inputs::Inputs::loader` for the same 1,487-line catalogue_inputs.rs row. 1 case per target, 40 mutations refused. The combined `./check.sh targets` joined 388 files on native and wasm32, with 14010 Lean approvals and 7874 residuals on each. Five joined Wasm calls passed. Adoption and the row’s bypass and replacement checks remain with catalogue_inputs. No coverage change.

## Snapshot source listing

Published `catalogue_inputs::Snapshot::listing` for the same 1,487-line catalogue_inputs.rs row. 1 case per target, 45 mutations refused. The combined `./check.sh targets` joined 389 files on native and wasm32, with 14015 Lean approvals and 7876 residuals on each. Five joined Wasm calls passed. Two initial survivors identified the need to test a zero-length listing at the end of storage. Adoption and the row’s bypass and replacement checks remain with catalogue_inputs. No coverage change.

## One-shot metadata resolution

Published `catalogue_inputs::load_from(resolve)` for the same 1,487-line catalogue_inputs.rs row. 2 cases per target, 62 mutations refused. The combined `./check.sh targets` joined 390 files on native and wasm32, with 14016 Lean approvals and 7876 residuals on each. Five joined Wasm calls passed. A widening of the original provider precondition survived. Take now rejects unknown stored tags without consuming the call. Adoption and the row’s bypass and replacement checks remain with catalogue_inputs. No coverage change.

## Snapshot watch requests

Published `catalogue_inputs::watch(path)` for the same 1,487-line catalogue_inputs.rs row. 1 case per target, 57 mutations refused. The combined `./check.sh targets` joined 391 files on native and wasm32, with 14018 Lean approvals and 7878 residuals on each. Five joined Wasm calls passed. Adoption and the row’s bypass and replacement checks remain with catalogue_inputs. No coverage change.

## Catalogue input handoff and incremental checks

All listed catalogue_inputs interfaces are now available. Use the adoption
instructions under `catalogue_inputs` in `LEAD-NOTES.md`. The 1,487 lines
are one waiting source row. Publishing overlapping interfaces adds no
completed lines. At 391 joined sources the ledger has 38 published, 19
adopted and 52 open entries. The repository check passed 22 of 22.

For subsequent local targets runs, `native_reused` identifies unchanged
standalone suites whose earlier three-arm native reports passed validation
again. Each newly published suite runs fresh on both targets. The Wasm
suites, vector and record checks, and joined native and Wasm builds always
run anew. Nine checks of the native report handling passed.

## Catalogue storage

Published `catalogue::Catalogue` for `apple/tool/src/build/catalogue.rs` (1,439 lines). 2 cases per target, 62 mutations refused. The combined `./check.sh targets` joined 392 files on native and wasm32, with 14022 Lean approvals and 7879 residuals on each. Five joined Wasm calls passed. The first sweep widened four preconditions. Independent handle requirements and explicit range rejection now cover invalid slots and overflow. The end index of the largest legal range coincided with the miss sentinel. Added ordinary and empty ranges as well. The initial join rejected a duplicate at_catalogue_publish in catalogue_inputs. Renamed the new operation to at_catalogue_rows_put and reran the sweep. The row still needs adoption and the bypass and replacement checks. No coverage change.

## Store opening callback

Published `catalogue::publish(open_store)` for `apple/tool/src/build/catalogue.rs` (1,439 lines). 2 cases per target, 61 mutations refused. The combined `./check.sh targets` joined 393 files on native and wasm32, with 14024 Lean approvals and 7879 residuals on each. Five joined Wasm calls passed. The row still needs adoption and the bypass and replacement checks. No coverage change.

## Coordinator merge 03cc742837

Catalogue inputs, diagnostics, haptics, ordering, packages, seeds and world
changed. Two exploratory joins on the preceding graph were discarded.
The new target check joined 396 sources on both targets with 14,139
approvals, 7,987 residual sites and five Wasm calls. It revalidated 47
unchanged native interface reports, ran all 115 Wasm interface tests and
reran the record and vector checks. See `joined-03cc742837.json`.

The writer ledgers now give 211 rung-0 rows (95,080 lines), two rung-1
rows (850), 61 rung-2 rows (21,736), and zero at rungs 3 and 4. Of 274
rows and 117,666 lines, 23 are complete (7,637), 26 replayed (7,155),
14 partial (7,794) and 211 untouched (95,080). The packages writer
completed calls.rs (269 lines) and exercised the first native input link
fixture. The world writer replayed plant_life_world.rs (112 lines).
These are writer results. This lead has not run a simulator.

The 112 seams comprise 28 adopted, 34 published and 50 open. Six
catalogue_inputs handoffs have a caller in the merged overlay. Their
catalogue.rs consumer still waits. Three schema requests no longer have
waiting rows. Added the requested slice access, payload bytes and
projected TOML record for catalogue_inputs.rs. Their 1,487 lines overlap.

## Borrowed snapshot rows

Published `catalogue_inputs::Snapshot::files(slice)` for the same 1,487-line catalogue_inputs.rs row. 2 cases per target, 47 mutations refused. The combined `./check.sh targets` joined 397 files on native and wasm32, with 14148 Lean approvals and 7989 residuals on each. Five joined Wasm calls passed. The record-slice test uses separate fixed arrays because writable record windows have no take_mut method. Adoption and the row’s bypass and replacement checks remain with catalogue_inputs. No coverage change.

## Discovery byte storage

Published `catalogue_inputs::Inputs::bytes` for the same 1,487-line catalogue_inputs.rs row. 2 cases per target, 67 mutations refused. The combined `./check.sh targets` joined 398 files on native and wasm32, with 14152 Lean approvals and 7994 residuals on each. Five joined Wasm calls passed. Adoption and the row’s bypass and replacement checks remain with catalogue_inputs. No coverage change.

## New catalogue consumer requests

The input writer identified two test blockers that depend on catalogue.rs.
I added the root workspace projection and the three-stream artifact reader
to SEAMS.tsv. The test files total 2,103 lines. Their writer has not
credited either file. They remain untouched in the aggregate.

## Catalogue retained, other groups released

At 17:04 Pacific on December 15, commit 3ad8a18a36 opened controls and
selection and marked all 33 other groups ready. Catalogue retains eight
paths. The inventory audit still accounts for 274 files, 117,666 lines,
34 groups and the original types hash. Both released groups already have
their public types and implementations. The outstanding tests need platform
fixtures. The root checker accepts controls/coverage.csv when supplied,
checks both hook suites if a local one lands and isolates selection writes
in a temporary checkout. A scratch handoff compared the six transformed
controls rows, the unmodified aggregate and a failing local checker exit.

The steering interruption stopped the 400-file build during selection and
two mutation jobs before their final reports. No credit was taken for those
partial runs. Both sweeps restarted from the beginning.

## Original catalogue provider tests

The staged 405-file join passed its five Wasm calls. The unmodified
root_manifest_input_excludes_only_workspace_member_lists and
host_inputs_are_read_from_cargo_records tests each passed against that
native archive. All six skipped-call and replaced-result controls were
refused with a failing original test, including the missing-stream
diagnostic. The adapter and probe are under catalogue/oracle. These
are staged checks pending final file sweeps. No row was promoted.

## Rust result substitution controls

The staged 405-file graph also passed the stronger provider check in
catalogue/oracle/provider-check.json. For both adapter entries the runner
generated a second path which executes the adapter and returns the
original Rust answer. Both normal tests passed in both modes. All six
skip and replacement cases failed in the K mode and passed with the Rust
answer substituted. Thus the gate detected both substitutions. The
adapter caps scratch growth at the u32 binding limit. Inputs requiring
larger tapes or combined streams are still outstanding.

## Lockfile table projection

Published `catalogue_inputs::locked_packages(projected_record)` for `apple/tool/src/build/catalogue_inputs.rs` (1,487 lines). 3 cases per target. The sweep refused 69 of 73 changes, with 4 equivalent survivors. Combined ./check.sh targets joined 400 files on native and wasm32, with 14279 Lean approvals and 8117 residuals on each. Five joined Wasm calls passed. 0 unchanged standalone native reports were revalidated. `oracle/lock_compare.py` compared the common document and 663 records from the pinned Cargo.lock. Both targets matched Rust for all 94,797 framed bytes. The earlier sweep exposed missing checks for the root unused key and cleared record fields. The rerun adds both and removes the redundant missing-package branch. The linker warned about a newer macOS deployment target but the executable ran successfully. The final sweep also exercises the 16-word minimum tape. Adoption and bypass and replacement checks remain. No coverage change.

## Root Cargo manifest projection

Published `catalogue::root_manifest_input(workspace)` for `apple/tool/src/build/catalogue.rs` (1,439 lines). 3 cases per target. The sweep refused 48 of 57 changes, with 9 equivalent survivors. Combined ./check.sh targets joined 401 files on native and wasm32, with 14305 Lean approvals and 8122 residuals on each. Five joined Wasm calls passed. 50 unchanged standalone native reports were revalidated. `oracle/manifest_compare.py` extracts `root_manifest_input` unchanged from the pinned checkout. Eight native and eight Wasm results matched Rust, including the entire 1,622-byte root projection, malformed TOML and three UTF-8 errors. The linker warned about the macOS deployment target and the binary ran. An initial survivor required a new regression for a 110-byte diagnostic in exactly 110 bytes of scratch. The nine equivalent changes concern unsigned values, nonzero counts and rejected array edits. Adoption and bypass and replacement checks remain. No coverage change.

## Archive compiler callback

Published `catalogue::publish_with_compiler(compile)` for `apple/tool/src/build/catalogue.rs` (1,439 lines). 3 cases per target. The sweep refused 78 of 78 changes, with 0 equivalent survivors. Combined ./check.sh targets joined 402 files on native and wasm32, with 14307 Lean approvals and 8123 residuals on each. Five joined Wasm calls passed. 0 unchanged standalone native reports were revalidated. The shared tests exercise both providers and stale completion refusal. Adoption and bypass and replacement checks remain. No coverage change.

## Compiler input coverage

Published `catalogue_audit::check_compiler_inputs(covers)` for `apple/tool/src/build/catalogue.rs` (1,439 lines). 2 cases per target. The sweep refused 36 of 36 changes, with 0 equivalent survivors. Combined ./check.sh targets joined 403 files on native and wasm32, with 14309 Lean approvals and 8128 residuals on each. Five joined Wasm calls passed. 0 unchanged standalone native reports were revalidated. Only the coverage decision is tested here. File discovery, parsing and the original audit caller are separate. Adoption and bypass and replacement checks remain. No coverage change.

## Cargo JSON message rows

Published `catalogue::cargo_messages(Value)` for `apple/tool/src/build/catalogue.rs` (1,439 lines). 3 cases per target. The sweep refused 72 of 73 changes, with 1 equivalent survivors. Combined ./check.sh targets joined 404 files on native and wasm32, with 14322 Lean approvals and 8137 residuals on each. Five joined Wasm calls passed. 52 unchanged standalone native reports were revalidated. A preliminary mutation stalled the unbounded line scan and was terminated. Its results were discarded. The published scan has a fixed iteration bound. The 136th state word is unobservable. Adoption and bypass and replacement checks remain. No coverage change.

## Compiler input audit

Four K sources replay 22 build environment cases, 29 make rules,
39 normalization cases and 63 artifact path and error cases. All 418
catalogue tests passed on three native arms and Wasm. Freshly compiled
Rust functions reproduced the input and answer files. The four sweeps
refused 417 of 420 mutations. Three unused initializers are documented.
Earlier sweeps retain their recorded compiler identities. The new cache
key includes the provider, compiler and checker hashes.

The staged 409-source graph includes the host artifact reader under
review. It passed 14,421 of 22,643 Lean sites on each target with
8,222 residuals and five joined Wasm calls. The six adapter entries
passed four distinct original cases, including the undeclared variable
and unkeyed include tests. All 14 skip or replacement controls failed
their original case. All 14 passed when the probe returned Rust after
calling the adapter. The two dependency diagnostic writers have standalone
error vectors only. See joined-compiler-audit.json, catalogue/oracle/audit-check.json
and catalogue/oracle/provider-check.json.

The audit row is partial at rung 2. The 23 complete rows cover 7,637 lines,
26 replayed rows cover 7,155, 15 partial rows cover 8,022 and 210 untouched
rows cover 94,852. The three open audit collections share one 228-line
row. Ordered collection ownership, directory traversal, host requests and
the full compiler message loop remain.

## Publish catalogue watch state, resident locks and simulator loans

Joined 420 sources on native and wasm32. Both recorded 14,432 approvals and 8,235 residual sites. Five Wasm calls passed. See joined-resident-and-devices.json. Each case count below applies to both targets.

| Published interface | Cases | Mutations | Refused | Equivalent |
| --- | ---: | ---: | ---: | ---: |
| `catalogue::ResidentInputs` | 2 | 63 | 63 | 0 |
| `catalogue::ResidentInputs::hold(waiting)` | 2 | 62 | 62 | 0 |
| `catalogue::compile_resident_with(export)` | 2 | 71 | 71 | 0 |
| `catalogue::ReadFiles` | 1 | 66 | 66 | 0 |
| `catalogue::DirWatch` | 2 | 92 | 92 | 0 |
| `catalogue::WatchedDir` | 1 | 41 | 41 | 0 |
| `catalogue::WatchedSymlink` | 1 | 45 | 45 | 0 |
| `catalogue::ReadFiles::cargo_home_configs` | 2 | 66 | 66 | 0 |
| `catalogue::ReadFiles::configured(keyed)` | 2 | 43 | 43 | 0 |
| `catalogue::DeviceWrapper` | 3 | 100 | 99 | 1 |
| `devices::command(std::process::Command)` | 2 | 82 | 82 | 0 |
| `devices::inventory(serde_json::Value)` | 2 | 53 | 52 | 1 |

The combined check revalidated unchanged native logs from the 422-file trial, rebuilt the Wasm tests and linked this exact 420-source graph independently. The final check excludes the unpublished host selection and package owner experiments. An earlier wrapper version missed a short header. The published test now checks that case and the final digest byte. Simulator command and inventory tests used inert process handles and recorded data. No device ran.

No new coverage rung. Consumer adoption and full integration still need verification.

## Publish native package storage and use the plan provider for module and view selection

Joined 425 sources on native and wasm32. Both recorded 14,475 approvals and 8,245 residual sites. Five Wasm calls passed. See joined-native-package-loans.json. Each case count below applies to both targets.

| Published interface | Cases | Mutations | Refused | Equivalent |
| --- | ---: | ---: | ---: | ---: |
| `native_views::local::Packages` | 2 | 114 | 113 | 1 |
| `native_views::select(Plan)` | 2 | 31 | 30 | 1 |
| `native_views::select(Target)` | 2 | 71 | 70 | 1 |
| `native_views::local::Build` | 1 | 35 | 35 | 0 |
| `native_views::sdk::Graph` | 1 | 24 | 24 | 0 |

The plan reader uses the original generated module and view accessors, table descriptors and text pool. The tests cover both wire and materialized rows. A first test let a module count stand in for a smaller view count. A view-only fixture now rejects that mutation. Distinct neighboring column lengths catch both legacy-index changes. The build and SDK maps retain the discovery job's byte storage through the last borrow. The combined check refreshed native evidence after the driver changed.

No new coverage rung. Consumer adoption and full integration still need verification.

## Publish three-stream host selection and native module schema loans

Joined 432 sources on native and wasm32. Both recorded 14,531 approvals and 8,274 residual sites. Five Wasm calls passed. See joined-host-and-schema.json. Each case count below applies to both targets.

| Published interface | Cases | Mutations | Refused | Equivalent |
| --- | ---: | ---: | ---: | ---: |
| `catalogue::host_artifacts(outputs)` | 5 | 182 | 168 | 14 |
| `native_views::schema(ModuleSchema)` | 4 | 56 | 56 | 0 |
| `native_views::calls::Operation` | 1 | 36 | 36 | 0 |
| `native_views::local::Packages::routes` | 1 | 20 | 20 | 0 |
| `native_views::local::Packages::callbacks` | 1 | 9 | 8 | 1 |
| `native_views::local::Provider` | 1 | 39 | 39 | 0 |
| `native_views::local::Packages::purposes` | 1 | 6 | 6 | 0 |

The host artifact reader now checks short reasons before comparing bytes. Scratch exhaustion has a separate status from the path offset. A previous version allowed an ambiguous offset near the u32 limit and was discarded. Joined provider probes passed four distinct original tests through six adapters. Each of 14 skip and replacement controls failed the expected case, and all 14 passed with a substituted Rust result. All 78 shared suites ran fresh on native and Wasm. The three distinct ModuleSchema products in the packages writer's six resolve cases exercise all four declaration classes. A truncated operation group can start at a nonzero offset. The added case rejects a parser which resets that cursor. An exhausted tape cannot read an old empty JSON string as a path.

No new coverage rung. Consumer adoption and full integration still need verification.

## Publish simulator state, event lifetimes and interactive choices

Joined 444 sources on native and wasm32. Both recorded 14,575 approvals and 8,280 residual sites. Five Wasm calls passed. See joined-device-state.json. Each case count below applies to both targets.

| Published interface | Cases | Mutations | Refused | Equivalent |
| --- | ---: | ---: | ---: | ---: |
| `simulator::Simulator` | 1 | 68 | 68 | 0 |
| `simulator::SimulatorPin` | 1 | 22 | 22 | 0 |
| `simulator::Events` | 1 | 34 | 33 | 1 |
| `simulator::Seen` | 1 | 13 | 13 | 0 |
| `simulator::leases(Value)` | 1 | 21 | 21 | 0 |
| `simulator::claim_lease(File)` | 1 | 17 | 17 | 0 |
| `simulator::wait_for_simctl(Child)` | 1 | 48 | 45 | 3 |
| `interactive::HumanSimulator` | 1 | 28 | 28 | 0 |
| `interactive::Selection` | 1 | 45 | 45 | 0 |
| `interactive::read_pool_udids(pool)` | 1 | 8 | 7 | 1 |
| `interactive::installed_on(udids)` | 1 | 9 | 8 | 1 |
| `interactive::list_available(candidates)` | 1 | 33 | 33 | 0 |

All twelve new suites ran fresh. The other native logs were checked against unchanged inputs, compiler and driver before reuse. Wasm ran for every suite. The simulator checks use inert handles and in-memory observations. The child fixture now checks a terminal job that is short by one word. The candidate index checks truncation at every interior offset and refusal after the first complete row when only one slot is available. An earlier 444-source graph lacking the capacity check was discarded.

No new coverage rung. Consumer adoption and full integration still need verification.

## Publish immutable SDK maps, path indexes and host arguments

Joined 448 sources on native and wasm32. Both recorded 14,599 approvals and 8,287 residual sites. Five Wasm calls passed. See joined-swift-storage.json. Each case count below applies to both targets.

| Published interface | Cases | Mutations | Refused | Equivalent |
| --- | ---: | ---: | ---: | ---: |
| `native_views::sdk::Graph::frameworks` | 1 | 61 | 59 | 2 |
| `native_views::walk_swift(sources)` | 1 | 48 | 48 | 0 |
| `native_views::frameworks::Framework` | 1 | 35 | 35 | 0 |
| `native_views::reuse(cache_flags)` | 1 | 13 | 13 | 0 |

Four shared suites cover eight interfaces. The same immutable map storage serves AtGraph.packages, AtGraph.frameworks and AtGraph.bundles. Both Swift discovery and SDK directory enumeration produce framed paths with the same completion contract. The argument assembler retains host and cache command bytes through the driver call. Every new suite ran fresh. Earlier native logs were revalidated against unchanged inputs and Wasm ran for all suites. No Swift compiler or signing process was launched by these tests.

No new coverage rung. Consumer adoption and full integration still need verification.

## Consumer recheck of the host and schema graph

The 432-source snapshot at e3596947b0 passed all twelve local group
build checks. Its native and Wasm graph hashes match joined-host-and-schema.json.
The same archive passed 169 selected linked Rust cases across seven
commands and refused all 111 selection bypasses. The commands and
counts are in joined-432-consumers.json. The checks used one Cargo job
for linked runs. This result covers the historical snapshot only.
Full group suites, live qualification and dependent checks remain separate.

## Publish manifest directories, dependency sets and a cancellable recipe queue

Joined 451 sources on native and wasm32. Both recorded 14,605 approvals and 8,298 residual sites. Five Wasm calls passed. See joined-audit-and-queue.json. Each case count below applies to both targets.

| Published interface | Cases | Mutations | Refused | Equivalent |
| --- | ---: | ---: | ---: | ---: |
| `catalogue_audit::check_compiler_inputs(manifests)` | 1 | 26 | 26 | 0 |
| `catalogue_audit::check_compiler_inputs(records)` | 1 | 15 | 15 | 0 |
| `catalogue_recipe_runner::run(queue)` | 2 | 59 | 59 | 0 |

The compiler audit uses a replacement map for IDs and two separate ordered sets for dependency records and explicit paths. The queue denies new dispatches after a failure and accepts outstanding completions in the same generation. The three new suites ran fresh. Earlier native logs were revalidated against unchanged inputs and Wasm ran for every suite. This publishes the last four outstanding shared interfaces. Publication does not credit the consuming Rust files.

No new coverage rung. Consumer adoption and full integration still need verification.

## Compiler input and record visits

Joined 452 files with 14,616 approvals and 8,300 residual sites on both targets. The catalogue passed 497 cases on O3, ASan/UBSan, Pilot and Wasm. Of the 79 new cases, 60 use the pinned Rust functions in a private filesystem and 19 check call order and diagnostics. The visit sweep refused 135 of 136 faults with 1 documented equivalent. A previous unbounded scan stalled under a mutation and was discarded. Another sweep showed that output alone missed an unnecessary canonicalization. The new test includes a symlink from outside the build directory into it.

The eight linked entries passed four distinct original cases. All 20 skips and replacements broke the selected case. Returning the original Rust result after K removed the effect of each fault. See joined-audit-visits.json and catalogue/oracle/provider-check.json. No test file or rung was promoted.

## Cargo directive and location replay

The joined graph has 454 sources, 14,634 approvals and 8,317 residual sites per target. All five Wasm calls passed. The catalogue passed 619 cases on O3, ASan/UBSan, Pilot and Wasm. Of those, 21 trace the pinned rerun directive loop and 101 check manifest parents, Unix joins, primary and fallback paths and invalid mode handling. The sweeps refused 56 of 57 and 65 of 66 faults respectively. Both equivalents have reasons in catalogue/mutation-survivors.tsv.

The earlier scratch assembly lacked the directive vectors. Its standalone build failed and the target run covered only the older graph. Both results were discarded. The new evidence is in joined-audit-locations.json and catalogue/oracle/location-check.json. No integration or rung change.

## Canvas integration at aa4e82d684

The aggregate covers 274 files and 117,666 lines. Rung 0 has 207 files and 93,930 lines, rung 1 has 5 and 1,772, and rung 2 has 62 and 21,964. No rung 3 or 4. By status, 25 files are complete, 14 partial, 28 replayed and 207 untouched. The new canvas rows include three at rung 1. The other five are untouched.

The 479-source join compiled with Lean on native and wasm32. Each reported 15,657 approvals and 8,836 residual sites. Five Wasm probes passed. npm run check passed, including all reference checks. The three decimal provider orders passed, and changing either the record shape or a reader signature failed the join.

Separately, all twelve builds at 451 sources passed. Seven filtered linked runs passed 169 cases and rejected 111 selection bypasses. See joined-451-consumers.json for filters, exclusions and graph digest. These results precede the canvas merge.

## Generated audit comparisons

One million generated inputs per audit reader passed against pinned Rust. The first run failed at input 258. Rust maps a final ..x component to .., while ..x/ becomes ..d. K now preserves this difference, with 13 new direct regression cases. The 632 catalogue cases passed O3, ASan/UBSan, Pilot and Wasm. The path sweep rejected 170 of 172 faults. The two overwritten initializers are documented in catalogue/mutation-survivors.tsv. The unchanged visit and location projections compared byte for byte with their previous sweep inputs.

The corrected 479-source graph passed both Lean builds, each with 15,658 approvals and 8,838 residual sites, and all five Wasm calls. Eight linked adapters passed four distinct original tests. Each of the 20 skips and replacements failed its test. All 20 controls passed when substituting Rust results. See joined-generated-audit.json and catalogue/oracle/provider-check.json. No coverage rung changed.

## Hourly declarations

The hourly declaration reader passed 54 cases, including absent and malformed environment values. The catalogue passed 686 cases on O3, ASan/UBSan, Pilot and Wasm. The first sweep exposed a missing case with one leading space. After adding two cases, 27 of 28 changes failed. The remaining edit reads continuation bytes whose invalid scalar is never whitespace.

The generator compared one million cases each for declarations, Cargo argument spans, archive and directory paths, as well as the audit readers. The 480-source graph passed native and Wasm Lean builds and five Wasm probes. The eight linked adapter checks passed with all 20 controls. See joined-hourly.json and catalogue/oracle/generated.json. Hourly application tests remain uncredited.

## Linked consumers after the canvas merge

At aa4e82d684, all 13 individual group builds passed against the 479-source graph ending in ac6f. The seven filtered linked runs passed 169 cases, including 13 in exact-macos and the ignored store eviction test run explicitly. All 111 selection bypasses were refused. Filters and ignored counts are in joined-479-consumers.json. The build log summary is joined-aa4e82d684.json. This graph predates the final dot stem and hourly changes. No whole-crate rung 3 claim.

## Compiler input planner

The 482-source graph built on native and Wasm with 15,754 approved sites and 8,921 residual sites per target. All five Wasm calls passed. The standalone catalogue passed 686 cases plus 53 Rust traces and two private planner tests on O3, ASan/UBSan, Pilot and Wasm. The planner matched one million generated streams, including requests, errors, record counts and ordered path bytes. See joined-compiler-inputs.json and catalogue/oracle/plan-check.json.

One original Cargo test passed through the planner, read, visit and normalize adapters. Ten skip or replacement controls all failed as required, and every control lost its effect when returning Rust after calling K. The first adapter build failed to convert Utf8Error and TryFromIntError to the crate Failure. The corrected shim checks ABI diagnostic encoding and reports an overflow. The first reference build used an incorrect dependency search path. The harvester now uses the actual Cargo artifact directories. Directory recursion still runs in Rust. Fault sweeps are in progress. No rung change.

## Cargo reader fault checks

The message reader passed four focused suites on O3, ASan/UBSan, Pilot and Wasm. The first sweep exposed gaps around short reason values and a cursor pointing to the array opener. The expanded suite rejected 123 of 129 faults. Six equivalent changes are explained in shared/mutation-survivors.tsv. See shared/auditwire-evidence.json for the exact inputs. This supersedes only the reader tests in joined-compiler-inputs.json.

## Linked audit command

The 482-source archive passed ./check.sh audit against a fresh offline Cargo build. Two independent overlays exercised eight provider entries and four planner or filesystem entries. Thirty controls rejected skips and changed results. All thirty lost their effect when returning Rust after K. The generated comparison passed one million streams. See catalogue/oracle/linked-audit.json. The two runs exercise overlapping cases.

## Directory traversal and hourly selection

The 484-source graph built natively and on Wasm with 15,775 approvals and 8,927 residual sites per target. Five Wasm probes passed. The standalone catalogue passed 852 cases and 55 planner cases on all three test arms and Wasm. The 46 new walk cases include 20 private filesystem traces. All 134 walker mutations failed. The 120 hourly tests refused 142 of 143 changes. The remaining initializer is overwritten on both branches.

Three original tier cases exercised six adapters. The compiler input test exercised four adapters after replacing the recursive walk. All 22 skip and replacement controls failed the corresponding case, and all 22 returned to passing when substituting Rust results after K. The tier checks cover read routing, publication stamps, admission and private paths. They do not qualify a full hourly publish. See joined-walk-and-tier.json, catalogue/oracle/tier-check.json and catalogue/oracle/walk-check.json.

## Cargo configuration

The original device_inputs_tests.rs log test passed with the K reader and failed after either skipping or replacing it. Both controls passed when substituting the Rust result. All 100 seeded faults were refused. The 72 new cases include both pinned log formats, missing CLI records and Unicode whitespace.

The catalogue passed 924 cases plus 55 planner cases on O3, ASan/UBSan, Pilot and Wasm. One million generated comparisons per reader passed, now including configuration logs and hourly products paths. The 485-source graph built natively and on Wasm with 15,784 approvals and 8,952 residual sites per target. All five Wasm calls passed. See joined-cargo-configuration.json and catalogue/oracle/configuration-check.json. No rung change.

## Planner boundaries

The initial 505-fault sweep rejected 387 changes and left 118 for review. The expanded planner suite passes 57 original-function traces and 21 private tests on O3, ASan/UBSan, Pilot and Wasm. The Wasm replay had 1,118 approvals and 583 residual sites. A fixture with an empty out_dir correctly refused to read a record outside the build tree. Its path request is now tested without servicing that read. The full fault sweep is running again. Earlier replay counts and the planner's partial status stand.

## Archive receipt and compiler input checks on 3214567e

The 486-source graph passed native and Wasm verification with 15,795 approved and 8,960 residual sites. Wasm exported 839 entries and the smoke test called five. Catalogue passed 924 ordinary checks, 78 planner checks and 60 archive receipt checks on all three native arms and Wasm. The new reader refused 85 of 91 seeded changes. The six equivalent cases are explained in catalogue/mutation-survivors.tsv.

The joined driver matched one million generated archive receipts and one million planner streams against the pinned Rust functions. Twenty linked entries passed across three probe builds. All 46 skip or replacement controls failed and all 46 passed when the caller substituted the Rust answer. A separate build removed the whole original audit module. All seven linked invocations passed there, including repeated cases for shared entry points. These targeted runs do not establish crate-wide rung 3. See catalogue/oracle/fresh-check.json.

The current compiler also reran all 436 mutations of catalogue/stream.lsrk, message.lsrk and lifecycle.lsrk. The checks refused 64/64, 49/50 and 319/322 respectively. The four survivors match the previously documented equivalent edits. The remaining historical store sweeps retain their own compiler identifiers.

The store I/O sweep on 3214567e refused 209 of 217 changes. The eight survivors match the earlier file-handle and completion invariants. All 23 I/O checks appear in the current source fingerprint.

## Clean archive retry on 3214567e

The 487-source native and Wasm build has 15,817 approvals and 8,969 residual checks. The Wasm smoke test called five of 843 exports. The catalogue build passed 974 checks plus the 78 planner and 60 receipt checks on the three native arms and Wasm. Each generated reader ran a million comparisons, now including the option index, option spelling and wrapper path. The first sweep refused 180 of 188 faults. After adding a final option test, direct native reruns refused five more. Three equivalent changes are documented. See catalogue/oracle/compile-check.json for all retested positions.

All six command controls failed, then passed under the stock substitution. The build without the stock audit module passed ten invocations, including the ignored stale-timestamp test and original local-build isolation test. They used temporary offline Cargo workspaces. These counts include repeated cases for adjacent entry points. No new test file is credited.

## Compiler input module on 3214567e

The complete audit module passed 57 pinned trace replays and 28 private checks on all three native arms and Wasm. The standalone Wasm planner has 1,170 approved and 634 residual sites. All 19 survivors of the expanded 505-fault sweep were tried again with the seven additional tests. Five were rejected and 14 have equivalent outcomes. See catalogue/oracle/plan-capacity.json, catalogue/oracle/sweeps.json and catalogue/mutation-survivors.tsv. The earlier complete_module check and million generated streams use the same planner source. The 228-line module moves from partial to complete at rung 2. Publication, resident work and four test files remain in the catalogue group.

## Wrapper publication and launcher on 3214567e

The joined 488-source graph passed native and Wasm checks with 15,833 approved and 8,970 residual sites. Wasm exported 846 entries and the smoke run called five. The standalone suite passed 1,001 cases plus 85 planner and 60 receipt checks per native arm and on Wasm. The wrapper's 26 reference traces and one private check refused 163 of 164 seeded faults. The final change is unreachable after the cleanup return.

The full linked audit passed 56 skip or replace controls and all 56 stock substitutions across 25 entries. Twelve ordinary invocations passed with the Rust audit bodies removed, including the stale-mtime test. The original device test proved that changing a wrapper changes the archive and repeating the same wrapper leaves it fresh. Generated receipts and compiler input streams each matched Rust on a million inputs. See catalogue/oracle/wrapper-check.json and joined-wrapper.json.

## Rechecking store state and catalogue arguments on 3214567e

The store machine rejected 290 of 302 faults, the remote entry rejected 21 of 21 and command arguments rejected 207 of 208. The remaining 13 changes match the reviewed equivalent rows exactly. The narrower runners reuse the same comparisons as the full replay. Argument tests include compile traces and the fingerprint now includes those providers. Pruning and store primitives are still running separately.

## Resident compilation and reuse on 3214567e

The joined 489-source graph passed with 15,853 approved and 8,983 residual sites, 849 Wasm exports and five smoke calls. The standalone replay passed 1,021 tests, 85 planner checks and 60 receipt checks on all three native arms and Wasm. A million generated cases per reader matched. Nineteen resident reference traces and a protocol test rejected 328 of 333 faults. The other five alter unused slot identities or substitute one nonzero error for another with the same transition.

Four linked entries rejected eight bypasses and returned to green on all eight Rust substitutions. Fifteen ordinary invocations passed with the stock audit module removed, including waiting across caches, an abandoned build and refusal after an input edit. See catalogue/oracle/resident-check.json and joined-resident.json. The original VERIFIED_INPUTS constant is unused in the overlay because K now supplies that path. The main module remains partial.

Pruning on 3214567e rejected 123 of 129 changes across 40 comparisons. Each survivor matched its earlier review. The initial isolated store runner stopped before seeding with "K line 266: mixed indentation". The focused runner now applies the full suite's leading whitespace conversion to the concatenated digest source. No vendored files changed. All 99 unmodified store checks passed on the three native arms before retrying the sweep.

## Cargo read classification and coverage on 3214567e

The joined 490-source graph passed with 15,878 approved and 8,999 residual sites, 854 Wasm exports and five smoke calls. Standalone results were 1,133 main tests plus 85 planner and 60 receipt tests on the three native arms and Wasm. Each generated reader matched a million cases. For read_policy, 110 original traces and two private tests rejected 155 of 165 seeded faults. After adding exact parent and key comparisons, all 12 original survivors were replayed and two were caught. The other ten have equivalent results.

The initial adapter build reported "expected item after doc comment" and "couldn't convert the error to failure::Failure". Moving the comment with the extracted method and mapping the size conversion fixed both. The original device tests then rejected all six skip and replace controls and passed with the six Rust substitutions. Eighteen ordinary invocations passed with the stock audit module removed. See catalogue/oracle/read_policy-check.json and joined-read_policy.json. Chain tracking, home freezing, the underlying OS watches and publication still need work.

## Configuration watch chains on 3214567e

The joined 491-source graph passed with 15,899 approved and 9,005 residual sites, 858 Wasm exports and five calls. The standalone suite passed 1,199 main tests, 85 planner checks and 60 receipt checks on the three native arms and Wasm. A million generated cases per reader matched. The first chain run failed cases 7, 10–16, 18 and 22 among others because the test buffer was too short for the original path. Correcting that allocation yielded 65 passing reference traces and a protocol check. Of 159 mutations, 154 were refused and five are equivalent.

The original directory swap test detected both a skipped traversal and a replaced request. Substitution of the Rust traversal passed in both runs. Nineteen ordinary invocations passed in the full overlay. See catalogue/oracle/chain-check.json and joined-chain.json.

## Frozen Cargo home on 3214567e

The joined 492-source graph passed with 15,932 approved and 9,017 residual sites, 865 Wasm exports and five calls. The expanded standalone suite passed 1,237 main tests, 85 planner checks and 60 receipt checks on each native arm and Wasm. Each generated reader matched Rust on a million inputs. A protocol test for an invalid directory-entry result outside enumeration caught one of the six initial survivors on replay. Of 260 seeded faults, 255 were refused and five change unused or equivalent temporary slot IDs.

The actual Cargo directory swap test rejected both bypasses of ancestor discovery and both bypasses of home freezing. All four Rust substitutions passed. Twenty-one ordinary invocations passed in the linked overlay. See catalogue/oracle/home-check.json and joined-home.json. The 36 reference traces use filesystem doubles. Live results cover macOS.

## Directory and symlink watches on 3214567e

The joined 493-source graph passed with 15,943 approved and 9,019 residual sites, 872 Wasm exports and five calls. The standalone suite passed 1,323 main tests, 85 planner checks and 60 receipt checks on each native arm and Wasm. Each generated reader matched Rust on a million inputs. The 84 captured OS traces and two private tests rejected all 223 faults after replay of the three initial survivors. The extra checks require a one-valued change flag, refusal of a terminal cursor phase and exact target matching.

The original device test passed with live Darwin events and detected a skipped registration and a replaced decision. Both stock substitutions passed, as did 22 ordinary invocations in the linked overlay. The Linux inotify and polling branches use deterministic OS doubles and have not run on those systems. See catalogue/oracle/watch-check.json and joined-watch.json.

The isolated store primitives passed 99 native comparisons on 3214567e and refused 325 of 326 mutations. The sole surviving change omits clearing the last padding byte immediately before base_pad256 overwrites that byte with the message length. It matches the previous review exactly.

## Loading and digesting catalogues on 3214567e

The 494-source graph passed with 15,982 approved and 9,036 residual sites, 875 Wasm exports and five calls. Standalone results were 1,357 main tests plus 85 planner and 60 receipt checks on the three native arms and Wasm. Each generated reader matched a million cases. The first draft triggered LSR0109 for out-of-order test arguments and LSR1013 for rebinding a view. A later test used the reserved word out (LSR0002). Passing immutable views to helper functions and correcting the tests fixed these. Thirty-two reference cases and two private checks rejected 219 of 220 changes after replay of 12 initial survivors. One unused digest byte has no effect.

The original four- and 32-recipe read-count case failed for both K and stock Rust under 1.100.1 with "read Rust libraries for aarch64-apple-ios" and "No such file or directory (os error 2)". The linked test binary remained on 1.100.1. With RUSTUP_TOOLCHAIN=stable (1.99.1) for the device test process, it passed, both decision bypasses failed and both stock substitutions passed. The ordinary overlay ran 23 invocations successfully with the same exception for device discovery. See catalogue/oracle/select-check.json and joined-select.json. This is supplemental device evidence. It does not close the pinned SDK gap.

## Publication paths on 3214567e

The 495-source graph passed with 16,006 approved and 9,053 residual sites, 878 Wasm exports and five calls. The three native arms and Wasm passed 1,506 main tests, 85 planner and 60 receipt checks. Each generated reader matched a million inputs. Cases 52 and 53 first failed on the dot stem in /a/..x. The repaired path implementation passed all 149 checks. An inverted exit in an earlier mutation stalled its scan. The bounded version rejected 117 of 117 changes without timeouts. The unchanged publication refusal test rejected both controls and passed both substitutions. All 24 ordinary invocations passed with the previously recorded stable runtime exception for device discovery. See catalogue/oracle/destinations-check.json and joined-destinations.json.

I missed the 40-fault cap in the 19:05 guidance for several evening sweeps, including this one. The reported historical counts are the runs actually made. I stopped an oversized publisher run before recording a result. I also found that an earlier mutation worker retried after termination, allowing a possible fifth heavy process for about 14 seconds. I verified and stopped the remaining processes from that run.

## Bounded mutation checks

The controls, shared and catalogue launchers now cap the sample at 40 faults per source. The four root controls checks sampled 68 in total and refused 67. The remaining change enlarges an existing two-slot cursor by one unused slot. A repeat with all launches forbidden reused all four results. The saved matrices include their compiler identity, vectors, replay scripts, source and provider digests. Existing full catalogue sweeps remain historical evidence while their inputs match. The equivalence check compares the sampled keys against the reviewed survivor list.

## Publication controller on 3214567e

The joined 496-source native and Wasm build recorded 16,022 approved and 9,054 residual sites, 881 Wasm exports and five calls. All three native arms and Wasm passed 1,575 main tests, 85 planner and 60 receipt checks. Each generated reader matched a million cases. The first scripted Rust provider failed with E0599 because its directory result lacked an iterator. The corrected double supplies an iterator. Both platforms in the 68 captured traces use scripted I/O. A private boundary case brings the total to 69. All 40 sampled changes were refused.

The original changed-input case detected both probes and both stock substitutions passed. All 25 ordinary invocations passed, including the supplementary device test using stable for lookup. The additional ignored interruption test passed and recompiled exactly 16 and 5 archives. The ignored catalogue_keeps_an_unkeyed_compiler_environment_read_private test failed in both K and an untouched Rust build at catalogue_publication_tests.rs:309:9 with left equal to 64 copies of a and right equal to private. Both exited 101. The fixture is ignored upstream pending admission checks on compiler environment dependencies. No replay credit is claimed for this file. See catalogue/oracle/publisher-check.json and joined-publisher.json.

## Host builds on 3214567e

The joined 497-source graph passed native and Wasm with 16,052 approved and 9,054 residual sites, 884 Wasm exports and five calls. Standalone results were 1,600 main tests, 85 planner and 60 receipt cases on the three native arms and Wasm. Each generated reader matched one million inputs. One of 40 changes survived initially because the first request accidentally depended on the unused completion fields. A private test using a false completion and a nonzero count caught it. All 40 were refused after replay.

The unchanged core_and_origin_archives_run_the_wrapper_snapshot test passed against device_cargo, host_commands and host_recipes. All six controls failed and six Rust substitutions passed. The 28 ordinary invocations passed with the previously recorded supplementary device runtime. The scripted preparation test captures the exact command order. It does not build the host applications. See catalogue/oracle/host_build-check.json and joined-host_build.json.

## Host metadata on 3214567e

The native and Wasm graph joined 501 files with 16,093 approved and 9,064 residual sites, 886 Wasm exports and five calls. The 1,600 main tests, 85 planner, 60 receipt and 50 metadata checks passed on each native arm and Wasm. Each generated reader matched one million inputs. The first reference failed E0515 by returning a borrow from a local Value. The fixed harness copies the answer before releasing that value. The metadata sweep refused 36 of 40 faults. Four equivalent changes concern unreachable zero lengths, a diagnostic shorter than its mandatory suffix or a field at the exclusive end of a complete JSON object.

The unchanged wrapper-snapshot test detected both metadata controls, and both stock substitutions passed. All 29 ordinary invocations passed with the same device runtime qualification. The metadata adapter now consumes the target or error bytes from K. See catalogue/oracle/metadata-check.json and joined-metadata.json.

## Direct helper calls on 3214567e

The joined 502-source graph passed both targets with 16,112 approved and 9,073 residual sites, 890 Wasm exports and five calls. The 1,676 main, 85 planner, 60 receipt and 50 metadata tests passed on the three native arms and Wasm. Each generated reader matched one million inputs. Of 40 sampled helper faults three survived the first replay. An out-of-order path boundary followed by a valid final offset and an exact fit test caught all three. The expanded argument suite has 121 comparisons. Its updated sample refused 39 of 40 changes. The previously reviewed initial slash flag has no effect before a component is appended.

The first flag control was insensitive in catalogue_local_compile_keeps_cargo_intermediates_inside_its_build. That case kept its role in the loader probe. The original recipe runner's independent target test calls flag directly and caught both flag controls. The four probes rejected eight controls and passed eight substitutions. All 33 ordinary invocations passed with the previously recorded device runtime exception. Evidence assembly initially refused a staged ledger created before the metadata commit. I compared its metadata source, tests and vectors, restored the missing metadata entry and verified the complete ledger delta. See catalogue/oracle/runtime-check.json and joined-runtime.json.

## Cargo rows on 3214567e

Native and Wasm accepted the 503-source graph with 16,126 approved and 9,076 residual sites, 891 Wasm exports and five calls. The three native arms and Wasm passed 1,676 main tests, 85 planner, 60 receipt, 50 metadata and 27 row tests. The generated readers each matched one million inputs. All 40 sampled changes were refused. The unmodified snapshot-launcher test caught both Cargo iterator probes and both stock substitutions passed.

The combined overlay ran 42 invocations successfully, including the previously qualified device lookup. Two cases shared the output name read, so the JSON dictionary initially retained 41 rows. Both original logs were intact. I verified and included the missing device configuration result from cfg_read.log with its provenance. The recorder now qualifies ReadFiles::read and rejects duplicate names. See catalogue/oracle/cargo_rows-check.json and joined-cargo_rows.json.

## Catalogue handoff on 3214567e

The native and Wasm graph joined 504 sources with 16,133 approved and
9,076 residual sites, 893 Wasm exports and five calls. Both new entries
rejected both controls and passed both stock substitutions. The ordinary
combined overlay passed 44 invocations with 44 recorded results, including
the supplemental device runtime described above. See joined-handover.json
and catalogue/oracle/handover-check.json.

The separate catalogue/check.sh passed in a fresh workspace. The three
native arms and Wasm passed 1,777 main, 85 planner, 60 receipt, 50 metadata
and 27 Cargo row tests. Each generated reader matched a million inputs,
235 linked results matched the original, and 11 store calls passed.
The verified ledger contains 37 units, 5,138 refusals in 5,232 samples
and 94 reviewed equivalents. The new handoff unit refused all 40 changes.
The repository check passed with 337 LLP documents and 2,371 references.
This is file evidence and leaves the whole-crate gate open.

## Inventory after 31a620780c

The six controls rows now live only in controls/coverage.csv. The
aggregate is reproducible from the 34 assignments. It checks all paths
and line counts against the pinned 274 files. Two regenerations produced
identical bytes. The 66 vendored base paths all matched published copies.
The dispatcher checks preserved both controls and supplemental hook
statuses for the normal, build and integration modes and isolated bench
mode. No new coverage follows from these dispatch checks.

| Rung | Files | Physical Rust lines |
| --- | ---: | ---: |
| 0 | 202 | 91,458 |
| 1 | 4 | 1,523 |
| 2 | 68 | 24,685 |
| 3 and 4 | 0 | 0 |

By status, 28 files are complete, 11 partial, 33 replayed and 202 untouched.
The active catalogue runs started before this merge. Their receipts retain
the older source order and graph digest.

## Catalogue file gate and watch retry

On 3214567e the initial clone test failed at catalogue_tests.rs:140
with OS error 2. Its parent target directory was missing from the
disposable workspace. Creating that directory before the first case
restored the expected result. Both stock and linked passed that case.

The combined audit on the 504-source graph stopped in the watch stock
substitution at device_inputs_tests.rs:111. The failing command reported
“rustc-LLVM ERROR: IO failure on output stream: No space left on device”.
After reclaiming lane scratch I repeated all six watch invocations with
the same executable. Both normal calls and both stock substitutions
passed. Both controls failed as required. See catalogue/oracle/watch-retry.json.
The interrupted full audit remains recorded as a failed run.

The prebuilt simulator reader restored and verified 50 of 50 private
archives in stock Rust. The stock resident test passed in 817.48 seconds.
The original pinned device publisher reported the missing iOS library
directory. The seven-archive snapshot passed with the supplemental runtime.
The new case gate checks 39 original names plus four helper calls. These
intermediate observations do not promote any test file.

## Publication file on the 504-source graph

Both initial passes completed 39 invocations. These cover 35 original
test names and four alternate-runtime repetitions. Each side had 34
passes and five failures. Failure names, toolchains, panic locations and
causes matched. The two key tests reported the missing pinned iOS
library directory. The guarded loader reported E0463 for that target.
All three passed with Rust 1.99.1 as the child runtime. The fourth
supplemental case, configuration ordering, passed on both toolchains.
The ignored library replacement and unkeyed environment assertions
failed identically. See catalogue/oracle/initial-cases.json.

All four cases of catalogue_publication_tests.rs now have linked inputs.
The restart after archive 18 compiled 16 of 34 entries. The restart
after 29 compiled five. Stock restart times were 11.23 and 8.66 seconds,
and the linked restarts took 84.82 and 91.11 seconds. These were separate
runs during large changes in host load and available disk space. Use
these timings only for diagnosis. The runs did not alternate. The changed-input
refusal passed. The two ignored failures above remain visible. The
aggregate now has 69 rung 2 files and 25,029 lines at that rung.

## Catalogue test file on the 504-source graph

The initial comparison now includes the snapshot phase and covers all
31 catalogue tests, all four publication tests and the hourly reader
refusal. Of 41 invocations per side, 35 passed and six failed for
matching reasons. The new pinned failure was the missing device library
directory during capture_reuse_catalogue. With the supplemental runtime,
stock built seven device archives and the linked path restored seven from
an independently checked copy. All seven names and SHA-256 values match.
The archive digests and control results are in catalogue/oracle/initial-cases.json.
The independent helper probe passed all four linked calls. The stock
helper and the remaining hourly publications still need comparison.

## Merge at 31a620780c and watch cursor

The 519-source graph from 14 groups built on 3214567e. Both native and
Wasm recorded 16,981 approved and 9,628 residual sites. Wasm exposed
937 functions and passed five calls. All 97 records and 646 fields
passed. The 98 shared suites ran 201 native and 201 Wasm cases. The
recipe, entry and world-lock suites added 40, 65 and 36 per target.
The targets run does not repeat their Rust references. I checked the
current source order, graph digest, shared input hashes and pins against
joined-31a620780c.json. All 66 base files matched their snapshots.
Repository checks passed for 337 LLP documents and 2,475 references.

I replaced the two Rust watch list searches with the existing K cursor.
The standalone adapter matched the freshly harvested stock operations
on 84 scripted traces, including all three platform policies. This is
separate from the earlier 504-source publication run and its old shim.
The new joined audit and hourly publication checks are still pending.

## Hourly prebuild on the 504-source graph

The original resident host, simulator catalogue and undeclared compiler
input refusal passed on both providers. Stock took 817.48 seconds for
the resident case and the linked run took 418.44 seconds. Both simulator
runs restored 50 of 50 archives in their own private stores. The tests
reported 54.45 and 5.69 seconds respectively. Different host loads and
cache states rule out a speed comparison. Neither test booted a simulator.

The fourth hourly case reproduced the missing pinned device libraries
on both sides. The comparison now covers all 39 original names and five
supplemental calls, with 37 successes and seven matched failures on each
side. See catalogue/oracle/initial-cases.json. The full device publication
on the supplemental runtime is a separate test in progress. The four-line
hourly helper awaits the stock side of its direct comparison.

## Catalogue mutation replay inputs

I reconciled all 5,232 historical rows and eight follow-up logs. The
counts remain 5,138 refused and 94 explained. The previous filtered
fingerprint covered 45 compile cases while the actual driver selected
50. The revised gate hashes the complete staged replay and its actual
count alongside the command, scripts, inputs, explanations and pins.
All 37 matched. Five independent changes to the watch inputs invalidated
that result, and the clean 86-case watch replay passed on all three
arms. No new historical mutation count is claimed. The earlier passes
above 40 remain disclosed. The current command caps samples at 40.

## Hourly helper

I compiled a separate stock probe directly against the Rust library
already built for the hourly tests. This kept the source tree running
the device publication unchanged. It called the original hourly module
with each boolean and with the prerequisite present or absent. Both
private paths succeeded, and both refusals matched the linked Cargo
example byte for byte. See catalogue/oracle/helper-cases.json.
All four catalogue test files have now been replayed. The ordinary
gate repeats the stock probe through Cargo after publication.

## Read ordering on the updated graph

Native and Wasm both built the 519 sources with the added read cursors.
Each recorded 16,986 approved and 9,629 residual sites. Wasm exposed
939 functions and passed five calls. The focused command ran 118 cases
on all three arms. Stock and linked operations matched on 115 inputs.
All four skipped or discarded calls changed the expected behavior.
See joined-reads.json and catalogue/oracle/read-traces.json.

The read file and its two consumers received 40 mutations each. Of
these 120 edits, 119 were refused and one had an existing equivalence.
The 37 current ledger entries now contain 4,810 trials, 4,730 refused
and 80 explained. They supersede the earlier three entries. The
historical and current counts must not be added together. The full
audit started before this change and still uses the earlier graph.

## Catalogue file handoff

The updated standalone catalogue check passed 1,783 main, 50 metadata,
27 Cargo row, 60 freshness and 85 audit-plan cases on all three arms and
Wasm. The standalone library has 902 approved and 420 residual sites.
See the read_update entry in catalogue/evidence.json. It distinguishes
the new build and request traces from the earlier end-to-end comparisons.

All eight files now have rung 2 evidence. The module still uses native
storage for returned Rust values, file descriptors and process handles.
K controls classification, sequencing, verification, publication and
release. The combined checker and supplemental SDK archive comparison
remain in progress. The stock failures above preclude a clean test claim.

## Dialogs

The last open group without a directory has three Rust tests and 2,335
lines. It uses UI accessibility, popover and presentation race fixtures.
I am separating their app, compiler and launch inputs from observations
that require UIKit on an isolated simulator. The full crate check was
started on the pre-dialogs catalogue graph.

## Catalogue publication comparison completed

Both arms ran 39 original cases and six additional child-toolchain
invocations. All 45 outcomes matched, with 38 successes and seven
failures per arm. This includes the original pinned device failures and
the two ignored same-size library and environment-stamp failures. The
supplemental stable child finished device publication. Both helper runs
matched on all four cache outcomes. See catalogue/oracle/catalogue-cases.json
for names, causes, hashes and the exact graph from joined-handover.json.
This receipt predates the new read cursors. The linked publisher used
independent verified copies of 100 stock entries. Its restoration time
is not a cold build measurement.

## Catalogue audit after disk recovery

The complete audit finished on the 519-source graph in
joined-31a620780c.json. The linked K providers passed a million compiler
input comparisons and a million freshness comparisons. The audit also
recorded 20 fallback, 33 Darwin and 31 Linux watch traces. Its receipt is
catalogue/oracle/audit-31a620780c.json. The two host-specific error strings
use $HOME for the home path. The later read cursors are covered separately
in the file handoff above.

The full check on the later graph reproduced the existing Swift ceiling
failure at ratchets_tests.rs:119. The lib run passed 423 tests, failed
one, ignored 43 and filtered the process-termination test.

## Dialog request checks

K generated all 37 compiler requests. Swift compiled all 37 source sets,
including the changed versions. The ABI comparison also matched 34 signing
requests, 55 launches, three spawns and the 14 accessibility build and test
requests. The expanded 241-case suite passed on each native arm and Wasm.
Lean approved 104 of 123 standalone library sites. The cursor and admission
checks have no live simulator observations.

## Dialog input replay at rung 2

All three files have replayed inputs. The Rust recorder accepted all
six accessibility plans. The three original contract files produced
three distinct plans, each observed in both development and release.
The release build with no Rust checkout available passed 241 request
and boundary checks and six plan comparisons per arm, including Wasm.
The two 40-fault sweeps refused all 80 changes without timeouts. See
dialogs/oracle/no-rust.json and dialogs/oracle/sweeps.json. No UI
assertion or simulator seed result is counted as passed.

I first pointed the joined checker at the scoped read receipt. It
stopped with "Joined graph: 'shared_interfaces'" because the receipt
contained no shared tests. The rerun uses the complete 519-source
receipt for input validation.

## Forms

This group holds eight test and helper files with 5,250 lines. Its
inputs include keyboard walks, guarded navigation, publication choices,
XCTest observation and Swift probes. The capture and product groups
have no published implementations in this checkout. Reuse devices and
keep any narrower substitute visible in research.md.

## Dialog check and combined targets

The full standalone dialog run regenerated both recorders, checked source
digests and compiled 37 Swift probes. It reproduced all 247 cases per arm
and validated the same 80 refused edits as the source-free run. The
521-file graph including dialogs built for native and Wasm with 17,062
approved and 9,637 residual sites in each. The Wasm smoke test recorded
946 exports and five calls. See joined-dialogs.json.

The earlier full crate run reached symbols and stopped that group with
"RuntimeError: stale evidence mutations.json". Both symbols receipts
use compiler 9d7587d8ff26. The checker runs on 3214567e49a7. Its regular
620 cases passed all three native modes before the metadata failure.
The group remains a failed check in this run. A private copy is
rechecking the pinned evidence. Other groups continue in order.

## Ordering dependent retry

The ordering check used its nested Cargo path for temporary socket files.
The macOS dependent failed at host/macos/src/resources_tests.rs:136 with
"path must be shorter than SUN_LEN". The same library test executable
passed all 13 active tests with one ignored in lane scratch, then passed
again with the short group directory selected by the updated checker.
See oracle/ordering-retry.json for the executable digest. The original
full run still reports the failure.

The private symbols mutation replay on 3214567e49a7 refused 134 of 136
faults. The two unchanged outcomes match symbols/mutation-survivors.tsv.
The decimal buffer covers every u64. The reserved group name is outside
the classifier's output set. Its first insertion is independent of the
replace flag. The fresh integration receipt is still outstanding.

## Forms inputs

The original identifier fixture compiled in development and release in
92.54 seconds. The other three cases supplied 17 distinct Swift inputs,
all compiled from K requests. The 36 command and product comparisons
and 37 controls passed on all three native modes and Wasm.

All seven navigation forms cases reached the request recorder. Six
produced a total of 87 profiles and twelve XCTest commands. The image
dialog case stopped before creating products. Its seed still expects
a bare view line where the current fixture has a colon. Three separate
helper calls on the stock source also failed to find their anchors.
K reproduced the refusals. The latest run passed 180 comparisons and
83 boundary checks per arm. It did not run a reply server, lease a
device or check UIKit observations.

Selection verify ran its separate drawing audit with a maximum of
1,000. It finished all 186 trials before I could stop it. This exceeded
the current 40 per file limit. The combined checker now caps that
invocation and the two uncapped drivers in seeds and haptics in their
disposable copies. I applied the limits to the upcoming seeds and haptics
stages in the existing scratch run too, retaining both original scripts
and before and after hashes. Group source files remain unchanged.

The five forms sweeps covered 200 mutations. Four equivalent results
are listed in forms/mutation-survivors.tsv. The other 196 were rejected.
The field input recorder compiled and ran all 17 input loops. The original
rotation_route_selects_its_authored_publisher test passed with 41 other
tests filtered out.

## Field input parity

Fresh Rust input construction reproduced all 17 cases, including
257 walks with 2,582 steps. K emitted the original JSON, launch words
and checkpoint paths. The ABI comparison covered 657 requests and
the independent suites checked 415 unique ones plus 27 controls.
The 11 field and rotation plans passed all 55 selection predicates.
The four forms suites passed 789 checks per native mode and Wasm.
No simulator was leased.

A fault removed the early failure exit during a maximum-count walk.
Two Rust child builds briefly ran two workers apiece while that trial
was active, for a possible fifth heavy process at 23:52 Pacific. I
paused the trial and stopped its own process tree by verified PID.
The unfinished sweep is excluded. K now rejects a count larger than
the entire output capacity before processing the list.

## Combined checker retries on 3214567e49a7

The diagnostics comparison in the original scratch tree failed first
on a missing diag/revision.lsrk. Once the reference directories were
present, it also flagged stale CLI operation sources. The combined
graph and the private checker now use the five current cli/op sources
under vendor/cli/op. All 13 publication comparisons passed. Altering
one scratch reference made the original gate fail again.

The fresh symbols adapter and stock libraries each had 423 passed,
one failed, 43 ignored and one excluded signal case. Both failures
report 23,066 Swift lines against 23,000. The ledger had 19 passes,
the consumer suites had 12 and the macOS dependent had 128 with 77
ignored. The integration command exited 1 and claims no rung 3.
The checked-in receipts retain the failure output and the single-job
Cargo setting used in scratch. The group writer's directory is unchanged.
The private checker accepted the new receipts and passed all 620
cases per arm, 20 adapter probes, 14 bypasses and 42 directed mutations.

The combined checker filters the original PID 1 termination case out
of seeds and catalogue_inputs before launching their library tests.
I also applied that filter to the upcoming checks in the existing
scratch run. The seeds runner already selects its own simctl device
set in scratch. It now runs the integration libraries and the waves
in sequence with a private home and deterministic Swift compilation.
The full run remains in progress.

The 527-source native and Wasm builds both had 17,270 approved sites
and 9,666 residual. Wasm exposed 962 exports and passed five smoke
calls. The repository check passed with 337 LLP documents, 2,475
references and no unchecked files.

## Forms handoff

All eight test files, 5,250 lines and 28 original cases, have rung 2
input coverage. Both a fresh run and an isolated build without Rust
sources passed 789 checks per arm, including the 11 plans. The fresh
run compiled all 17 Swift variants and both original non-device tests
passed. The field sweep rejected 37 of 40 changes. Its three equivalents
are the redundant UTF-8 check and two forms of the capacity shortcut.
The six ledgers total 233 refusals and seven documented equivalents
from 240 seeded changes. No faults timed out in the accepted ledgers.
The first run stopped at the equivalence review. After validating the
three results I verified the saved inputs and reran both check modes.

The aggregate has 274 files and 117,666 lines. Rung 0 has 187 files
and 81,972 lines. Rung 1 has four and 1,523. Rung 2 has 83 and 34,171.
No row claims rung 3. Navigation is next in reverse unclaimed order.
