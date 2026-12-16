# Window cases audit repair

All five findings are addressed in
`examples/exact3/engine/core-plan/window_cases/AUDIT-RESPONSE.md`.
The full command exited 0 with `matched_pinned_census`. Both plan suites
retain their original exit 101 and the report records `integrated: false`.

| Highest rung | Status | Files | Physical Rust lines |
|---|---|---:|---:|
| 2 | replayed | 1 | 510 |
| 2 | partial | 5 | 3,946 |
| 0, 1, 3 or 4 | none | 0 | 0 |

Only tests/hello/eager_lists.rs has whole-file credit. The combined
ledger accepted 115 paths, including all six assigned test files.

## Reproduction and evidence

- The final check ran in a clean Git archive of core-plan and base
  at d3c99ab849. It took 14 minutes 53 seconds with warmed build
  caches. All 2,571 regular files had identical before and after hashes.
  See oracle/archive.json and evidence.json. The installed pins were
  K 3214567e, Exact3 fa6a2bcc and rustc 1.100.1 on Linux x86-64.
- A separate build with fresh caches and RUST_TREE and EXACT3_BASE
  unset built all 12 K libraries. All 31 shared base files agreed with
  snapshot 007. See standalone.json and oracle/review.json.
- Rust reproduced all four vector sets byte for byte. K matched 2,835
  ordered replies across 162 plans and 12,151 window queries. The
  9,967 physical snapshot requests include 3,143 distinct pairs.
  The 2,184 raw-key requests include 1,872 with nonzero spacing.
  The largest tested index has 1,001,000 rows.
- All 185 replay tests passed in optimized native, sanitizer, Pilot
  and wasm32. Lean approved 801 plan sites with 600 residual and
  466 window sites with 647 residual. The comparator passed 34/34.
- All 14 seeded K faults, including both mutations accepted during the
  audit and a disabled comparator, failed their tests. All ten runtime
  bypasses failed their original tests. The final kmutate sample refused
  38 of 40 faults with no timeouts. Its two equivalent changes are
  explained in mutation-survivors.tsv. The manifest validates 55 files
  and the joined index. The runner also passed 21 exit-status controls.
- Seven alternating benchmark pairs each ran 36,000 queries per arm
  with matching checksums. The median K/Rust query time ratio was
  1.99 and peak RSS was 1,536 KiB on both arms. See baseline.json.

## Integration and blockers

All 91 assigned tests ran with their original assertions. The 79 default
and 27 AppKit runs overlap by 15 cases. All 3,895 trace events matched.
AppKit admission used a Linux configuration wrapper. Native macOS was
untested.

Stock and adapted suites matched all 489 named outcomes. Each had
457 exact-core-plan passes and one failure. The dependent exact-core-cost
passed 25 with six ignored. Both census tables recorded 83 apps and
103 plans against 81 and 101 expected. The byte-identical failure blocks
rung 3. Other differences fail the check.

The adapter uses K for row charging, leads, edge feedback, invalidation,
row routing, page append and delivery decisions. Rust still holds typed
rows and graph state and drives nested rendering, measurement settlement,
publication, retained delivery and page retry. The experimental extra
stores exceeded two allocation limits. Sharing the existing typed rows
and writing test markers directly to stderr restored both original
limits. The final measurements were 32,190 bytes for the 100-row
one-cell edit and 154,848 held for one row. See BLOCKERS.md and NOTES.md
for the remaining producer requests and the index capacity difference.
