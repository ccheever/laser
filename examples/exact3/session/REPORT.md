# Session lead report

The writer plan and frozen interface cover 109 files and 46,576 lines.
The lead owns checks, sources and editing. At coordinator tip 49a000de2, archive
and waits have K implementations. Carriers has an interface and no
executable slice yet. Twelve groups have no published directory.
The adjacent api, host, ios, verify and web crates are separate assignments.

| Rung | Files | Rust lines | Scope |
|---|---:|---:|---|
| 0 | 99 | 42,297 | Unported files, including two engine style tests |
| 1 | 1 | 182 | Partial presentation check in waits |
| 2 | 9 | 4,097 | Seven partial sources and two replayed tests |
| 3 or 4 | 0 | 0 | Full integration is blocked |

Each writer has one coverage.csv. GROUPS.tsv is the writer inventory.
The root checks audit the partition, join the K implementations and
run the group checks in dependency order. See evidence.json for the
aggregate, joined.json for the build and suite.json for the joined
replay. checks/evidence.json retains unfiltered Cargo failure output.

## Results

* The inventory check accounted for each Rust file exactly once.
  Compiler 9d7587d8 passed the 49 cross-file record calls on all
  three native test arms, wasm32 and through generated Rust bindings.
  The joined library had 785 Lean approvals and 663 residual sites
  per target.
* The joined suite passed 690 cases per target on native O3,
  ASan/UBSan, Pilot and wasm32. This includes 75 archive cases and
  18 waits cases. The archive and waits reports reproduced byte for
  byte in scratch. Archive rejected all ten seeds. Waits only
  claims the presentation slice at rung 1.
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
* Editing matched 59 stock vectors, including 14 real file traces.
  All 64 cases passed on the four targets. The suite caught 29 seeds
  and all nine omitted adapter calls. One million generated edits
  agreed, and 499,968 invalid UTF-8 suffixes were rejected. Both
  independent samples caught all 12 mutations. The median for 50,000
  changed_lines calls was 67.20 ms in Rust and 102.75 ms in K. Both
  peaked at 1.5 MiB. See editing/bench.json.
* The last repository gate passed 22 cap tests, issue formatting
  and 1,889 references with zero errors or unchecked items.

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
