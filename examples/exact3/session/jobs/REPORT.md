# Session jobs

Keep shipping Rust. Neither source qualifies as complete. No row
changed rung in this pass. The five rows cover 1,554 Rust lines on
lane/session-g-jobs. The baseline at de39458262 and the two ownership
runs used compiler 3214567e49a7c269f30b969994aa3e2fde1541a2.

| Rung | Files | Rust lines | Status |
|---|---:|---:|---|
| 0 | 1 | 186 | One untouched iOS test file |
| 1 | 0 | 0 | |
| 2 | 4 | 1,368 | Two partial sources and two replayed test files |
| 3 | 0 | 0 | |
| 4 | 0 | 0 | |

## What moved and what remains

* In 3dd5a2671b K takes over the worker payload record, key and
  host references, directory formatting and byte ranges, URL, stage
  and elapsed time, verdict text and optional string checkpoint.
  The 386 lines in handles.rs still need a lossless session API owner
  for arbitrary JSON results and diagnostics. Clocks, stage file I/O,
  thread operations, panic capture and channel sends stay on the host.
* In f51e728215 K selects the SetStyle and SetToken fields from
  borrowed Value children, validates shape, reads app.json, selects
  the design path and emits the 44 Forma role rows. K controls the
  retained design slot. The 355 lines in paint_requests.rs still call
  Rust edit::valid_offer for style property and literal validation.
  The editing provider needs dynamic writes and platform metrics.
  The host still reads files, checks metadata, locks and posts messages.
* The 477-line handles and 150-line web test files remain replayed.
  The 186-line handles_ios.rs test creates and deletes simulators
  outside the lane. The small launch request at d1fc37d06f reaches
  the host boundary without a verdict. It does not replay that test.

See the lane's BLOCKERS.md, jobs/repro and jobs/NOTES.md for the three
reproducers and provider requests. Single u32 loans still limit the
primary key and predecessor tables, manifest and Forma inputs. Worker
metadata can span multiple loans. Very large inputs and deep structures
remain unresolved. No jobs ABI entry takes floating arguments.

## Final group check

The whole check ran unchanged before edits and once for each source
change. The final jobs/check.sh exited zero for matched results and
controls. jobs/evidence.json records rung3.passed as false. It includes
the names and failure output for both Cargo runs, which exited 101 for
each of the first two suites. No extra failures appeared through K.

| Suite, per implementation | Passed | Failed | Ignored | Stock seconds | Linked seconds |
|---|---:|---:|---:|---:|---:|
| exact-session | 432 | 11 | 76 | 426.188 | 485.473 |
| exact-session-verify | 114 | 6 | 16 | 162.298 | 207.042 |
| handles_web hourly | 1 | 0 | 0 | 35.528 | 19.932 |

All six default jobs cases passed on each implementation. Counts
exclude nested libtest children. See scratch/paint6/full.log and
scratch/target/{stock,linked}-*.log for the commands' output.

* Lean approved 196 sites with 140 residual on each target. All
  68 stock vectors matched. All 89 jobs cases passed on native-o3,
  native-asan-ubsan, Pilot and wasm32.
* Six million generated comparisons covered one million each of
  host names, offers, worker payloads, Forma lookups, host records
  and manifests. Forma had 500,078 hits and 33,310 additional
  rejected designs. The visitor returned 119,987 styles, 105,822
  tokens and 774,191 refusals. Path discovery found 755,373 paths
  and reported 244,627 missing. The oracle also compared 48 actual
  filesystem fixtures and every one of the 750 role bytes.
* Direct tests caught 84 of 84 faults on 42 exports. The adapter
  rejected 123 of 123 controls on 41 live bindings. One instrumented
  build selects each skip, corrupted return and stock substitution
  in a separate process. The stock controls use observed Rust results
  and projections for private representations. The parser control
  covers the status word, preserving its private tape length. The
  scalar ses_paint_publish is consumed directly by host_edits.
* All 28 fixed seeds were rejected. Eight samples rejected 296 of
  311 mutations. The 15 equivalents have individual explanations
  in mutation-survivors.tsv. Unchanged samples retain their pins.
* The full lead joined and k-only checks both stop before jobs at
  the stale checks copy of vendor/contract/syntax/members/test_steps.lsrk.
  It has 3,338 bytes against the provider's 3,790. With only jobs
  and shared, the archives built on both targets. The default Wasm
  linker avoids the custom stack conflict with cross-module arenas.
  That subset passed 137 cases per arm, including 48 shared cases.
  See scratch/paint6/{joined,k-only,subset}.log.

## Cost and adoption

Seven alternating pairs for one million Unix host component checks
gave a median K/Rust ratio of 0.318, spanning 0.105 to 0.885.
Rust/Rust ranged from 0.488 to 1.015. Peak RSS reached 2,605,056
bytes for K and 2,588,672 for Rust. The timings above include debug
builds. The predicate benchmark excludes integrated runtime and
memory. Measure registry prefix copying, retained payloads and cold
and cached paint paths together before adoption. No panel was run
under the lane's restriction on reviewers.

## Repository gate

npm run check passed in 37.65 seconds. All 22 budget tests and
issue format passed. The reference check covered 337 LLP documents
and 2,475 references with zero errors and zero unchecked. See
scratch/paint6/npm1.log.
