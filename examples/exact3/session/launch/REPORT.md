# Session launch group

The full differential passed on compiler 3214567e and Exact3 fa6a2bcc.
The unmodified Rust suite still fails on both binaries. No row qualifies
for rung 3.

| Highest rung | Files | Rust lines | Status |
|---|---:|---:|---|
| 0 | 1 | 803 | origin_module.rs stops at its wait |
| 1 | 0 | 0 | |
| 2 | 7 | 3,556 | 2 partial sources and 5 replayed test files |
| 3 or 4 | 0 | 0 | |

The eight assigned files comprise 4,359 physical lines. Partial sources
account for 1,518 lines. File counts do not imply every line runs in K.
The Rust workspace remains unchanged.

## Changes and checks

* K now walks the wait queue and decides when to probe, retain, time
  out or retire each entry. The actor uses a compressed binary trie
  with stable slots. Duplicate side insertions now use the last colour.
  Digest, unknown property and store error bytes cross the ABI in bounded pieces. K controls startup
  continuation, suite publication and reuse. See AUDIT-RESPONSE.md for
  the regression inputs and the two failures before the colour fix.
* Pilot, native O3, ASan with UBSan and wasm32 each passed 138 cases.
  All 97 frozen observations matched. Lean approved 146 sites with
  106 residual on each target. A concurrent run without a Rust tree
  passed all four arms. A separate closed_ok mutant exited 1.
* A million scene inputs, a million close reports, a million stream
  operations, a million suite launches, 100,000 queue changes,
  1,090,353 wait visits and a million cases per byte entry matched.
  NaNs compare by class, all other gaps by bits. Both overflow settings matched.
* All 43 ABI skips and 46 targeted faults were rejected. Each reviewer
  mutation failed at least two cases. All eight changed public entries
  rejected skipping and discarding K. The private cache control and
  four parity controls also passed. The installed private digest passed
  25 cases and rejected four bypasses. Of 353 sampled changes, 350 were
  refused and three were equivalent. See mutation-survivors.tsv.
* Both unmodified session runs passed 248, failed 195 and ignored 76.
  The failure names and multiplicities matched. Six close cases passed.
  The dependent exact-session-host-engine passed all 14 cases twice.
  The lane fixture runs passed 43, failed one and ignored one each.
  Both tail diagnostics observed an answered call after the same timeout.
  Removing app.ts or adding data/Cargo.toml separately led to the
  expected process refusal on both binaries in origin-control.json.
  These modified inputs count only as diagnostics.
* The timing workload in bench.json measured 12 paired rounds. Median
  Rust, K and repeated Rust times were 26.26, 41.99 and 37.41 ms, with
  combined peak 1,638,400 bytes. Shared load varied considerably.
* The earlier lead snapshot at 3225fb7484 plus launch built all 17
  groups with 6,595 approved sites and 4,366 residual per target.
  The current combined build fails in another group. See research.md
  for the failing stages and combined.json for the snapshot provenance.

## Blockers

* lib.rs still requires retained foreign callback environments,
  typed engine and host payloads, serde Request and Reply, threads,
  file and socket effects, native channels and resident dispatch.
* startup.rs needs the typed Contract plan and source map, prepared
  collection, compiled engine, carrier registrations and provider loans.
* origin_module.rs expects process refusal but app.ts selects inline
  Ibex. Both binaries time out before the Calls assertion. The stock
  test helper writes outside the lane. Only the supplemental fixture
  run redirects that helper into scratch.
* On 31a620780c checks rejected stale test_steps.lsrk. A scratch refresh
  exposed conflicting SesHostOffer and then CliRange declarations.

BLOCKERS.md lists minimal examples and NOTES.md records the interfaces
needed from the lead. evidence.json preserves failed Cargo output.

The full follow-up differential completed in 750.575 seconds. The
repository check passed all 22 regressions, budgets, issues and
references in 25.79 seconds. The first audit run and its repository
check timeout are recorded in research.md.
