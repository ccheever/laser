# Apple tool capture

This experiment leaves shipping Rust in place. It covers the seven paths
assigned to capture. The detailed rows are in [coverage.csv](coverage.csv)
and the commands and results are in [evidence.json](evidence.json).

| Highest rung | Files | Original Rust lines |
| --- | ---: | ---: |
| 0 | 3 | 982 |
| 1 | 0 | 0 |
| 2 | 4 | 1,939 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |
| Total | 7 | 2,921 |

K covers all original capture and sharing logic (1,685 lines). The
121-line clipboard row is partial. K owns grant checking, reachability,
selection, registration, Swift generation, request sequencing and the
argument recipe. The host still expands path and cache arguments, formats
filesystem errors, obtains SDK directories and invokes the compiler.
The 133-line open_url_tests.rs row is replayed.

## Evidence

* The Rust-free build approved 479 sites with 292 residual in capture and
  678 with 351 residual in the Swift provider. The 214-file lead join
  approved 6,627 sites with 4,163 residual.
* Optimized native, native ASan/UBSan, Pilot and Wasm each passed 1,744
  capture tests and one Swift generation test. The latter matched all
  1,539 bytes. The corpus has 1,738 Rust vector rows.
* One million generated command lists (4,497,528 callbacks) and one
  million clock traces agreed. All 14 raw clipboard request and failure
  traces and 128 grant comparisons matched. Each of 22 independent
  Rust-body bypasses was detected.
* Of 80 seeded mutations, 76 were rejected. Four equivalence arguments
  are in [mutation-survivors.tsv](mutation-survivors.tsv).
* Stock and linked builds passed the 17 active capture tests, including
  all three open URL cases. The dependent exact-macos library passed 13
  and its worker suite passed 24. Both active native callback cases and
  both open URL integration tests passed. The clipboard integration
  binary had one ignored test and no active tests. The capture cases
  also occur in the broader library run and must not be counted twice.

## Limits

The library test terminating_an_exited_process_is_done_and_a_refused_signal_is_not
would send TERM to PID 1 and another process the lane did not start.
The lane excludes it. Simulator installation and live pasteboard and
publication checks would write outside the lane. The standalone Swift
opener and native callback report validators have no corresponding K
entry in capture. Those three host test files stay at rung 0. The brief
prohibits independent reviewers. No panel or adoption decision occurred.

The paired median for captured sharing emission was 1.160 times
optimized Rust (95% bootstrap interval 1.146 to 1.183). Per call the
bridge and K requested 21 allocations and 1,403 bytes versus 27 and
2,053 for Rust. The 17 raw pairs are in baseline.json. This does not
establish integrated performance or peak memory use.
