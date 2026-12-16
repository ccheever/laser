# Apple tool capture

This experiment leaves shipping Rust in place. It covers the seven paths
assigned to capture. The detailed rows are in [coverage.csv](coverage.csv)
and the commands and results are in [evidence.json](evidence.json).

| Highest rung | Files | Original Rust lines |
| --- | ---: | ---: |
| 0 | 2 | 915 |
| 1 | 0 | 0 |
| 2 | 5 | 2,006 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |
| Total | 7 | 2,921 |

K owns the three source rows (1,806 Rust lines). The 121-line
clipboard row moved from partial to complete. K now expands the Swift
compiler argument recipe into ordered spans. It selects separators,
cache loans, destinations, write-error text and the first failing
step. It combines grant state with arity and standalone selection.
The host supplies fs::write, cache_flags, sdk_directory and run_swift.
The 133-line open_url_tests.rs row is replayed. The 67-line
tests/open_url.rs row moved from untouched to replayed. The release link
uses the K command scan and emitter. A test-only K library now validates
command framing, Unicode scalars and scheme admission for the original
Swift observer. Foundation still parses URLs and converts case.

## Evidence

* The Rust-free build approved 522 sites with 314 residual in capture and
  678 with 351 residual in the Swift provider. The URL replay module
  approved 23 with 8 residual. The 215-file lead join
  approved 6,673 sites with 4,188 residual.
* Optimized native, native ASan/UBSan, Pilot and Wasm each passed 1,783
  capture tests, two URL tests and one Swift generation test. The
  generator matched all 1,539 bytes. The corpus has 1,738 Rust vector rows.
* One million generated command lists (4,497,528 callbacks) and one
  million clock traces agreed. The clipboard comparison matched 14 fixed
  traces and one million generated requests, including raw paths,
  compiler arguments and partial publication. All 128 fixed and
  one million generated grant comparisons agreed. The check rejected
  each of 23 original-body substitutions and each of 23 wrong K answers.
* One million generated URLs and one million command batches matched
  the original Swift methods, with 93,168 recorded opens. All three
  independently corrupted URL ABI answers failed the original harness.
* Of 112 seeded mutations, 108 were rejected. Four equivalence arguments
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
publication checks would write outside the lane. The 862 lines in
native_callbacks.rs and 53 lines in tests/clipboard.rs stay at rung 0.
The host capabilities and K reproductions are in BLOCKERS.md. The brief
prohibits independent reviewers. No panel or adoption decision occurred.

The paired median for captured sharing emission was 1.193 times
optimized Rust (95% bootstrap interval 1.150 to 1.340). Per call the
bridge and K requested 21 allocations and 1,403 bytes versus 27 and
2,053 for Rust. The 17 raw pairs are in baseline.json. This does not
establish integrated performance or peak memory use.

## Integration findings

The complete check ran before any implementation change on compiler
3214567e. It passed 1,744 capture tests and one Swift generation test
on every execution path. The old 80 mutations retain their original
compiler and input digests. After the clipboard change another complete
run included 39 new tests. The fixed Wasm replay rejected all 16 new
mutations. No new mutation needed a second execution.

The final full check including URL replay passed. Both broad suites
passed 423 tests, ignored 43 and filtered the signal test. Both
reported the Swift ceiling failure. The held console case passed on
both builds. The URL sweep rejected all 16 faults in its fast stage.

The earlier clipboard check exited 1 on a library mismatch. Stock passed 423
tests with one failure. The linked build passed 422 with two failures.
Both ignored 43 tests and filtered one. The additional failure in
any_refused_launch_is_one_refusal_with_its_fix involved the held console
case. The exact test passed alone on both builds. The evidence in commit
7f1f7c2b83 records the failed comparison from the stage logs and the
isolated reruns. The generator binaries were replayed for their counts
because the failed comparison stopped the final evidence writer.
The common ratchet failure printed the following diagnostic.

```
Swift has 23066 lines, ceiling 23000; reduce its source
```

An earlier run also reported a package collision for exact-canvas in
Cargo.lock. Separating Cargo output by workspace fixed it on both
sides. The diagnostic and the original failed runs are in BLOCKERS.md.
The schema snapshot comes from aa4e82d684. The latest base snapshot
matches all five vendored base files byte for byte.

## Repository checks

The final `npm run check` passed in 57.11 seconds. It checked all seven
budgets, 22 caps tests, issue format and 2,477 references in 74,516
files across 337 LLP documents with zero errors and zero unchecked.
The two device boundary examples also passed on all three native arms.
Their results are separate from the 1,786 differential tests per target.

Earlier `npm run check` attempts timed out three times. The gate printed
`Gate exceeded its 60-second budget.` and
`4 check(s) failed in 60.02s.` on the second run. The budget scan passed all
seven categories. The first two runs reported ETIMEDOUT for the caps
tests, issue check and LLP checker. After the integration merge the
gate passed the first three components, timed out at LLP validation
and printed `2 check(s) failed in 60.01s.` Running the remaining commands separately
gave 22/22 caps tests, `Issue format passed.` and
`ref-check: ok — 337 LLP docs, 2477 refs in 74467 files, 0 errors, 0 unchecked`.
Before the merge the validator passed 2,373 references in 66,423 files.

`git diff --check` flagged a blank line at the end of
vendor/schema/fields.lsrk on import. That file compares byte for byte
with the shared source. The vendoring rule requires retaining the line.
