# Apple session integration report

The seven-file lead group reached rung 2. Its five source files are
complete and both test files are replayed. The lead also claimed the three
[snapshot paths](snapshot/coverage.csv) in 3be651feae. The other seven
groups are ready and open. Every group has a directory, check and ledger.
[GROUPS.tsv](GROUPS.tsv) retains the original assignments.

**The joined comparison matched stock. Rung 3 remains blocked.** Both
default suites failed the same two Swift source tests. Both unfiltered
native image builds reported the same seven compiler errors. No shipping
Rust was replaced.

The nine published groups account for all 47 paths and 15,921 Rust lines
exactly once. The line counts include unported portions of partial files.
The gesture writer lowered gestures.rs to rung 1 pending renewed
differential evidence. The joined replay results below do not promote
that other writer's row.

| Highest rung | Files | Rust lines |
| --- | ---: | ---: |
| 0 | 3 | 565 |
| 1 | 1 | 1,500 |
| 2 | 43 | 13,856 |
| 3 or 4 | 0 | 0 |

Eight complete source files account for 625 lines, three replayed tests for
1,036 lines, 33 partial files for 13,695 lines and three untouched files
for 565 lines. The three untouched paths are the Swift
font harness, product tests and native event tests. The native event
tests pass in the joined profile but send events directly to the engine.
Allocation policy runs in K. The runtime still requires libc and the host ABI.

## Shared interfaces and adoption

[SEAMS.tsv](SEAMS.tsv) now has **24 published and ten adopted interfaces**
in [17 K modules](EXPORTS.md). No entry remains open. Adopted means a
checked consumer uses that part of the interface. It leaves the other
consumers in the ledger. [The reverse index](shared/waiting.tsv) covers 31
distinct waiting files with 12,622 lines. Counts overlap across interfaces
and include unported work. [NEEDS.md](NEEDS.md) lists the provider types
and the five paths without an Apple storage or callback dependency.
[LEAD-NOTES.md](LEAD-NOTES.md) gives exact imports and replacements by group.

The [snapshot consumer](snapshot/research.md) now uses the shared Held
installer. K publishes accepted roots, invalidates both order caches
and serves structural and live order queries. Accessibility consumes the
live order. A refused delta preserves the previous views. The two source
files remain partial because the host still supplies typed scene storage,
hit testing and JSON. The next provider work is the scene loan and the
typed event batch in [NEEDS.md](NEEDS.md).

The earlier **apple/src/window/controller.rs (76 lines)** promotion remains in force.
Both exported signatures dispatch through the K session request. K owns
admission, optional input selection, layout defaults and the outgoing
payload. The engine and resize recorder remain separate calls. All 128
Rust traces matched. Skipping K changed 64 normal and 64 Canvas traces.
Replacing its answer changed 48 normal and 64 Canvas traces. The full
check also installs this adapter in the disposable session crate.

| Interface added or adopted | State | Remaining files | Remaining Rust lines |
| --- | --- | ---: | ---: |
| `SessionState` | adopted | 21 | 9,455 |
| `Held` | adopted | 6 | 4,018 |
| `ControllerRequest` | adopted | 4 | 2,583 |
| `Registry.settings` | adopted | 3 | 1,368 |
| `Registry.row_pairs` | adopted | 2 | 1,268 |
| `ExactReorderRow`, `ExactReorderRowEmit`, `ExactReorderVisit` (each) | adopted | 3 | 3,344 |
| `HapticEmit` | adopted | 2 | 2,539 |
| `AppleGestureSession.queues` | adopted | 1 | 1,500 |
| `Notice` | published | 4 | 1,479 |
| `Nested.complete` | published | 3 | 1,097 |
| `Jobs.live` | published | 3 | 1,068 |
| `Worker.requests` | published | 3 | 1,068 |
| `SessionDrawing.retirements` | published | 2 | 972 |
| `ColumnRectC` | published | 2 | 713 |

Each [publication build](shared/checks.tsv) linked 13 archives and ran
the shared clients on native and wasm32. The full suite passed 22 tests
per backend, individually and with all 17 modules imported together.
The earlier Update 6 sample rejected all 204 shared mutations. Native
comparisons matched the original Rust methods on 6,561 turn histories, 25 window intent pairs
and 132 wake lifetimes. Six Markdown wire cases and one preference codec
case also passed per backend against byte-identical provider K sources.
Those two platform bridges remain partial.

