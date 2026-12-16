# Metal display pacing

This is the experimental group in examples/exact3/gpu/metal/pacing.
The compiler pin is 3214567e, the Rust tree is fa6a2bcc and the host
is Darwin arm64. The coverage and check results are in coverage.csv
and evidence.json.

Rung 3 covers 5 files (2,160 lines). One replayed instrument (535 lines) remains at rung 0. No files are at rungs 1, 2 or 4.

The final group check rejected 37 seeded mutations. The
38-module join passed 247 Metal tests (5 ignored)
and 60 painter tests (7 ignored), including 26 named pacing, fault
and compatibility cases. Lean approved 629 sites
and retained 482 checks in the joined archive. The
joined Wasm run also verified 17 thread products.

The full window instrument exited 1 after reporting
`FAIL events: lost device: 6 threads outlived their cycles`.
The unmodified check stayed enabled. Full output is in evidence.json.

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
  directory. Lean approved 195 of 239 sites. The Wasm replay approved
  520 of 564. Both retain 44 checked sites.
* The 543 observations and seven private tests passed in 62 batches
  on native O3, ASan with UBSan, Pilot and Node Wasm. The adapter checks
  rejected 20 of 20 correct-answer substitutions.
* One million diagnostics, one million update payloads and one million
  configurations matched. Each configuration also checked two setter
  messages. Half of the plans executed the unmodified Metal schedule
  with SDK doubles. The CA branch compared the typed projection only.
  No iOS or tvOS runtime was tested.
* The two new sweeps refused 80 of 80 edits. With the three historical
  samples this is 199 refusals and one equivalent wait-cap edit.
  All samples used the same pin. The first storage sweep exposed a
  missing invalid-tag check. The first mailbox fault made Stop into
  poll and timed out after 30 seconds. The revised tests detected both.

## Matched events check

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
No repeat supersedes the failed full run.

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

## Repository checks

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
