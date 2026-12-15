# Session lead report

The writer plan and frozen interface cover 109 files and 46,576 lines.
The lead owns checks and sources. The other 16 groups remain ready
for their writers. No other session group directory was present at
the merge of 3b5476346. The adjacent api, host, ios and verify crates
have separate writer assignments.

| Rung | Files | Rust lines | Scope |
|---|---:|---:|---|
| 0 | 103 | 45,034 | Open groups and two engine style tests |
| 1 | 0 | 0 | No build-only rows |
| 2 | 6 | 1,542 | Four partial sources and two replayed tests |
| 3 or 4 | 0 | 0 | Full integration is blocked |

The rows are in checks/coverage.csv and sources/coverage.csv. GROUPS.tsv is the
writer inventory. The root check audits the partition and calls the
group checks in dependency order. Its summary is evidence.json. The
commands, pins, counts and failure output are in checks/evidence.json
and sources/evidence.json.

## Results

* The inventory check accounted for each Rust file exactly once.
  Compiler 9d7587d8 passed the 49 cross-file record calls on all
  three native test arms, wasm32 and through generated Rust bindings.
  The joined library had 442 Lean approvals and 409 residual sites
  per target.
* For checks, native64 and wasm32 each had 247 Lean approvals and 252 residual sites.
  All 283 tests passed on native O3, ASan/UBSan, Pilot and wasm32 via Node.
  There were 273 regenerated Rust vectors and ten private checks.
* All three request entry points matched one million generated inputs
  apiece. All 1,112,064 Unicode scalar values matched in both positions.
* All 24 targeted K mutations and 18 skipped adapter calls were detected.
  The separate kmutate sample refused 19 of 20. The equivalent
  survivor is accounted for in checks/mutation-survivors.tsv.
* The 11 paired samples for owned failure messages gave a median
  paired overhead of 58.1% for K. Each process peaked at 1.5 MiB RSS.
  See checks/bench.json for raw samples.
* The source suite regenerated 245 stock vectors and ran 250 cases
  per arm, including wasm32. Lean approved 195 sites and retained
  157 residual checks per target. The check rejected 45 seeded
  faults and 21 dropped adapter calls. One million generated edits
  matched Rust, including 521,721 stale results. All 499,968 invalid
  UTF-8 suffixes were refused. A million manifest inputs agreed,
  including 484,911 with names. The separate source mutation sample caught
  37 of 38 changes. The remaining case is documented in
  sources/mutation-survivors.tsv.
* The range workload gave medians of 40.03 ms for Rust and 87.70 ms
  for K. Each peaked at 1.5 MiB. See sources/bench.json.
* The last repository gate passed 22 cap tests, issue formatting
  and 1,840 references with zero errors or unchecked items.

## Open integration gate

The full check exits 1. With the K overlay and with stock Rust,
exact-session had 428 passes, 16 failures and 73 ignored. The dependent
exact-session-verify had 114 passes, six failures and 16 ignored.
The failure names match on both paths. A filtered child failure
captured in the output of one failed parent is reported separately.
The four unmodified test_faults tests and pinned_sources passed on
both paths with the joined adapter over checks and sources.

BLOCKERS.md lists the failing areas, the remaining Rust ownership,
the ABI size limit and a reduced compiler example. The comparison
cannot establish whole-crate equivalence while these suites are red.
The open groups still require their assigned writers and a combined
resident check after their interfaces land.