## Fleet build

A fresh clone of the **local merge** of integration aa4e82d684 and
lane 5b519f2765 passed `./check.sh build` in **48.892 seconds** with
system Python 3.9.6. The checkout stayed clean. The coordinator still
needs to merge the lane into the shared branch.

All nine groups built without Rust or test execution. Lean checked the
combined K on native64 and wasm32. The build linked 13 native archives.
Both outputs contained all 715 declared ABI functions and matched the
earlier lane build byte for byte. With successful outputs already on disk,
forcing either target to fail produced exit 1 and no usable stale result.

Earlier clean builds took 49.092 seconds on aa4e82d684 with just the six
build fixes and 49.563 seconds on lane 3e745f4074. The former had 707 ABI
functions. [Build evidence](build-evidence.json) lists both merge parents,
file hashes, timings and target results. The [study](research.md)
records the Python 3.9 failure and guard checks.

## Reproduction

Source the lane environment and run `./check.sh` from
`examples/exact3/apple`. The [combined evidence](combined-evidence.json)
includes the nine checks, link, shared records, native suite diagnostics
and coverage. [Lead evidence](evidence.json) includes the default
stock and adapted Cargo runs. The outer command returned 0 for failure parity.
The raw lead and gesture checks and native integration returned 1.
Both default Cargo invocations and both full native builds exited 101.
The comparison rejected seven altered reports. It caught a substituted
test name, discarded lead and snapshot answers, a changed image error
location, an extra gesture failure and each missing target build.
Logs are under CARGO_TARGET_DIR/apple-check and apple-joined/native.

The compiler reported 3214567e (Update 7). Exact3 is fa6a2bcc and
rustc is 1.100.1 on macOS arm64. The integration branch was merged
through aa4e82d684. All 50 lead provider files match upstream, including
the base 007 text helper and the plan diagnostic formatter. The session
clients verify 39 more files. The frozen record file from 3ea7f314d and
the 47 path assignments remain unchanged.

## Results

* All 13 release archives linked and passed the smoke test.
  The full check and standalone build produced byte-identical joined K
  source, native archive and Wasm module. Lean approved 10,750 sites per
  target and left 8,246 checked at runtime. The standalone build passed
  without a Rust checkout.
  All 33 shared records and 165 fields passed the cross-module relay
  on native O3, ASan/UBSan, Pilot and Wasm, including edited records
  and caller-owned arenas. All 33 also passed native record slice
  tests. AppleNames imports its declarations directly.
* The nine groups passed 2,593 K tests per backend, comprising 372 lead,
  245 snapshot, 215 gestures, 1,696 other group cases and 65 additional
  controller cases. The 33 relay, 22 shared and seven provider cases
  bring the total to 2,655 per backend. The joined repeat adds no cases.
* The lead matched 351 Rust observations and the persistent owner
  passed 298 assertions. Snapshot matched 247 observations. Gestures
  matched 191. The 215 gesture tests include three added by the lead.
  The two native catalogues matched 66 core and 68 image loans. K matched
  47 plan error strings, covering 35 main and eight nested tags.
  The lead's three libraries had 1,224 approved and 752
  residual Lean sites. Snapshot had 335 approved and 465 residual.
* One million wire plans matched the Rust result and rejection text.
  Of these, 33,227 passed, 52,412 needed seek and 914,361 were refused.
  Twelve additional operations each ran a million generated comparisons.
  The gesture check compared one million registrations and one million
  snapshot splits. Several operations share the same inputs.
* The lead rejected 14 seeds and six additional decoder challenges.
  All 26 omitted calls and all 26 changed results affected output,
  exit status or a host operation. Restoring the stock-matching answer
  after altering it restored all observations in each case. These
  controls use runtime switches in one adapted binary. Snapshot detected
  15 skipped calls and 15 altered results. All 15 restorations matched.
  It rejected 16 seeded faults. The six other groups detected 39 and rejected 46 seeds.
  The gesture runner rejected 23 omissions. The native visitor failed
  when either snapshot emission or gesture synchronization was skipped.
