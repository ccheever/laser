# Session iOS port report

The port stops at differential coverage. The integrated check is red.
Keep the Rust implementation. The branch is lane/session-ios. The
compiler is 3214567e and Exact3 is fa6a2bcc with rustc 1.100.1.

| Highest rung | Files | Rust lines | Status |
|---|---:|---:|---|
| 0 | 26 | 10,957 | Borrowed simulator fixture and 25 test files untouched |
| 1 | 0 | 0 | No verification-only rows |
| 2 | 8 | 3,611 | Seven partial sources (3,564 lines) and one replayed test file (47 lines) |
| 3 | 0 | 0 | Mixed integration failed |
| 4 | 0 | 0 | Coordinator only |
| Total | 34 | 14,568 | All brief paths accounted for |

The line totals count the whole Rust file at its highest rung. No source
file is complete. coverage.csv gives the exact boundaries and README.md
maps the interface to K. K owns selected device and launch transitions,
lease command traversal and JSON, PID and ticket ordering, framing,
input checks, design folding and Plan publication, edit transitions and
replay matching. See BLOCKERS.md for the remaining owners.

## Results

* The native optimized, sanitizer, Pilot and Node Wasm runs each passed
  217 differential and 39 private cases. The native stress comparisons
  agreed on one million JSON and one million container path inputs.
  Fourteen real lease invocations matched in status and both streams.
* Lean approved/residual counts on each target were 598/401 core,
  381/204 Plan and 225/133 registry. All 41 named faults were rejected.
  The ten recorded kmutate samples rejected 59 of 60 changes. The
  remaining PlanText loan flag change was equivalent for this codec.
* The paired idle expiry baseline measured median 2.27 ms Rust and
  33.60 ms K per million comparisons. Separate peak RSS was 1,933,312
  bytes each. Contention was high. See bench.json.
* The mixed iOS Cargo run passed 73, failed 2 and ignored 87. One
  fixed-path test was filtered and a separate private copy with scratch
  relocation passed, included in 73. There were 2,370 K returns in 53
  named threads. Only 23 of 25 pool cases reached K. The single design
  case reached K 34 times and passed.
* Both failures reproduced on unmodified Rust. The navigation fixture
  could not find its action save line. The resident test saw a raw
  forma-unreadable error instead of the expected captured input message.
  See evidence.json and stock-resident.json for the commands and output.
* All 69 selected exact-cli tests passed with zero K calls. A separate
  exact open ios refusal reached K four times and close succeeded.
  The full dependent suite and live device flows remain unverified.
* The timed repository check exceeded its budget. Its four component
  checks passed separately with seven budget categories, 22 cap tests,
  issue format and 2,371 references in 66,348 files with zero errors
  and zero unchecked. See research.md for the timeout output.

## Operational limits

An early Apple host build used the default home cache and wrote lock
or build metadata under ~/.cache/exact3/ios-development outside the lane.
I stopped it before host publication and did not remove external files.
Subsequent checks relocated HOME and caches under scratch. No simulator
was requested. The original Rust files and compiler remain unchanged.

The next integration work requires typed compiler and Apple resident
publication support, complete session callback and reply ownership,
a device environment permitted to write its own registry, and resolution
of both upstream test disagreements. The existing check retains both
failures. Do not run simultaneous checks against the same scratch tree.
