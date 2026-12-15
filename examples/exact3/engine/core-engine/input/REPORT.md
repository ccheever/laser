# Engine input port

The highest verified rung is 2. Five production files remain partial.
The default contract target fails to compile at the Rust pin. The native
audit also has a reproducible stock failure. Both block rung 3.

| Highest rung | Paths | Physical Rust lines |
| --- | ---: | ---: |
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 7 | 4,273 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

Gesture parsing and mounted height eligibility are complete (263 lines).
Both local drag cases ran in the integrated engine and their captured
inputs replayed in K (182 lines). The other 3,828 lines belong to
partial files. They are the size of those Rust files. The implemented
K source totals 1,073 lines, excluding dependencies and scaffolding.

## Checks

* The three native builds and wasm32 in Node each passed the same
  148 tests. An isolated K-only tree produced the same source hash.
  The input archive used compiler 335a4d45 and Rust pin fa6a2bcc.
  The 136-source lead graph checked with zero diagnostics after
  merging 549c1a092f.
* Rust supplied 196 gesture vectors, 186 domain rows and 99 captured
  observations from four tests. The native campaigns compared six
  million parser results. One million additional receiver operations
  matched the reference map, retirement and text comparison checks.
* All 17 named mutations failed a K assertion. Of 240 sampled changes,
  239 were refused. At reorder.lsrk line 108, the extra assignment
  at position 1 writes zero to a zero index.
* The gesture baseline covered 196,000 calls per sample. The median
  was 27.79 ms for Rust and 53.93 ms for K. Combined peak RSS was
  10,752 KiB. See research.md for the optimization and allocation limits.
* Lean verified both targets with 555 approved and 421 residual
  sites apiece. The three base providers in the build are snapshot
  006 and also match the 007 release in the latest merge.
* The default run outside contract passed 248 with six ignored,
  including the 89 enabled library tests. The doc target had no tests.
  With native, typography, tier 2 text and AppKit enabled the library
  passed 81 of 81. Of three additional native targets, the audit
  passed 16 and failed one, multi-window passed eight, and scroll
  speed passed 21. Configuration counts overlap.
* The real dependent exact-engine-worker passed all 41 tests. Each
  of 15 bypass probes passed its control and failed on the forced
  answer. The engine includes Rust implementations on the partial
  paths, so the results do not establish full K ownership.
* The default check verifies that both blocked Cargo results match
  stock. It exits successfully for those exact matches and records
  `passed: false` for the integrated run. The final receiver stage was
  added during the rerun and executed separately on that same archive.
  Subsequent invocations of check.sh run it automatically.

## Remaining work

* The pinned core-link body.expr lacks Links.clipboard. Cargo exits
  101 for the default engine suite and the untouched contract target.
* The native compiler rejects navigationDetent and navigationGrabber
  at audit_p2p3_regressions.rs:925. The same test fails before and
  after the bridge installation.
* input.rs needs real session action and route transfers. input_scroll.rs
  needs live measurement, callback and window mutation. submit.rs needs
  epoch and publication ownership. host_commands.rs needs projection
  traversal and the command queue. reorder.rs needs the reader, pending
  drop and action transfer. The integration checkout still lacks data,
  routes, projection and publish implementations. The adapter uses
  pinned Rust operations at those boundaries.

See coverage.csv for each row, README.md for ownership, BLOCKERS.md
for the exact errors and research.md for repaired failures and sampling
limits. The direct driver records commands and counts in evidence.json.

Repository validation passed all 22 check tests and verified 2,235
references in 328 LLP documents with zero errors and zero unchecked
references. The branch diff is confined to this input group.