* On Update 7 the lead rejected 155 of 160 edits to revision, registry,
  diagnostics and admission. Five equivalences are documented. The
  fast Wasm replay also rejected all three accessibility faults. The
  [gesture comparison](oracle/gesture-sample.tsv) improved from 137 to
  144 of 144 on the same sample after testing exact queue capacity,
  successful publication, malformed viewport and row input, and
  allocation failure with retry. The first full attempt refused stale
  gesture evidence and linked only 11 archives. The new sweep used
  seed 43 with 24 edits per file and verified the current compiler pin.
* The [Held sample](snapshot/oracle/samples/held.json) rejected 40 of
  40 edits in the fast Wasm stage with two jobs. The normal check verifies
  the pin, seed, limit, 27 file hashes and the outcomes. All 34 negative
  checks of the saved sample were refused. The initial receipt parser
  conflated two operators on one line. The verifier now checks multiplicity
  against the source. The [snapshot study](snapshot/research.md) also
  records the initial result-hook compile error and fix.
* [The lead ledger](oracle/mutations.tsv) spans several compiler
  versions. It records 311 refusals in 319 trials and [eight explained
  equivalences](mutation-survivors.tsv). Prior samples for unchanged
  files remain historical. They include 64 of 65 snapshot edits,
  84 of 84 in the six other suites and 12 of 12 controller edits.
* The default suite passed 73 Apple tests and failed two on both
  sides. The dependent exact-apple-origin passed 28 tests and one
  doctest on both sides. No tests were ignored.
* With all nine adapters staged together, the focused native run
  passed 47 session library tests, two event tests and one image ABI
  test, matching stock. All eight cases from snapshot_tests.rs ran.
  The image and core catalogues matched Rust on 1,224 checks.
  The independent gesture profile also passed 58 exact-apple-inputs
  tests with two ignored. Its combined inputs and session run recorded
  138 passes, two Swift failures and two ignored.
  The separate snapshot profile passed 11 native cases on each side.
  Measured counts matched across 37 revisions. Three refusals left both
  counters at zero. The other 34 took 111 live and 112 structural steps.
  Earlier profiles passed five Ibex and three Canvas cases on each side.
  These test sets overlap.
* The earlier selector benchmark's nine-pair median for one million calls
  was 2.115917 ms for K and 1.761417 ms for Rust. The registry uses
  40 bytes. A second paired run reached 5,619,712 bytes maximum RSS.
  The [study](research.md) links the raw observations.
* Offline `npm run check` passed in 25.16 seconds after integrating
  both targets into the comparison. The previous run took 29.78 seconds.
  All seven budget categories, 22 regression tests, issue validation
  and 2,371 references in 337 LLP documents across 66,356 files passed.
  There were zero errors and zero unchecked references. Four earlier
  attempts exceeded the 60-second limit (60.13 s, 60.09 s, 60.02 s
  and 60.01 s). The last timeout reported
  `LLP references and metadata: spawnSync python3 ETIMEDOUT`. The
  individual commands also passed separately.

A repeat run initially exposed a duplicate hook export, a leftover
gesture-only example and a stale motion dependency. The [integration
notes](research.md) give the diagnostics and fixes. The final run
rebuilt the motion dependency and checked the complete default suite.

## Blockers

* The Swift tree has 23,066 lines against a ceiling of 23,000.
  ModuleCarrier.swift declares a static var.
* In exact-apple-images, six calls to take(None) in input_order_tests.rs
  expect a bool at lines 105, 194, 252, 336, 420 and 498 (E0308).
  navigation_tests.rs:127 has conflicting
  borrows (E0502). The full stock and adapted builds fail at the same
  seven source locations. Focused passes cannot establish rung 3.
* The host owns scene storage, lends revision pointers, invokes
  registry callbacks and still performs hit testing and observation
  JSON work. K selects the revision descriptor and directs release.
  AppleGestureStore owns the queues, event IDs and collected visitor
  rows. The typed event slice and motion calls still require the provider.
* Text needs platform shaping and caches. Calls needs engine capability
  storage, workers, typed values and the Ibex VM. Canvas needs typed
  runs, list decoding and live frame ownership. Window needs wake lifetimes,
  application ownership and engine layout.
* Session still needs loader and exchange storage, JSON and typed
  settings, full-size editor integration, product links and allocator, panic
  and unwind hooks. The source contracts also inspect host source
  directly. The lane BLOCKERS.md gives reproductions, including the
  remaining limits on native owner dependencies, borrowed returns,
  record arena views and shared sums. The scalar prefix case now
  passes with take_mut.
