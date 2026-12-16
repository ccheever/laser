# Session origin results

Experimental partial port on lane/session-g-origin. The unfiltered
gate is red. The full trace and failure outputs are in
examples/exact3/session/origin/evidence.json. The full check was run
in stages, retaining stock control results and rebuilding the linked
adapter and affected probes. The isolated K and benchmark entry points
were run directly.

| Highest evidence | Files | Rust lines | Status |
| --- | ---: | ---: | --- |
| 1 | 16 | 3,714 | 15 replayed test modules with 2,662 lines and one partial with 1,052 |
| 2 | 2 | 1,130 | Both production modules partial |
| 3 | 0 | 0 | Integration blocked |
| Total | 18 | 4,844 | No complete production file |

One of the 74 passing Rust cases lives in origin.rs. Of the 73 in the
16 test files, 72 reached K. Four of those required explicit replay of
captured children with the same expected failure. The only remaining
case constructs an Ended for the CLI sentence formatter. That belongs
to commands. The test rows have native caller evidence. They stay at
rung 1 because the full libtest programs do not run under all three
K builds. The source rows claim differential results only for the K
subset, with 398 new implementation lines.

## Checks

* Both Lean targets approved 108 sites with 24 residual each. The
  nine-group library approved 3,591 with 2,348 residual on both.
  All 49 shared records passed portable, Wasm and Rust ABI checks.
* All 90 cases passed optimized, sanitizer, Pilot and wasm32.
  Inputs included 74 private rows, 32 drain rows and four guard rows.
  The linked Rust probes matched the stock rows. One million path
  and one million document comparisons passed in the native seed loop.
* All 22 named mutations, 21 sampled kmutate faults across seven
  files and 21 binding omissions were caught. Three live observer
  bypasses and one real data-directory bypass failed as intended.
* Both registered observer runs gave the same four outcomes, including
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

## Remaining work

A full replacement needs callable K compiler, engine, partition and
resident providers. The bridge retains Rust objects, registered closure
payloads, scratch storage and some early failure paths. The CLI-only
test needs a commands provider. Rerun the full integration in a setting
that permits the original /tmp fixtures and lease inspection and has
the pinned JS tools and workspace runner. See BLOCKERS.md for the
compiler reduction, host diagnostics and test limitations.
