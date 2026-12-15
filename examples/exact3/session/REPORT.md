# Session lead report

The writer plan and frozen interface cover 109 files and 46,576 lines.
The lead owns checks, sources, jobs and editing. At coordinator tip b6a8643bd7,
archive, waits and carriers have published runnable slices. Eleven
groups covering 81 files have no published directory yet.
The adjacent api, host, ios, verify and web crates are separate assignments.

| Rung | Files | Rust lines | Scope |
|---|---:|---:|---|
| 0 | 89 | 39,031 | 81 awaiting publication, seven untouched, one partial test |
| 1 | 2 | 992 | Partial carriers implementation and test |
| 2 | 18 | 6,553 | Eleven partial sources, one complete source and six replayed tests |
| 3 or 4 | 0 | 0 | Full integration is blocked |

Each writer has one coverage.csv. GROUPS.tsv is the writer inventory.
The root checks audit the partition, join the K implementations and
run the group checks in dependency order. See evidence.json for the
aggregate, joined.json for the build and suite.json for the joined
replay. checks/evidence.json retains unfiltered Cargo failure output.

## Integration status

The previous full command ran checks, archive, sources, waits, carriers and
editing in order under 335a4d45. It returned 1. Sources and editing
passed. Each of the other four groups has failing unfiltered Rust
tests. The aggregate includes the completed stock retry documented
below. No group was skipped and no file reached rung 3.
The seven-group replay and the updated stock and adapter comparison
have finished. The other group checks are in progress.

## Results

* The inventory check accounted for each Rust file exactly once.
  Compiler 335a4d45 passed 49 cross-file record calls on all three
  native test arms, wasm32 and through generated Rust bindings.
  The joined library had 3,290 Lean approvals and 2,219 residual sites
  per target.
* All 959 cases passed on native O3, ASan/UBSan, Pilot and wasm32.
  This includes 120 archive cases, 143 waits cases, 24 carriers
  cases and 672 cases across the four lead groups.

### Group reproductions

* Archive passed all 120 cases on each arm. Its check caught 33
  targeted faults and 24 skipped calls. Both oversized routing cases
  passed. Omitting close left a directory even though the test
  returned zero. The normal archive comparison found no changed
  test outcomes. One million inserts ended with 593,764 spills,
  406,199 replacements and 37 live rows.
  A million encodings and a million segment inputs matched Rust.
  Stock and archive-linked runs passed all 14 host-engine tests.
  Session totals and failing names matched the lead controls below.
  The status helper was missing from the first isolated archive
  run. I verified the actual browser link and corrected the staging.
  See [the archive run](oracle/runs/archive.json).

* Waits passed all 143 portable cases. Its native comparison matched
  14 Plan images and rejected eight omitted calls and nine Rust
  substitutions. Nine generated workloads ran one million trials
  each. The run rejected 14 audit changes and 291 of 293 sampled
  mutations. The two equivalent changes are explained in
  waits/mutation-survivors.tsv. Session and host-engine
  together reported 446 passes, 11 failures and 73 ignored. Both
  hourly web cases passed separately. The failure list matched the
  stock control. See [the waits run](oracle/runs/waits.json).

* Carriers passed 24 cases on all four arms. It detected 14 seeded
  faults and 21 skipped adapter calls. One million generated inputs
  yielded 534,673 valid and 465,327 invalid cases. All 19 public
  observations matched. The group still reports two partial files
  at rung 1. See [the carrier run](oracle/runs/carriers.json).
* Stock and carrier-linked session each had 427 passes, 16 failures
  and 73 ignored after excluding filtered child summaries. In both
  runs, setting concurrency only on the parent restored three close
  and two notebook cases. JavaScript carrier passed 53 of 54 cases
  on each path. The module-only assertion and login case now pass.
  The missing runner, one Caltrain assertion and one hourly station
  assertion failed on both. See [whole-package totals](oracle/runs/carrier_totals.json).

### Lead checks and benchmarks

* For checks, native64 and wasm32 each had 284 Lean approvals and 323 residual sites.
  All 287 tests passed on native O3, ASan/UBSan, Pilot and wasm32 via Node.
  There were 276 regenerated Rust vectors and eleven private checks.
* All three request entry points matched one million generated inputs
  apiece. All 1,112,064 Unicode scalar values matched in both positions.
* All 30 targeted K mutations and 22 skipped adapter calls were detected.
  The new payload sample detected seven of twelve changes initially
  and all twelve after the boundary assertions. The other five
  checks files rejected 19 of 20 sampled mutations. The equivalent
  change is explained in checks/mutation-survivors.tsv.
* The 11 paired samples for owned failure messages gave a median
  paired overhead of 78.3% for K. Each process peaked at 1.5 MiB RSS.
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
* The range workload gave medians of 50.38 ms for Rust and 117.06 ms
  for K. Each peaked at 1.5 MiB. See sources/bench.json.
* Jobs matched 61 stock vectors and passed 66 cases per arm. Lean
  approved 119 sites with 115 residual checks per target. The check
  rejected 28 targeted faults and 15 skipped binding calls. One million
  generated host and offer comparisons agreed. The mutation samples
  detected 22 of 24 faults after adding a host-prefix case. The two
  equivalent results are documented in jobs/mutation-survivors.tsv.
  Three unit cases, all three handle integration cases and the hourly
  browser case passed on both stock and K-linked sessions. The iOS
  simulator test remains untouched. Median time for one million host
  name validations was 21.17 ms in Rust and 7.93 ms in K. Both had
  median peak RSS of 1.5 MiB. See jobs/bench.json.
* Editing matched 63 stock vectors, including 14 real file traces.
  All 69 cases passed on the four targets. The suite caught 35 seeds
  and all 11 omitted adapter calls. One million generated edits
  agreed, and 499,968 invalid UTF-8 suffixes were rejected. Of 36 sampled
  mutations, 34 were rejected directly, one loop stopped making
  progress and one equivalent return was ignored. The loop's native
  workers were terminated. See editing/mutation-survivors.tsv. The median for 50,000
  changed_lines calls was 22.65 ms in Rust and 40.62 ms in K. Both
  peaked at 1.5 MiB. See editing/bench.json.
* The last repository gate passed 22 cap tests, issue formatting
  and 2,171 references with zero errors or unchecked items.

## Open integration gate

The Cargo comparison exits 1. In the previous run, stock linking failed with
a bus error for build_why. checks/oracle/interrupted-stock.json retains
that initial attempt. The same stock command succeeded in linking
on retry. In this run the first link succeeded. Stock Rust and the
K overlay each
reported 432 passes, 11 failures and 73 ignored for exact-session.
The dependent exact-session-verify had 114 passes, six failures and
16 ignored. The failure names match on both paths. The passing and
failing filtered child summaries are recorded separately.
All 31 edit and six archive tests, four test_faults tests and pinned_sources passed on
both paths. The six default jobs cases and the separate hourly browser
case passed on both. The shared library serves checks, archive, sources,
jobs and editing.
A pinned playwright-core 1.65.2 cache cleared the five web failures
from the earlier control. No package was installed.

BLOCKERS.md lists the failing areas, the remaining Rust ownership,
the ABI size limit and a reduced compiler example. The comparison
cannot establish whole-crate equivalence while these suites are red.
The next integration work is to connect the remaining eleven
groups through the frozen records, remove the local digest stand-in
once launch publishes it and repeat the resident tests through K.
Only the worker host predicate was faster in these paired samples. No shipping change is
recommended.

During an earlier comparison, two Cargo builds and mutation workers
may briefly have exceeded the four-heavy-process limit. Later checks
separated those jobs and kept Cargo at two build jobs.
