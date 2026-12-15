# Static web modules port

Experimental branch lane/web-g-modules. Keep shipping Rust. The combined
gate exited 1. The Unicode comparison, web suite and dependent are red.
No integrated pass or speed parity. See coverage.csv for the ten assigned paths and
README.md for the ownership boundary.

| Highest rung | Files | Rust lines | Meaning |
|---|---:|---:|---|
| 0 | 3 | 525 | Partial tests with upstream or engine inputs |
| 1 | 2 | 409 | Preview and both linked local tests |
| 2 | 5 | 1,847 | Complete message compiler and four partial source rows |
| 3 or 4 | 0 | 0 | No integrated pass or audit |
| Total | 10 | 2,781 | 2,057 source and 724 test lines |

A partial file's rung describes the compared operations in its notes.
Only world_message.rs, 109 Rust lines, is complete. The 199-line
local_tests.rs is replayed. The other test rows are partial.

## Reproduction on 335a4d45

Full pins, commands and actual counts are in evidence.json. This check
uses rustc 1.100.1 and Exact3 fa6a2bcc. The forwarding tree in scratch
preserves the Rust tests and verifies their source. The web lead's types
and the reference checkout were left unchanged. Run ./check.sh for the
combined gate, ./check.sh bench for baseline.csv and ./check.sh
message-bench for message-baseline.csv.

- After merging snapshot 007 and the new sanitizer, native and wasm32
  Lean releases each approved 2,161 sites and retained 1,468 dynamic
  checks. The lead's separate assembly with sanitize approved 2,163
  with 1,470 residual on each target. All 62 module functions appeared
  in both artifacts. See oracle/lead-join.json.
- Optimized native, ASan/UBSan, Pilot and wasm32 passed 210 cases each,
  comprising 175 harvested Rust answers and 35 private checks. The
  separate wire fault and all 20 directed changes were refused.
- The initial 205-case run across all 15 K files rejected 87 of 93 mutations.
  All 40 message edits and 37 of the 40 common helper edits failed.
  The three equivalent edits in common.lsrk are explained individually
  in mutation-survivors.tsv. See oracle/initial-mutations.tsv for that run.
- The other three survivors exposed missing tests for a full diagnostic
  buffer, a non-object graph input and quoted world options. Five new
  tests include those cases and two integer and offset boundary checks.
  ./check.sh recheck matched both pins and the production source hash,
  passed 210 cases on each target and rejected all three repeated faults.
  See oracle/recheck.json. Commit b6eeb81dd1 preserves the original
  failing mutation status and full integration output.
- The final sweep on 007 rejected 90 of 93 edits, with only the three
  explained equivalents surviving and no timeout. All 15 source files
  ran against the expanded replay. See mutation-results.tsv.
- The source check found 138 declarations, eight variable-needle sites
  and ten unique rows. New tests cover unequal slices, nonzero offsets,
  short writes, malformed layouts, stale replies and exact diagnostics.
- Seven seeded streams of one million cases each matched Rust on origin,
  policy, frame admission, send, wire, provider graph and bridge. Both
  the values and the public errors were compared for the same bridge
  inputs. There are seven million generated inputs across these checks.
- The separate origin probe passed 11 of 13. The two additional Unicode
  hosts in oracle/origins.tsv still fail. No general IDNA claim.
- The Rust message adapter returned the 58 harvested answers. Skipping
  either K binding failed that replay. See oracle/skip-message.json.
- In the separate reduced runs, five boundary checks passed and four
  demonstrated the remaining import, target, Unicode and products gaps.
  See repro/results.json. The reduced octet loop now verifies.
- The current run supersedes the earlier compiler's full-integration.json
  and oracle/full-*.txt. Those files are historical, with no current
  rung credit.

## Performance

The completed message compiler matched all 58 answers before timing.
Each workload used seven alternating optimized pairs of 2,000 passes
through its rows, including the adapter's per-call packing. Byte counts
are Rust allocator requests per batch.

