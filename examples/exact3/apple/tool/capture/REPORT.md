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
  approved 6,630 sites with 4,166 residual.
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

## Integration findings

The broad stock and final adapter runs used the same Cargo output
directory as an earlier build of the pinned original tree. Each reported
422 passed, 2 failed, 43 ignored and 1 filtered. The two messages were

```
error: package collision in the lockfile: packages exact-canvas v0.1.0 ($LANE_ROOT/rust/canvas) and exact-canvas v0.1.0 ($CAP/exact3/canvas) are different, but only one can be written to lockfile unambiguously
Swift has 23066 lines, ceiling 23000; reduce its source
```

The cached engine-carrier library contained the original Rust path.
The checker now separates Cargo output by workspace. An isolated run
of the intermediate adapter passed 423 tests with only the existing
Swift ceiling failure. The isolated follow-up with `./check.sh resident`
passed on stock Rust and the final adapter (1/1 on each). The Swift ratchet is outside capture's ownership.
The broader comparison excludes the one signal test. Its other failures
and raw diagnostics are part of the evidence, even when stock and
adapter results agree.

The checks were run in stages while the harness was developed. The
final evidence combines those stage outputs. The two linked archives,
their bindings, the original answers and the Swift file were checked
for byte identity across the two scratch workspaces. A subsequent
integration merge added comments to the controls dependency. A rebuild
produced identical archives and bindings and the updated lead join
passed. The shared K schema snapshot is pinned at aa4e82d684. Its source
files are identified by the hashes in oracle/swift-mutations.json.

## Repository checks

`npm run check` timed out on three attempts. The gate printed
`Gate exceeded its 60-second budget.` and
`4 check(s) failed in 60.02s.` on the second run. The budget scan passed all
seven categories. The first two runs reported ETIMEDOUT for the caps
tests, issue check and LLP checker. After the integration merge the
gate passed the first three components, timed out at LLP validation
and printed `2 check(s) failed in 60.01s.` Running the remaining commands separately
gave 22/22 caps tests, `Issue format passed.` and
`ref-check: ok — 337 LLP docs, 2477 refs in 74467 files, 0 errors, 0 unchecked`.
Before the merge the validator passed 2,373 references in 66,423 files.
The separate success does not clear the gate timeout.

`git diff --check` flagged a blank line at the end of
vendor/schema/fields.lsrk on import. That file compares byte for byte
with the shared source. The vendoring rule requires retaining the line.
