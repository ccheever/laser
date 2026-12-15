# exact-core-plan lead

The frozen record schema, ownership plan, group manifest and public
inventory are committed. The source pin is fa6a2bcc. The compiler pin
is dc92ac9b. The schema contains 90 records and the API table has 910
entries. The coordinator snapshot at a4758abd provides production K for
all nine direct dependencies and base 003. All 234 vendored K files were
compared with their sources.

## Scope and coverage

All 115 Rust paths occur once in each manifest. The 22 groups are in
dependency order and range from 825 to 5,546 Rust lines. The lead owns
index. Of 21 other groups, 11 could start immediately at planning time.
They are reserved for the coordinator's writers. No work was claimed
from other groups. The line totals use the brief's per-file counts.

| Highest rung | Rust files | Rust lines | Status |
|---|---:|---:|---|
| 0 | 112 | 55,871 | Untouched in this lane, including all 43 Rust test files |
| 1 | 0 | 0 | No build-only claims |
| 2 | 3 | 1,642 | Partial geometry.rs, sum_tree.rs and work.rs |
| 3 and 4 | 0 | 0 | No integrated or audited credit |
| Total | 115 | 57,513 | No complete-file claims |

The 1,218 lines in index own keys, tree, journal, measurements, splices,
preview batches, window geometry, anchors, rollback, error text and
logical work. Rust still provides the rest of the crate. The adapter
converts the ABI, retains copies for borrowed strings, invokes caller
resolvers and aggregates per-thread test counters. Remaining limits
include separate preview handles, clone and slice accounting, test-only
visit counters, indexed map transfer and allocation failure parity.
The copy and layout strategy also differs on a refused recentering push.
Use the armed rollback protocol. See coverage.csv and research.md.

## Evidence

* The scalar comparison checks 54 vectors on native -O3, ASan/UBSan,
  Pilot and wasm32 in Node. The stateful comparison checks 1,088 commands
  over 13 traces on the three native and interpreter arms. It includes
  273 work-count comparisons. All 14 stateful and private tests passed.
  All 60 compiled source mutations were refused. The initial escaped
  noise mutation and signed-zero mismatch are recorded in research.md.
* Lean certified 98 of 98 scalar replay sites and 334 of 746 stateful
  sites. The remaining 412 keep runtime checks. The native K-only
  build with RUST_TREE unset produced matching source and bindings.
* Both stock and adapted exact-core-plan had 457 passes, one failure
  and no ignores. The dependent exact-core-cost passed 25, ignored six
  and failed none on each path. The default check correctly exits 1.
  The two census outputs had the identical SHA-256
  `7158f7fd9ec1f0291dd2eee8151f9d7bc5ff4577443726eaf55cad303ecdc904`.
* The prefix workload matched checksums across nine paired samples.
  Median paired K/Rust elapsed ratio was 1.89. Median process peak RSS
  was 4608 KiB for K and 5376 KiB for Rust. These are shared-machine
  samples. Keep shipping Rust in place.
* The repository gate passed all four checks including 22 caps cases.

## Blockers and handoff

The pinned census assertion at tests/census.rs:344 reports
`census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger`.
The original ledger expects 81 apps and 101 plans. The pinned app tree
gives 83 and 103 including frame and web-fixture/routes/appearance.
The apple-appearance counts also differ. Neither fixtures nor expectations
were edited. Rung 3 requires a passing pinned baseline and integrated
implementations of the other writers' groups.

BLOCKERS.md includes native record-call limits, wasm32 retained arena
support and test-thread observation. The private join and native owner
work today. Other stock probes failed in exact-core-layout (65544-byte
allocations 2 versus 3 and an unclassified txn_set_text_style) and
exact-core-link and exact-core-engine (E0063 missing clipboard in Links).
See research.md for output excerpts. No external publication or changes
to the Rust reference, compiler or other groups.