| Result | Calls | Paired K/Rust median (range) | Rust bytes | K with adapter bytes |
|---|---:|---:|---:|---:|
| 23 successful inputs | 46,000 | 6.71 (6.15–7.55) | 20,564,000 | 62,220,000 |
| 35 refusals | 70,000 | 17.59 (16.52–20.56) | 10,656,000 | 114,430,000 |

Repeated Rust controls ranged from 0.86 to 1.25 on answers and 0.85
to 1.10 on refusals. All 14 pairs favored Rust. See research.md for
the workload boundaries and the preliminary sample.

Seven optimized pairs of 2,000 enabled pagehide calls measured a median
paired ratio of 4.33 times Rust's elapsed time for K, ranging from 3.17
to 5.53. The repeated Rust controls ranged from 0.58 to 1.15. Requested
bytes through the Rust allocator per batch were 9,428,000 for Rust and
4,648,000 for K with its adapter. Native memory and peak RSS were not
measured. There is no integrated performance evidence for adoption.

## Repository checks

The repository command npm run check exceeded its 60-second budget.
The final attempt reported four failures in 60.10 seconds. The first
checks used enough time that the remaining commands timed out. All four
passed separately, with seven budget categories, 22 capacity tests, the
issue format check and 328 LLP documents with 2,233 references across
54,177 files. The earlier timeouts took 60.07, 60.06 and 60.01 seconds.
Raw logs are under scratch.

## Rust integration

The final combined run is recorded in commit 5d628fb2b8. No row
reaches rung 3. Every suite ran with its original test sources.

| Suite | Passed | Failed | Ignored |
|---|---:|---:|---:|
| Selected stock web controls | 478 | 2 | 117 |
| Full web with the K adapter | 1,040 | 44 | 250 |
| Stock routes | 86 | 5 | 21 |
| Routes with the K adapter | 86 | 5 | 21 |

The linked web tests made 13,266,145 successful calls to 54 distinct
native bindings. For every one, forcing just that binding to return
early failed a previously passing test. No observed binding survived
or went unpaired. Eight other exports were not directly observed in
that suite. Both message bindings were observed four times each.
Routes made 206,906 calls across 23 bindings. See integration.json.

The linked web library passed 455 and ignored 117. Both local tests,
both pinned module tests and all 13 static-data page tests passed.
Products passed eight and failed two. Brotli output was 300 bytes
against 294 on both paths. Passing a Rust test that refuses upstream
does not establish K coverage of the refusal.

All 43 failures from the earlier compiler's linked suite failed again
on stock Rust in a separate targeted run. Those names account for 43
of the current 44 failures. Matching names alone cannot establish that
the failures have the same cause. See
oracle/stock-cases.json and the matching diagnostics. Some browser
checks need the missing playwright-core package. Both routes runs
failed the same five cases, including two missing publication records,
a split release byte delta, a keyboard fixture and a source-line limit.

The extra web failure in both full runs on 335a4d45 was the mechanism
matrix. The first run, b6eeb81dd1, refused owned-delayed-state with
design-token. The updated run refused native-readonly with design-mode.
Both reported BadColor for TextColor. Stock Rust and the corresponding
linked binaries passed in isolation. All four latest single-test
controls with and without the trace setting passed. See
oracle/matrix-reruns.json and oracle/matrix-controls.json. The full
ten-test matrix binaries also passed separately with two test threads
and no tracing. See oracle/matrix-binaries.json. The full-suite failures
remain unresolved.

## Remaining scope

See BLOCKERS.md for each dependency, line share and reproduction.
Contract provider resolution, module-schema API objects, Oxc import
analysis, full URL validity, route and expression facts, constant
projection, source ranges and confined descriptor operations remain
upstream. The test rows also depend on target rejection, application
import checks and engine steps that run before or outside this group.
No panels or external reviews were convened under the lane restrictions.
