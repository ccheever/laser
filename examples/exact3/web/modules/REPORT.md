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

## Reproduction on 3214567e

Full pins, commands and actual counts are in evidence.json. This check
uses rustc 1.100.1 and Exact3 fa6a2bcc. The forwarding tree in scratch
preserves the Rust tests and verifies their source. The web lead's types
and the reference checkout were left unchanged. Run ./check.sh for the
combined gate, ./check.sh bench for baseline.csv and ./check.sh
message-bench for message-baseline.csv.

- The five requested files now use the lead's shared map. Each remains
  partial for the independent reasons in BLOCKERS.md. The publication
  work raised no row. The five changes are 76920a2d87, 83d96badae,
  f8f411a1a1, 49a18db516 and ca651704fe in descending Rust line count.
- Native and wasm32 Lean release builds approved 2,327 sites with
  1,548 residual checks apiece. The lead assembly with sanitize
  approved 2,329 with 1,550 residual on each target. All 67 module
  exports were present. See oracle/lead-join.json.
- Each of native O3, ASan/UBSan, Pilot and wasm32 passed 216 cases,
  including 175 reference answers and 41 private checks. The separate
  wire edit and all 25 directed changes were rejected. The source
  audit found 148 declarations, nine variable needles and ten unique rows.
- The earlier 93 samples for 15 unchanged sources remain attributed
  to compiler 335a4d45. They rejected 90 faults with three documented
  equivalents. The check verifies hashes before reusing them. Only
  publication.lsrk was sampled anew. The first 16 edits exposed two
  missing checks and one equivalent. Adding invalid status and offset
  cases raised the refusals from 13 to 14. The complete-list case
  still reached a second validation in the bundle emitter. See
  oracle/publication-initial.tsv and mutation-results.tsv.
- The subsequent ./check.sh recheck used a failed read with a surplus
  offset. It repeated all 216 tests on the four targets and rejected
  15 of the same 16 edits. Only the documented zero-length equivalent
  survived. The recheck supersedes the mutation result in the combined
  run. See oracle/publication-recheck.json and mutation-survivors.tsv.
- The original seven streams, each with one million seeded inputs,
  matched on origin, policy, frame admission, message compilation,
  wire, provider graph and bridge. The bridge checks compare both
  values and diagnostics on the same inputs. A further million
  scenarios each compared five file operations to Rust with no
  differences. All five skip and five answer-replacement controls
  failed as required. See oracle/publication-results.json.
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

Seven alternating optimized pairs per workload. The ratio is K time
divided by Rust time in each pair. Bytes are requests through the Rust
allocator per batch, excluding K native allocations, stack and peak RSS.
All message answers were checked before timing. Each batch runs 2,000
passes. The first two workloads replace one file in a 16-file map.

| Workload | Calls | Median ratio (range) | Rust bytes | K path bytes |
|---|---:|---:|---:|---:|
| Flat input and output | 2,000 | 4.40 (2.94–11.68) | 26,368,000 | 5,166,000 |
| Map including host conversion | 2,000 | 15.07 (1.85–53.57) | 8,302,000 | 29,888,000 |
| Enabled pagehide | 2,000 | 4.38 (2.21–5.44) | 9,428,000 | 4,648,000 |
| 23 successful sends | 46,000 | 10.47 (3.17–14.64) | 20,564,000 | 62,220,000 |
| 35 refused sends | 70,000 | 18.16 (6.60–45.08) | 10,656,000 | 114,430,000 |

Repeated Rust controls varied from 0.05 to 7.59 times their paired
measurements across these workloads. All 35 time pairs favored Rust.
The magnitude is uncertain. No evidence supports adoption. Raw data
are in publication-baseline.csv, baseline.csv and message-baseline.csv.

## Repository checks

npm run check timed out after 60.07 seconds. All four commands timed
out within the shared deadline. Each passed separately. All seven
budget categories were within their caps, all 22 capacity tests passed,
issue format passed, and the reference check reported zero errors and
zero unchecked references in 337 LLP documents with 2,305 references
across 60,872 files. Logs are in scratch under web_modules/pub.

## Rust integration

The earlier combined run on 335a4d45 is recorded in commit 5d628fb2b8. No row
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
