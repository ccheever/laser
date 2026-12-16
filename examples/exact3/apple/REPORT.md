# Apple session integration report

**Update 7 in progress.** The lead group completed rung 2 with five
source files and two test files. Both scene providers passed 134 native
loan comparisons. The 313 portable and 59 admission cases passed all
four backends. All 351 Rust observations and one million wire results
matched. The driver detected all 26 skipped calls. Stock and adapted Cargo both passed 73 Apple
tests and 29 dependent tests, with the same two Swift failures. The joined
group checks are in progress. The figures below the reproduction heading are
from the last completed run.

The crate remains at **rung 2**. Two Swift source contracts fail on the
pinned Rust tree. The native images library tests also fail to compile.
The same failures occur with the K adapters. Shipping Rust stays in place.

The nine published groups account for all 47 paths and 15,921 Rust lines
exactly once. The line counts include unported portions of partial files.

| Highest rung | Files | Rust lines |
| --- | ---: | ---: |
| 0 | 3 | 565 |
| 1 | 0 | 0 |
| 2 | 44 | 15,356 |
| 3 or 4 | 0 | 0 |

Eight complete source files account for 625 lines, three replayed tests for
1,036 lines, 33 partial files for 13,695 lines and three untouched files
for 565 lines. The three untouched paths are the Swift
font harness, product tests and native event tests. The native event
tests pass in the joined profile but send events directly to the engine.
The root lead group owns seven rows. All eight other groups are open and ready. Allocation policy
now runs in K. The runtime still requires libc and the host ABI.

## Shared interfaces and adoption

[SEAMS.tsv](SEAMS.tsv) now has **30 published and four adopted interfaces**
in [17 K modules](EXPORTS.md). No entry remains open. Adopted means a
checked consumer uses that part of the interface. It leaves the other
consumers in the ledger. [The reverse index](shared/waiting.tsv) covers 31
distinct waiting files with 12,622 lines. Counts overlap across interfaces
and include unported work. [NEEDS.md](NEEDS.md) lists the provider types
and the five paths without an Apple storage or callback dependency.
[LEAD-NOTES.md](LEAD-NOTES.md) gives exact imports and replacements by group.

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
| `ControllerRequest` | adopted | 4 | 2,583 |
| `Registry.settings` | adopted | 3 | 1,368 |
| `Registry.row_pairs` | adopted | 2 | 1,268 |
| `AppleGestureSession.queues` | published | 1 | 1,500 |
| `Notice` | published | 4 | 1,479 |
| `Nested.complete` | published | 3 | 1,097 |
| `Jobs.live` | published | 3 | 1,068 |
| `Worker.requests` | published | 3 | 1,068 |
| `SessionDrawing.retirements` | published | 2 | 972 |
| `ColumnRectC` | published | 2 | 713 |

Each [publication build](shared/checks.tsv) linked 13 archives and ran
the shared clients on native and wasm32. The last build passed 22 tests
per backend, individually and with all 17 modules imported together.
All 204 shared mutations were rejected. Native comparisons matched the
original Rust methods on 6,561 turn histories, 25 window intent pairs
and 132 wake lifetimes. Six Markdown wire cases and one preference codec
case also passed per backend against byte-identical provider K sources.
Those two platform bridges remain partial.

## Reproduction

Source the lane environment and run `./check.sh` from
`examples/exact3/apple`. The [combined evidence](combined-evidence.json)
includes the nine checks, link, shared records, native suite diagnostics
and coverage. [Lead evidence](evidence.json) includes the default
stock and adapted Cargo runs. The command returns 1. The full logs
are under CARGO_TARGET_DIR/apple-check and apple-joined/native.

The merged compiler sources match 335a4d45, update 6. Exact3 is
fa6a2bcc and rustc is 1.100.1 on macOS arm64. The integration branch
was merged through 549c1a092f. All 48 lead
provider files match upstream, including the text helper in base 007.
The additional session clients verify 39 files. The frozen records from
3ea7f314d and assignments since 8dd169da7e are unchanged.

