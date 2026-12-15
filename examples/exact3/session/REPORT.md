# Session lead report

The writer plan and frozen interface cover 109 files and 46,576 lines.
The lead implemented the checks group. The coordinator has 17 open
groups in dependency order. All are ready to start. No other group has
been credited or modified here.

| Rung | Files | Rust lines | Scope |
|---|---:|---:|---|
| 0 | 106 | 45,844 | Open groups |
| 1 | 0 | 0 | No build-only rows |
| 2 | 3 | 732 | Two partial source files, one replayed test file |
| 3 or 4 | 0 | 0 | Full integration is blocked |

The individual rows are in checks/coverage.csv. GROUPS.tsv is the
writer inventory. The root check audits the partition and calls the
lead check. Its summary is evidence.json. The commands, pins, counts,
cases and failure output are in checks/evidence.json.

## Results

* The inventory check accounted for each Rust file exactly once.
  All 49 shared declarations passed laser check for native64 and wasm32.
* Native64 and wasm32 each had 247 Lean approvals and 252 residual sites.
  All 283 tests passed on native O3, ASan/UBSan, Pilot and wasm32 via Node.
  There were 273 regenerated Rust vectors and ten private checks.
* All three request entry points matched one million generated inputs
  apiece. All 1,112,064 Unicode scalar values matched in both positions.
* All 24 targeted K mutations and 18 skipped adapter calls were detected.
  The separate kmutate sample refused 19 of 20. The equivalent
  survivor is accounted for in checks/mutation-survivors.tsv.
* The 11 paired samples for owned failure messages gave a median
  paired overhead of 54.1% for K. Each process peaked at 1.5 MiB RSS.
  See checks/bench.json for raw samples.
* The repository gate passed all seven budget categories, 22 cap tests,
  issue format and 1,709 references with zero errors or unchecked items.

## Open integration gate

The full check exits 1. With the K overlay and with stock Rust,
exact-session had 428 passes, 16 failures and 73 ignored. The dependent
exact-session-verify had 114 passes, six failures and 16 ignored.
The failure names match on both paths. A filtered child failure
captured in the output of one failed parent is reported separately.
The four unmodified test_faults tests passed on both paths.

BLOCKERS.md lists the failing areas, the remaining Rust ownership,
the ABI size limit and a reduced compiler example. The comparison
cannot establish whole-crate equivalence while these suites are red.
The open groups still require their assigned writers and a combined
resident check after their interfaces land.
