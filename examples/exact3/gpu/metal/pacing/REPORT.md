# Metal display pacing

This is the experimental group in examples/exact3/gpu/metal/pacing.
The compiler pin is 3214567e, the Rust tree is fa6a2bcc and the host
is Darwin arm64. The coverage and check results are in coverage.csv
and evidence.json.

Rung 3 covers all six files and 2,695 lines on Darwin arm64. Both
sources are partial (1,271 lines). Four test files are replayed
(1,424 lines). No files are at rungs 0, 1, 2 or 4. The Apple evidence
does not establish a Linux integration run.

The post-audit group check rejected 38 seeded mutations. The
46-module join passed 247 Metal tests (5 ignored)
and 60 painter tests (7 ignored), including 26 named pacing, fault
and compatibility cases. Lean approved 969 sites
and retained 602 checks in the joined archive. The
joined Wasm run also verified 17 thread products.

The full joined display instrument passed with zero failures on the
isolated run. At immediate device loss the thread count returned to
six after 5.46 seconds. The earlier five-thread baseline failure
remains unexplained. The test uses a process-wide count.

The pre-audit window instrument exited 1 after reporting
`FAIL events: lost device: 6 threads outlived their cycles`.
The unmodified check stayed enabled. The output is in oracle/window-before-audit.txt.

## Independent audit

The audit established rung 2 on Linux. This run used the Apple host
and a Git archive with LANE_ROOT unset. The group and its cached sweep
verification also built separately with RUST_TREE pointing at a missing
directory. [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) maps each finding to
its new check. The live and stock arithmetic checks both observed nine
panics and agreed on all 22 boundary outcomes. A wrapped zero serial
remains valid and does not discard the pending loan.

## Ownership changes

Neither source row is complete. Both were already partial at rung 3.
The four test files remain byte-for-byte Rust oracles.

* src/pacing.rs (699 lines) now stores the full pending update, including
  the raw binary64 clock values, in a K cell with the shared GmPending and
  GmUpdate records. K exchanges the pending row and assigns the callback
  serial. The executor takes the same row. Rust releases native retains
  after unlocking.
* src/ffi/link.rs (572 lines) now sends a K-built GmLinkJob through the
  channel and a K-built GmLinkConfig to the new thread. K checks the
  reply and payload, keeps optional fields distinct from signed zero
  and decides whether to schedule preferred latency.

## Remaining blockers

* The weak owner and mutex loan for GmPacingShared must survive multiple
  threads and callbacks. Rust retains the Condvar, native drawable, fault
  strings and the claim. The executor still accesses the source and held
  update directly. The surface owner writes a concrete presentation
  deque and registers its handler. Its producer and reader need a shared
  row store with ordered snapshots and retained error bytes.
* A GmLinkControl or GmLinkThread token does not keep a CFRunLoop,
  Objective-C delegate, channel, weak link or join handle alive.
  Activation, exception handling, wake, weak upgrade and final drop need
  native host support. The typed arena tests cover synchronous loans.

The exact provider requests are in NOTES.md. See the lane root
BLOCKERS.md and the group's repro/ for compiler probes. All three probes
still reject on this compiler. No K source or schema belonging to another
group changed on this branch.

## Evidence

* The group library built with RUST_TREE pointing to a nonexistent
  directory. Lean approved 222 of 242 sites in the library and 637 of
  660 in the Wasm replay. These retain 20 and 23 runtime checks respectively.
* The 629 observations and eight private tests passed in 71 batches
  on native O3, ASan with UBSan, Pilot and Node Wasm. The adapter checks
  rejected 20 of 20 correct-answer substitutions.
* One million diagnostics, one million update payloads and one million
  configurations matched. Each configuration also checked two setter
  messages. Half of the plans executed the unmodified Metal schedule
  with SDK doubles. The CA branch compared the typed projection only.
  No iOS or tvOS runtime was tested.
* The two new sweeps refused 79 of 80 edits. With the three historical
  samples this is 199 refusals and one equivalent wait-cap edit.
  All samples used the same pin. The first storage sweep exposed a
  missing invalid-tag check. The first mailbox fault made Stop into
  poll and timed out after 30 seconds. The revised tests detected both.

## Display checks after the audit

The first joined run on the revised slot passed the lifecycle and
event checks but failed the final teardown threshold. All weak probes
released. The test counts every thread in the process and takes the
minimum over two seconds after cycle one as its baseline.

```text
FAIL teardown: a device lost at once: threads never came back to the first cycle's 5: 6 at the fewest over 30 s
pacing: 1 failures
```

Cargo reused that joined binary on the first attempt to run a stock
control in a second workspace. It emitted the same overlay warnings
without recompiling and the binary still exported the K slot symbol.
I excluded that output from stock evidence. The same binary also passed
the teardown-only subset with a first-cycle minimum of six. It reached
that count after 5.56 s. No thread identity was collected during the
original failure. The cause remains open. See oracle/window-first-audit.txt,
oracle/window-reused-binary.txt and oracle/teardown-audit.txt.

The revised control uses a separate Cargo target directory and checks
the slot symbol in both executables. The earlier events-only and
boundary controls separately logged a compilation of the original
Metal sources in the Rust tree.

## Matched events check before the independent audit