## Results

* All 13 release archives linked and passed the smoke test.
  The independent build also passed with no Rust reference checkout.
  All 33 shared records and 165 fields passed the cross-module relay
  on native O3, ASan/UBSan, Pilot and Wasm, including edited records
  and caller-owned arenas. All 33 also passed native record slice
  tests. AppleNames imports its declarations directly.
* The nine groups passed 2,525 K tests per backend, comprising 322 lead,
  242 snapshot, 200 gestures, 1,696 other group cases and 65 additional
  controller cases. The 33 relay, 22 shared and seven provider cases
  bring the total to 2,587 per backend. The joined repeat adds no cases.
* The lead matched 351 Rust observations and the persistent owner
  passed 298 assertions. Snapshot matched 246 observations. Gestures
  matched 184. The lead's three libraries had 1,138 approved and 708
  residual Lean sites. Snapshot had 320 approved and 461 residual.
* One million wire plans matched the Rust result and rejection text.
  Of these, 33,227 passed, 52,412 needed seek and 914,361 were refused.
  Twelve additional operations each ran a million generated comparisons.
  The gesture check compared one million registrations and one million
  snapshot splits. Several operations share the same inputs.
* The lead rejected 13 seeds and six additional decoder challenges.
  Snapshot rejected 13 focused faults and the six other lead-owned
  groups rejected 46. Direct drivers detected 72 skipped calls.
  The gesture runner rejected 23 more omissions. The four controller
  controls are detailed above. The native visitor failed when either
  snapshot emission or gesture synchronization was skipped.
* Per-file samples rejected 209 of 216 lead mutations, 64 of 65
  snapshot mutations, 72 of 72 gesture mutations, 84 of 84 from
  the original six group suites and 12 of 12 controller entry mutations.
  Including the shared sample, 645 of 653 edits were rejected. Seven
  lead edits and one snapshot edit have individual equivalence explanations. The allocator replay
  covers 246 fields in 38 operation traces, including failed resize
  and the largest admissible padded layout.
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
  Separate profiles passed 11 native snapshot cases, five Ibex cases
  and three Canvas cases on both sides. These test sets overlap.
* The selector benchmark's nine-pair median for one million calls
  was 2.115917 ms for K and 1.761417 ms for Rust. The registry uses
  40 bytes. A second paired run reached 5,619,712 bytes maximum RSS.
  The [study](research.md) links the raw observations.
* Offline `npm run check` passed all 22 regression checks, issue
  validation and 2,237 references across 328 LLP documents, with
  zero errors or unchecked references. A scratch run also rejected
  a changed gesture vector, stale path counts in both ledgers, a wrong
  export signature and an incorrect group handoff length.

## Blockers

* The Swift tree has 23,066 lines against a ceiling of 23,000.
  ModuleCarrier.swift declares a static var.
* In exact-apple-images, six calls to take(None) in input_order_tests.rs
  expect a bool at lines 105, 194, 252, 336, 420 and 498 (E0308).
  navigation_tests.rs:127 has conflicting
  borrows (E0502). The full stock and adapted builds fail at the same
  seven source locations. Focused passes cannot establish rung 3.
* Scene storage, typed revision loans, hit testing, observation JSON
  and live registry callbacks remain on the host. AppleGestureStore owns
  the pending queues. The typed last-event loan, descriptors and some
  motion calls still require the provider facade.
* Text needs platform shaping and caches. Calls needs engine capability
  storage, workers, typed values and the Ibex VM. Canvas needs typed
  runs, list decoding and live frame ownership. Window needs wake lifetimes,
  application ownership and engine layout.
* Session still needs loader and exchange storage, JSON and typed
  settings, full-size editor integration, product links and allocator, panic
  and unwind hooks. The source contracts also inspect host source
  directly. The lane BLOCKERS.md gives reproductions, including the
  remaining limits on native owner dependencies, record arena views,
  writable slice prefixes and shared sums.
