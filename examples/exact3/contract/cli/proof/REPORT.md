# Proof group handoff

The highest verified rung is 2. K owns the Lean term writers and their
worklists, including the checked, plain, component and sharing paths.
The integration adapter still needs Rust checked documents, compiler
passes and runtime support. No shipping sources or tests changed.

| Highest rung | Files | Rust lines | Status |
|---|---:|---:|---|
| 0 | 1 | 327 | shared_derives still requires compiler and runner replay |
| 1 | 0 | 0 | |
| 2 | 3 | 1,623 | Partial sources |
| 3 | 0 | 0 | Full suites failed |
| 4 | 0 | 0 | No independent review |

## Checks

* Lean approved 801 sites and retained 123 runtime checks in the
  standalone proof module. Both native and Wasm builds reported 931
  approvals and 196 residuals including imports. The separate native
  query archive reported 585 approvals and 362 residuals.
* All 259 Laser tests passed on optimized native, sanitized native
  and Pilot. All 172 Wasm document cases passed. The native sweep
  compared 1,172 successful answers with no mismatches. It excluded ten
  non-standalone inputs and four upstream admission errors.
* The mutation run refused 39 of 39 sampled faults. All 13 additional
  behavior changes produced test failures, one per implementation file.
* The public comparison matched 2,596 results byte for byte. These
  included 2,494 successes and 102 errors. This probe runs the source
  and file APIs over 324 inputs plus four missing-path calls.
* The repeated mixed-literal baseline took median 8.99 ms for Rust and
  13.55 ms for K per 10,000 owned results. K used a 962-byte reusable
  destination plus an owned copy of 418 bytes. Rust's string capacity
  was 484 bytes. See oracle/paired.txt and research.md.

## Failed checks and next step

The full check exits 1. The stock and adapted Cargo commands each
returned 101 with 1,892 observed passes, 86 named failures, 11 ignored
tests and one aborted binary. No named failure was unique to either
run. The counts include contract-difftest, which passed 98 cases,
failed four and ignored ten across its targets. The focused runs
each passed 11 of 13. Six of eight shared_derives tests passed.

The it binary reported “fatal runtime error: stack overflow, aborting”.
The separate shared_derives run exposed “left: 0, right: 1” at line 133
and “binding 0: CallLimit { pc: 19 }” at line 319. The other failed
contract targets were compile_cost, llp1248_wave1, pages, ported and
vnext. They reported an instruction budget overrun, a rejected module,
plan byte and omission differences, and runner refusals. The dependent
library failed three missing package cases involving @fixture/location
and @fixture/motion and one suggestion assertion, “not suggested without
existing block: caltrain: chooseScheme writes only none”.

The evidence records commands and named failures. The full logs live
under $CARGO_TARGET_DIR/proof in stock.log, adapt.log, stock-focused.log
and adapt-focused.log. The assigned tests exercise plans and the runner.
All twelve of their source inputs reached all four proof projections.
Completing their replay requires the driver, checked graph and runtime
producers. Rung 3 also requires passing unmodified suites. The lead
can use NOTES.md for the join and research.md for remaining ownership.

The repository check initially exceeded its 60-second budget during
reference validation. That step passed separately. After the builds
finished, npm run check passed in 20.48 seconds, including all 22 cap
tests and 2,122 references with zero errors.
