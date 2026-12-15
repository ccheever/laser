# Core plan bytecode group

Both assigned source files are complete at differential rung 2.
The original Exact3 checkout and shared plan definitions are unchanged.

| Highest rung | Files | Rust lines |
|---|---:|---:|
| 1 | 0 | 0 |
| 2 | 2 | 1,209 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

code.rs contributes 1,000 lines and queries.rs contributes 209.
K owns scanning, admission decisions, value domains, dependency
ordering and static queries over borrowed columns. Rust lends an
admitted plan, buffers and callback implementations, then translates
the returned values. orders.lsrk supplies DependencyOrder locally.
The harness and adapter count separately from production coverage.

## Results

- Native release and standalone Lean verification passed. Native
  compilation approved 584 sites and retained 964 residual checks.
- 2,474 Rust results replayed in 207 tests. All 207 passed on optimized
  native, forced checks, Pilot and wasm32. Four further private tests
  raised this to 211/211 on those same targets. The vectors sample
  fixtures and boundaries. They do not isolate every Rust test input.
- The checks refused 26/26 main and 7/7 supplemental mutations.
  The initial kmutate sample caught 25/30. Tests added for the other
  five now refuse those edits. The mutation sets overlap.
- The unmodified stock and K-backed tests each recorded 457 passes and
  one failure in exact-core-plan, plus 35 passes and 17 ignored in
  exact-core-cost. Every named outcome and the census bytes matched.
- The repository gate passed all four steps including 22/22 caps tests.
- Seven optimized scan pairs had matching checksums. Median paired
  K time was 1.485 times Rust, with wide variation. The K result loan
  used 12,304 bytes. Combined process peak RSS was 1,998,848 bytes.

## Blockers

1. Both Cargo runs exited 101 at tests/census.rs:344 in
   app_and_declared_fixture_plans. The group check exited 1.
   The pinned ledger expects 81 apps and 101 plans. Both runs found
   83 and 103, including frame and web-fixture/routes/appearance.
   The failure below prevents rung 3.

   ```
   census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger
   ```

2. The shared ten-group library at 404779dbb lacks base_read_decimal,
   base_padded and PLAN_CODE_LAYOUT. It fails identically without
   bytecode. Index, bytecode and session built together. With the
   missing providers added in scratch, the ten-group release library
   built with 1,642 approved and 1,798 residual Lean sites. NOTES.md
   gives the lead the tested order. No shared files were edited.

The bytecode directory contains coverage.csv, evidence.json for the
main run, mutation-followup.json for the extended replay, baseline.txt
for raw timings, and research.md for reproduction details and limits.
