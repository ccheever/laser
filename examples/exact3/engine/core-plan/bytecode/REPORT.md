# Core plan bytecode group

Both assigned files pass the differential check at rung 2. The
unmodified census fails on the pinned Rust tree and the K overlay,
so the full check exits 1.

| Highest rung | Files | Rust lines |
|---|---:|---:|
| 1 | 0 | 0 |
| 2 | 2 | 1,209 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

K owns the code.rs scanner, guard flow, clipboard predicates, value
domains and ordering (1,000 lines), and the queries.rs command,
scheduling, source and resource queries (209 lines). orders.lsrk
implements DependencyOrder locally. The Rust adapter supplies plan
columns, buffers and callbacks and constructs Rust return values.
No Rust test files belong to this group. The coordinator handles
the follow-up review.

## Evidence

A clean archive of 5b1959fac ran with compiler 91ed8193, Rust 1.100.1
and Exact3 fa6a2bcc. The latest compiler in the lane environment
supersedes Update 4. The standalone Lean verification passed. Lean
approved 596 of 1,600 sites in the native archive. K retains 1,004
runtime checks. The vendored text file matches base 006.

- Fresh pinned Rust output matched 3,387 committed results. These
  include 3,105 operations on 420 plan projections, 149 scan and
  literal cases, 99 guard calls and 34 flow cases. They sample the
  fixtures and boundaries. Individual Rust tests run separately
  through the adapter.
- The main suite passed 476/476 and the expanded suite passed 480/480
  on optimized native, forced checks with ASan and UBSan, Pilot and
  wasm32. The full run recorded rung2_exit 0. Use `./check.sh rung2`
  for a process exit independent of the integration suites.
- All 14 generated comparisons passed on one million inputs each.
  Several read the same input streams. The runner also checked 427
  malformed or out-of-range cases, three deep local stacks and
  reversed resource sets up to 6,000 names. No tested input trapped
  in K where Rust returned an answer.
- All six adapter bypasses failed their specific comparisons. The
  short-loan retry, persistent capacity refusal and trap probes passed.
  The adapter bounds allocation retries and discards failed results.
  A broken ABI contract still raises an error at the infallible Rust
  interface.
- The new kmutate sample across ten files detected 72/80 faults
  initially. Six survivors gained regression tests and two have
  equivalence arguments. The final check caught 29/29 named faults,
  7/7 supplemental faults and 116/116 exact wasm32 edits. These
  samples overlap. The first full run missed a disabled region
  guard. Varying only the region flag now catches it.
- All seven release scan pairs had identical checksums. The median
  paired K/Rust time ratio was 1.394. The K output buffer used
  12,304 bytes. Combined peak RSS was 2,048,000 bytes.
- The repository gate passed all four steps, including 22/22 budget
  tests and 2,089 references with zero errors or unchecked references.
  A separate release build with an empty cache and both Rust tree
  variables unset compiled both K modules successfully.

## Rung 3 blocker

The stock and K-backed Cargo suites each exited 101. exact-core-plan
had 457 passes and one failure. The dependent exact-core-cost had 35
passes and 17 ignored tests. Every test name and outcome matched.
Both census files were byte-identical. The ledger expects 81 apps and
101 plans. Both candidates contain 83 apps and 103 plans, including
frame and web-fixture/routes/appearance. The sole failing test is
app_and_declared_fixture_plans at tests/census.rs:344.

```
census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger
```

The next integration run needs a consistent upstream fixture ledger.
The pinned Rust sources and expectations remain unchanged.

The bytecode directory contains AUDIT-RESPONSE.md for the findings,
evidence.json for the full run, baseline-audit.txt for scan timings,
coverage.csv for the claims and research.md for methods and limits.
