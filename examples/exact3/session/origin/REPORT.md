# Session origin results

Experimental partial port on lane/session-g-origin. Stock and linked tests
share failures. The differential check requires the same failures
by name, multiplicity and counts. The integration gate remains red.
See examples/exact3/session/origin/evidence.json for the outputs.
The first full check after the changes caught an extra private
test in a stale stock binary. The entire stock control was rebuilt
and rerun after fixing the scratch timestamps. See BLOCKERS.md.

| Highest evidence | Files | Rust lines | Status |
| --- | ---: | ---: | --- |
| 1 | 16 | 3,714 | 16 replayed test modules |
| 2 | 2 | 1,130 | Both production modules partial |
| 3 | 0 | 0 | Integration blocked |
| Total | 18 | 4,844 | No complete production file |

One of the 74 passing Rust cases lives in origin.rs. Of the 73 in the
16 test files, 72 reached K. Four of those required explicit replay of
captured children with the same expected failure. In closed.rs
the remaining case calls the CLI directly. Its five Ended inputs
now run through a K formatter in the oracle. K groups the edits,
selects the plural and formats the timeout. The comparison checks
every message in order. Production CLI ownership stays with commands.
The test rows stay at rung 1 because the full libtest programs do
not run under all three K builds. The source rows claim differential results only for the K
subset, with 493 new implementation lines.

## Checks

* Both Lean targets approved 107 sites with 27 residual each. The
  14-group library approved 4,568 with 2,943 residual on both.
  All 49 shared records passed portable, Wasm and Rust ABI checks.
  The 16-group join failed on duplicate names in host_edits and
  hosting, and in archive and inspect. The smaller join omits
  hosting and inspect. Both logs are in oracle/joined*.json.
* All 94 cases passed optimized, sanitizer, Pilot and wasm32.
  Inputs included 74 private rows, 32 drain rows and four guard rows.
  The linked Rust probes matched the stock rows. One million generated paths
  passed normalization and paged root comparison. Another million
  document comparisons passed in the native seed loop.
  Two million host values matched the Rust decoder, including
  647,390 accepted writers.
* All 28 named mutations and 27 sampled kmutate faults across 9
  files were caught. All 25 binding omissions and all 25 substituted
  answers were detected. Three live observer
  bypasses and one real data-directory bypass failed as intended.
* Both registered observer runs gave the same five outcomes, including
  two publications at clean close. All 73 ordinary origin cases and
  the single ignored hourly case passed on both sides.
* Exact-session passed 248, failed 195 and ignored 76 per control.
  Exact-session-host-engine passed 14 of 14. Exact-engine-js-carrier
  passed 9 and failed 45. No failure names were unique to either side.
* The four repository checks passed individually after an initial
  combined timeout. The combined retry passed in 22.80 seconds.
  All seven budgets, 22 cap tests, issue format and
  2,307 references across 337 LLP documents passed.
* Eleven alternating batches of one million drain tests had medians
  of 1.04 ms for Rust and 1.52 ms for K. The separate allocator
  measurement counted 42,187,500 bytes on Rust errors and zero in
  the K boolean predicate. This excludes live error construction and
  worker memory. No parity or memory advantage is claimed.

## Changes in origin.rs

K records now own directory traversal, the selected JSON fields
and the result of parsing and validating an identity. The K launch
pump chooses how to handle early failures. The fixed restart text
comes from K at build time. Rust no longer caches the string.
After the transport update K also chooses destination resolution,
paged component comparison and the canonical-root retry.

## Remaining work

A full replacement needs callable K compiler, engine, partition and
resident providers. The bridge retains Rust objects, registered closure
payloads, scratch storage and some early failure paths. Rerun the full integration in a setting
that permits the original /tmp fixtures and lease inspection and has
the pinned JS tools and workspace runner. See BLOCKERS.md for the
compiler reduction, host diagnostics and test limitations.
