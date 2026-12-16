# Routing handoff

**Both source files remain partial at rung 1. Keep shipping Rust.**
No row moved up. The shared types close specific gaps in both files.
The full page transaction, engine launch inputs and several test
dependencies still cross the group boundary.

[Coverage](coverage.csv) accounts for all nine paths in the routing
group. The totals include the work still in Rust.

| Highest rung | Files | Rust lines | Status |
|---|---:|---:|---|
| 0 | 3 | 1,376 | Incomplete test replay |
| 1 | 6 | 3,636 | Two partial source files and four replayed test files |
| 2, 3, 4 | 0 | 0 | No whole-file claim |

## Shared types and audit findings

* In routes.rs, K now constructs URL row JSON, retention keys and
  manifest arrays. It asks the route owner for the canonical spelling
  of literal parts. Rust still converts returned bytes for Value
  consumers, filters CodecSpec, projects the plan and bytecode,
  checks duplicate paths, expands static pages and owns page, census
  and diagnostic updates. The stateful script function spans lines
  807–928, 122 of 1,377 lines.
* In route_requests.rs, K selects a route using shared plan strings
  and resolves parameter positions with the route owner's two names
  queries. It owns admitted rows and a sorted source set in local
  arenas. Rust projects supplemental route fields and the engine's
  settled LaunchSet, supplies carried requests, expression state and
  control hooks, constructs diagnostics and publishes Launch. The
  affected document function spans lines 50–266, 217 of 811 lines.
  Those ranges identify affected functions, not residual line counts.
* [Notes for the lead](NOTES.md) give the exact missing data. The
  plan view lacks routes and the state required to settle a launch.
  The five matches in the request writer are template counts. The
  [provider probes](repro/README.md) now pass on all three arms.
  The reduced counted-loop case also verifies on this compiler.
* [Audit response](AUDIT-RESPONSE.md) covers F1 and F2. The name table
  grows with distinct names. At 10,000 names on one route, chain visits
  fell from 6,245,002 to 7,503. Reversed keep-headers markers require
  status -11 and the same panic as Rust at the adapter. Deleting the
  guard returned 1,156 bytes and failed the new check.

## Checks

The [evidence](evidence.json) uses Laser 3214567e, Exact3 fa6a2bcc and
rustc 1.100.1. The unchanged tests run in a disposable tree. Counts
below overlap. The full integration command exits nonzero.

| Workload | Result |
|---|---|
| Native and Wasm release with Lean | Each approved 3,426 sites with 1,175 runtime checks. The K-only build also passed with no Rust tree. |
| Optimized native, ASan/UBSan, Pilot | 494 passed per arm including 51 private checks |
| Wasm | All 443 committed vectors matched |
| Generated comparisons | 39,000,490 over 36 entries. All 36 forced early returns, 58 binding skips and four replaced answers detected. |
| [Broad mutation sweep](mutation-summary.json) | 664 edits refused, 16 equivalents across 17 implementation files. [Reasons](mutation-survivors.tsv) distinguish the two seeds. |
| [Joined providers](providers.json) | 5,100 approvals and 1,763 runtime checks per target. Seven tests passed, one failed, all 505 outputs matched. |
| [Smoke edits](mutation-sample.tsv) | 35 refused and one equivalent. The combined seed failed 89 checks as expected. |
| Linked routing library | 41 passed, three ignored. The separate cold transport case passed. |
| Request and routed item fixtures | Seven passed and one failed. All 505 output files matched stock Rust. |
| Route shell | The ignored case failed in Bun while loading rolldown/parseAst. |
| 512-route walk | Passed with 4,848 publication rows, 4,848 manifest writes and 8,500 session builds. |
| Full exact-web-routes-check | Both builds passed 85, failed six and ignored 21. |
| Full exact-static-web | Linked passed 1,037, failed 47 and ignored 250. Stock passed 1,038, failed 46 and ignored 250. Both library runs passed 455 and ignored 117. |
| Repository checks | npm run check exceeded 60 seconds during LLP validation. All four commands passed separately, including 22 budget tests and 2,305 references in 337 LLP documents. |

The dependent failed the same six tests on both builds. The only
difference between web failure lists was every_mechanism_and_pair_publishes.
The linked full run rejected numeric-derive+design-mode with
Style(BadColor) on TextColor. The [isolated reruns](oracle/failures/matrix-replay.txt)
show intermittent failures on both builds. Each passed twice and
failed once. Linked rejected trapping-derive+design-mode. Stock
rejected modal-command+design-mode and owned-state+design-mode.
The successful runs accepted 2,694 cases with seven expected
refusals and checked 6,486 documents. The cause is unresolved.
No rerun replaces an original result.

The full linked package tests used the adapters before their final
length cap. The cap affects oversized hints and the final retry.
After the change, the generated checks, single-entry skips and four
changed-answer probes all passed again. The joined run used the
capped adapters. The focused rerun passed 41 active cases and cold
transport. Active test threads recorded 11 URL, 12 record, seven
list and six resolver completions, counted once per thread and entry.

## Remaining blockers

* [Library traces](oracle/library.tsv) show 28 of 35 active routing
  cases reached K. Four routes_tests.rs cases inspect Rust source or
  sibling hooks. Three route_walk.rs cases test Rust counters and
  handler borrowing. The ignored route_tests.rs shell case needs
  rolldown/parseAst before it can run its browser seeds. The lane
  prohibits installs and network access. Loopback fails under the
  host restrictions. The optional session-web probe described in
  the earlier investigation supplies no credit.
* The dependent rejects missing awaited route records in two checks,
  the split byte delta, keyboard seed, tab source limit and local
  server startup. Web failures also include output sizes, styles,
  browser checks and fixtures.
* [Fixture traces](oracle/fixtures.tsv) cover all eight publication
  cases. The isolated encoder verified 1,480 documents in 501 accepted
  publications. The standalone route-request publication exceeds ten
  raw or Brotli ceilings. [Failure output](oracle/failures) records
  the package and host failures. No test or ceiling was relaxed.
* The ABI uses u32 lengths. Cursor probes exercise the limit without
  allocating a four-GiB input. Inputs above the limit cannot cross
  the boundary.
* [Research](research.md) and [paired timings](baseline.json) show
  regressions. Median K/Rust ratios were 1.284 for a URL row, 4.767
  for a retention key and 18.978 for two-route parameter resolution.
  The [publication comparison](publication-cost.json) measured a
  median CPU ratio of 1.216 and median peak RSS of 204.6 MiB joined
  versus 212.1 MiB stock across four pairs. Optimized integrated
  parity remains unresolved. Profile plan conversion and repeated
  table construction separately before adoption.

The lane prohibited convening reviewers, so Astra 6.3, Fable and Neon
were left open. The independent coordinator audit predates these fixes.
