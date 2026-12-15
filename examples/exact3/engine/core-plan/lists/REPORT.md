# exact-core-plan lists

The three assigned sources have K implementations. No shared types
changed. The Rust tree and its expected census files are unchanged.

| Original path under engine/core-plan | Lines | Highest rung |
|---|---:|---:|
| src/lists.rs | 1,018 | 2 |
| src/lists/cells.rs | 186 | 2 |
| src/lists/margin.rs | 51 | 2 |

Rung 2 covers 3 files and 1,255 lines. Rungs 0, 1, 3 and 4 each have
zero files at that highest rung. No Rust test files belong to this lane.

## Validation

The full `./check.sh` run uses compiler 9d7587d8 and Rust 1.100.1
from the pinned environment. The check writes evidence.json and
returns a failure if the stock, observed or adapted Cargo suite
fails. See README.md for the adapter boundary and research.md for
the Update 4 audit.

* Lean approved 632 sites in the release library and retained 575
  checks. The final replay suite and its wasm32 build each had
  1,892 approvals and 639 residuals. The parent source joined in
  scratch verified with 5,600 approvals and 5,453 residuals.
* The optimized, sanitizer and Pilot builds passed 824/824 tests.
  Node passed 824/824 wasm32 tests. Native replay matched 16,190
  ordered replies from 815 distinct snapshots, with zero mismatches.
  The saved string suites contain 100 margin cases and 41 advice
  and lookup rows.
* All 1,000,004 generated margin comparisons matched, including
  851,257 refusals. Both key readers matched on one million inputs
  each, including 899,996 repair misses and 900,126 lookup misses.
  All 12 generated entry probes passed and all 12 detected the
  skipped-call control.
* Of 176 sampled mutations, 173 were refused and three were
  equivalent on validated inputs. Two change an unreachable check
  after exact basis point conversion. One adds a redundant scan
  whose result is overwritten before publication. See
  mutation-survivors.tsv for the individual changes.
* Seven margin benchmark pairs each processed 370,000 calls per
  implementation. Median elapsed time was 97.2 ms in Rust and
  243.4 ms in K. Both median peak RSS values were 11,648 KiB.
  This shared-machine comparison covers only parsing and resolution.

## Integration blocker

Both stock and K-linked exact-core-plan ran 457 passing tests and
one failing test. All 195 library tests and both large grid cases
passed. The observer added one passing test. The dependent
exact-core-cost passed 25 and ignored six in each run. The complete
multiset of original test names and outcomes agreed in all three
runs. Cargo exited 101 in each.

```text
test app_and_declared_fixture_plans ... FAILED
thread '<unnamed>' panicked at engine/core-plan/tests/census.rs:344:9:
census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger
error: 1 target failed:
    `-p exact-core-plan --test census`
```

All three candidate files begin with 83 apps and have SHA-256
`7158f7fd9ec1f0291dd2eee8151f9d7bc5ff4577443726eaf55cad303ecdc904`.
The default ledger expects 81 apps and 101 plans. The reference
produces 83 apps and 103 plans. It includes `frame` and
`web-fixture/routes/appearance` and reports three scroll style
gaps for `apple-appearance` where the ledger shows zero.
Rung 3 requires a passing pinned reference and adapter suite.
Reconcile the census in the reference before rerunning integration.
The lane did not alter the ledger or suppress the test.

The first K-linked attempt was interrupted during two large grid
tests because projecting a complete plan per declaration was too
slow. The repeat used local views for those queries. The Lean loop
bound and slice lifetime workarounds are recorded in research.md
and the lane BLOCKERS.md. They do not block these three files.
The remaining provider links for a full K session are outside this
group. No shipping Rust was replaced.
