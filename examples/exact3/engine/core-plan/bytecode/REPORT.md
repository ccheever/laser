# Core plan bytecode group

Both assigned files have complete K implementations at differential
rung 2. The integration check remains red on the pinned census.

| Highest rung | Files | Rust lines |
|---|---:|---:|
| 1 | 0 | 0 |
| 2 | 2 | 1,209 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

code.rs contributes 1,000 lines and queries.rs contributes 209.
K owns scanning, admission decisions, value domains, dependency
ordering and static queries. Rust lends plan columns, buffers and
callback implementations and converts the returned values. orders.lsrk
implements DependencyOrder locally. No test files belong to this group.

## Compiler refresh

- The release library and standalone Lean verification passed with
  compiler 2f0700f0. Native compilation approved 592 sites and retained
  963 residual checks.
- Rust 1.100.1 reproduced all 3,358 committed results, including 3,091
  operations on 410 plan projections, 149 scans, 94 guard calls and
  24 guard flows. All 463 tests passed on optimized native, forced
  checks with sanitizers, Pilot and wasm32. With four additional
  private tests, 467/467 passed on each target. This is a sample of
  fixtures and boundaries. It does not isolate every Rust test input.
- The refresh fixed a resource query where equal UTF-8 names had
  different pool indices. A test case with one row filtered
  out now returns the first matching index. Alias tests also check
  short and long spans and mismatches at both ends.
- All 26 main and seven supplemental named faults failed replay.
  kmutate sampled 40 changes in each of ten files. The first sweep
  caught 293/400. Of the 107 survivors, 105 gained tests and two
  have equivalence arguments in mutation-survivors.tsv. A second
  query sweep caught 39/40, and a test now catches the remaining edit.
  The final check rejected 108/108 exact edits, including alternate
  sites for two ambiguous lines. These samples overlap.
- All seven release scan pairs matched checksums. The median paired
  K time was 1.473 times Rust. K used a 12,304-byte result loan.
  The combined process peaked at 1,998,848 bytes RSS.
- The repository gate passed all four steps, including 22/22 budget
  tests and 1,637 reference checks with zero errors or unchecked
  references.

## Blockers

1. Both unmodified stock and K-backed Cargo runs recorded 457 passes
   and one failure in exact-core-plan, plus 35 passes and 17 ignored
   in exact-core-cost. Every named outcome and the census bytes
   matched. Both runs exited 101 at tests/census.rs:344 in
   app_and_declared_fixture_plans. The group check exited 1. The
   pinned ledger expects 81 apps and 101 plans. Both runs found
   83 and 103, including frame and web-fixture/routes/appearance.
   This failure prevents rung 3.

   ```
   census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger
   ```

2. The shared parent coverage.csv has duplicate entries for
   both paths. The group coverage.csv and parent now agree on status.
   NOTES.md asks the lead to remove the parent copies under R6.

3. At 9a723f226 the parent join rejects SC_NONE from sites and native
   even when bytecode is omitted. The same two groups also define
   sc_flag. Choosing one copy exposes missing decimal, layout and
   radix definitions. The corrected scratch graph passed all seven
   steps, including verification, both owners and full linking.
   NOTES.md records the exact manifest selections for the lead.
   No shared file was edited by this lane.

The bytecode directory holds coverage.csv, evidence.json for the full
check, research.md for reproduction and limits, baseline-refresh.txt
for raw scan timings and join-probe-synced.json for the scratch build.