I ran the unchanged events subset on the joined archive and then on
the stock tree. Both commands exited 1. See oracle/events-comparison.json,
oracle/events-joined.txt and oracle/events-stock.txt. The command was
`cargo test --offline --locked -p exact-gpu-metal --test pacing -- --ignored --only events`.

| Event | Full joined run | Events only, joined | Events only, stock |
|---|---|---|---|
| Lost device | 10 to 16 threads | 10 to 15 | 10 to 32 |
| Occlusion | 9 to 10 threads | 8 to 25 | 9 to 11 |
| Rate change | Passed | Three misses | Passed |

The full run and both controls passed the per-cycle pacing-object and
device-byte checks. In the full run all three teardown probes returned
to their first-cycle thread counts. The event limit counts every thread
in the process with ps. It does not identify the owners of those threads.
The paired stock failure makes device-loss attribution uncertain. The
additional joined failures on rate and occlusion remain unexplained.
Those earlier failures remain part of the record.

The events-only failures follow, joined first and stock second.

```text
FAIL events: rate change cycle 15: updates at 11.8 Hz after setting 60
FAIL events: rate change cycle 16: updates at 4.3 Hz after setting 30
FAIL events: rate change cycle 17: updates at 31.5 Hz after setting 60
FAIL events: occlusion: 17 threads outlived their cycles
FAIL events: lost device: 5 threads outlived their cycles
pacing: 5 failures
FAIL events: lost device: 22 threads outlived their cycles
pacing: 1 failures
```

## Failures retained

The original joined and stock display runs and the refreshed baseline
exited 1 on events / rate change. The pending-update commit then passed
the full instrument. The three earlier failure sets follow, in order.
Raw logs are in oracle/window-{initial,stock,baseline,pending}.txt.

```text
FAIL events: rate change cycle 119: updates at 30.0 Hz after setting 60
FAIL events: rate change cycle 153: updates at 30.0 Hz after setting 60
pacing: 2 failures
FAIL events: rate change cycle 147: updates at 12.0 Hz after setting 60
FAIL events: rate change cycle 149: updates at 15.0 Hz after setting 60
FAIL events: rate change cycle 151: updates at 78.6 Hz after setting 60
pacing: 3 failures
FAIL events: rate change cycle 9: updates at 15.5 Hz after setting 60
FAIL events: rate change cycle 17: updates at 30.0 Hz after setting 60
FAIL events: rate change cycle 31: updates at 30.0 Hz after setting 60
pacing: 3 failures
```

The first run after the storage change failed the following boundary
test. The full message is preserved in oracle/boundaries-failure.txt.

```text
test nil_required_drawable_objects_refuse_then_real_drawable_commits_on_same_handles ... FAILED
[Reply { submission: SubmissionId(2), generation: 1, body: Committed }, Reply { submission: SubmissionId(2), generation: 1, body: Presentation(PresentSkipped) }]
test result: FAILED. 6 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.49s
```

All seven boundary cases passed separately on that exact joined build
and stock Rust, then the integration rerun passed. This case supplies
a drawable directly. The cause of the early reply is open. No test
assertion, seed, timeout or rate tolerance changed.

## Baseline

For 1.2 million latency validations per sample, the initial nine-pair
medians were 15.95 ms Rust and 10.40 ms K with peak RSS 2,179,072 and
2,113,536 bytes. A second run measured 8.47 ms and 9.39 ms with peak
RSS 2,195,456 and 2,113,536 bytes. No speed or stable timing claim
follows from these runs.

The post-audit run in oracle/bench-post-audit.csv measured median
Rust and K times of 9.16 and 10.26 ms with 2,195,456 and 2,113,536
bytes of median peak RSS. Each implementation accepted 600,000 words
in each pair.

## Repository checks before the independent audit

The final `npm run check` passed all four parts in 49.58 seconds.
The first run reached its time limit. The compiler notes
call for running each constituent check separately under load. The
budget scan passed all seven categories, budget tests passed 22 of 22,
issue format passed and ref-check verified 2,371 references with no
errors or unchecked references. The first attempt reported

```text
caps tests: spawnSync /opt/homebrew/Cellar/node@24/24.20.0/bin/node ETIMEDOUT
issues: spawnSync /opt/homebrew/Cellar/node@24/24.20.0/bin/node ETIMEDOUT
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.
4 check(s) failed in 60.04s.
```

## Isolated control at 2bd1a15840

The default check with PACING_COMPARE_STOCK=1 exited 0. The joined
window suite passed. Cargo rebuilt the original package for the stock
control. Its executable lacked the K slot symbol and its digest differed
from the joined binary. The stock instrument exited 1 on occlusion.

```text
FAIL events: occlusion: 4 threads outlived their cycles
pacing: 1 failures
```

The earlier joined device-loss teardown miss did not recur in this pair.
It occurred at a different baseline. The stock occlusion exception does
not explain it. Both complete outputs, executable digests, command exits
and observed symbols are in evidence.json under rung3.window.

## Repository check after the audit

After staging the updated evidence, npm run check passed in 45.95 s.
All seven budget categories passed, all 22 budget tests passed, issue
format passed and 2,475 references in 337 LLP documents checked with
zero errors or unchecked references.
