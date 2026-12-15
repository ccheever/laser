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

The full `./check.sh` run uses compiler 91ed8193 and Rust 1.100.1
from the pinned environment. The check writes evidence.json and
returns a failure if the stock, observed or adapted Cargo suite
fails. See README.md for the adapter boundary and AUDIT-RESPONSE.md
for the independent audit findings and new checks.

* Lean approved 634 sites in the release library and retained 580
  checks. The final replay suite and its wasm32 build each had
  1,930 approvals and 650 residuals. The parent source joined in
  scratch verified with 5,836 approvals and 5,702 residuals.
* The optimized, sanitizer and Pilot builds passed 832/832 tests.
  Node passed 832/832 wasm32 tests. Native replay matched 16,440
  ordered replies from 821 distinct snapshots, with zero mismatches.
  The saved string suites contain 100 margin cases and 41 advice
  and lookup rows.
* All 1,000,004 generated margin comparisons matched, including
  851,257 refusals. Both key readers matched on one million inputs
  each, including 899,996 repair misses and 900,126 lookup misses.
  All 12 generated entry probes passed and all 12 detected the
  skipped-call control.
* The audit control matched all replies. M4 changed two nested
  arm replies, M7 one Reachend finding and M11 all 154 prefilled
  rule replies. A separate raw-order test refused M6. All eight
  deep chain requests passed and all 16 malformed chains were
  refused with untouched output.
* All ten kmutate campaigns passed the pristine control. Of 176
  sampled mutations, 174 were refused. Both survivors change an
  unreachable check after exact basis point conversion. There
  were no timeouts. mutation-survivors.tsv also retains the earlier
  equivalent query change, which was absent from this sample.
* Seven margin benchmark pairs each processed 370,000 calls per
  implementation. Median elapsed time was 56.1 ms in Rust and
  233.8 ms in K. Both median peak RSS values were 11,648 KiB.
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
