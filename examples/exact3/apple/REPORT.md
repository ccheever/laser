# Apple session integration report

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

Five source files are complete, three test files replayed, 36 files
partial and three untouched. The three untouched paths are the Swift
font harness, product tests and native event tests. The native event
tests pass in the joined profile but send events directly to the engine.
The lead owns 46 rows and the gesture lane owns one. Allocation policy
now runs in K. The runtime still requires libc and the host ABI.

## Shared interfaces

All ten seams in [SEAMS.tsv](SEAMS.tsv) are published. Their [path
map](shared/waiting.tsv) contains 34 distinct Rust files and 13,021
original lines. Files can appear under several interfaces. These
counts describe dependencies. They do not measure translated code.
The five remaining unfinished files depend directly on Swift, platform
resources or provider types. [NEEDS.md](NEEDS.md) lists provider
ownership and [LEAD-NOTES.md](LEAD-NOTES.md) gives the group imports.

Fourteen shared-client tests passed on each backend, both independently
and with all ten modules imported together. All 120 new
mutation trials refused the edit. The native comparison matched the
original Rust methods on 6,561 turn histories, 25 window intent pairs
and 132 wake lifetimes. The K modules are ready for group adoption.
The existing coverage rows stay at their measured rungs.

## Reproduction

Source the lane environment and run `./check.sh` from
`examples/exact3/apple`. The [combined evidence](combined-evidence.json)
includes the nine checks, link, shared records, native suite diagnostics
and coverage. [Lead evidence](evidence.json) includes the default
stock and adapted Cargo runs. The command returns 1. The full logs
are under CARGO_TARGET_DIR/apple-check and apple-joined/native.

The merged compiler sources match 335a4d45, update 6. Exact3 is
fa6a2bcc and rustc is 1.100.1 on macOS arm64. All 48 lead provider
files match upstream, including base snapshot 006. The published
assignments and frozen record source from 3ea7f314d are unchanged.

## Results

* All twelve release archives linked and passed the smoke test.
  The independent build also passed with no Rust reference checkout.
  All 33 shared records and 165 fields passed the cross-module relay
  on native O3, ASan/UBSan, Pilot and Wasm, including edited records
  and caller-owned arenas. All 33 also passed native record slice
  tests. AppleNames imports its declarations directly.
* On each backend, 2,447 K tests passed across nine groups. The lead
  accounts for 322, snapshot 242, gestures 187 and the other six
  groups 1,696. The record relay is counted separately.
* The lead matched 351 Rust observations and the persistent owner
  passed 298 assertions. Snapshot matched 246 observations. Gestures
  matched 179. The lead's three libraries had 1,138 approved and 708
  residual Lean sites. Snapshot had 320 approved and 461 residual.
* One million wire plans matched the Rust result and rejection text.
  Of these, 33,227 passed, 52,412 needed seek and 914,361 were refused.
  Twelve additional operations each ran a million generated comparisons.
  Several operations share the same inputs.
* The lead rejected 13 seeds and six additional decoder challenges.
  Snapshot rejected 13 focused faults and the six other lead-owned
  groups rejected 46. Direct drivers detected 72 skipped calls.
  Separately, the native visitor failed as expected when either
  snapshot emission or gesture synchronization was skipped.
* Per-file samples rejected 209 of 216 lead mutations, 64 of 65
  snapshot mutations, 12 of 12 gesture mutations and 84 of 84 from
  the six remaining groups. Seven lead edits and one snapshot edit
  have individual equivalence explanations. The allocator replay
  covers 246 fields in 38 operation traces, including failed resize
  and the largest admissible padded layout.
* The default suite passed 73 Apple tests and failed two on both
  sides. The dependent exact-apple-origin passed 28 tests and one
  doctest on both sides. No tests were ignored.
* With all nine adapters staged together, the focused native run
  passed 47 session library tests, two event tests and one image ABI
  test, matching stock. All eight cases from snapshot_tests.rs ran.
  The image and core catalogues matched Rust on 1,224 checks.
  A repeat with the previous adapted build cached reproduced the
  entire native comparison, including the seven compilation errors.
  Separate profiles passed 11 native snapshot cases, five Ibex cases
  and three Canvas cases on both sides. These test sets overlap.
* The selector benchmark's nine-pair median for one million calls
  was 2.115917 ms for K and 1.761417 ms for Rust. The registry uses
  40 bytes. A second paired run reached 5,619,712 bytes maximum RSS.
  The [study](research.md) links the raw observations.
* Offline `npm run check` passed all 22 regression checks, issue
  validation and 2,169 references across 328 LLP documents, with
  zero errors or unchecked references.

## Blockers

* The Swift tree has 23,066 lines against a ceiling of 23,000.
  ModuleCarrier.swift declares a static var.
* In exact-apple-images, six calls to take(None) in input_order_tests.rs
  expect a bool (E0308). navigation_tests.rs:127 has conflicting
  borrows (E0502). The full stock and adapted builds fail at the same
  seven source locations. Focused passes cannot establish rung 3.
* Scene storage, typed revision loans, hit testing, observation JSON
  and registry callbacks remain on the host. Gestures retains typed
  event queues, descriptors, callback objects and some motion calls.
* Text needs platform shaping and caches. Calls needs engine capability
  storage, workers, typed values and the Ibex VM. Canvas needs typed
  runs, list decoding and frame ownership. Window needs wake lifetimes,
  application ownership and engine layout.
* Session still needs loader and exchange storage, JSON and typed
  settings, editor wire, product links and physical allocator, panic
  and unwind hooks. The source contracts also inspect host source
  directly. The lane BLOCKERS.md gives reproductions, including the
  remaining limits on native owner dependencies, record arena views,
  writable slice prefixes and shared sums.
