# Routing handoff

**Experimental and blocked below rung 3. Keep shipping Rust.**

[Coverage](coverage.csv) accounts for all nine paths and 5,012 Rust lines.
The lines below are inventory sizes, including work still in Rust.

| Highest rung | Files | Rust lines | Status |
|---|---:|---:|---|
| 0 | 3 | 1,376 | Incomplete test replay |
| 1 | 6 | 3,636 | Two partial production files and four replayed test files |
| 2, 3, 4 | 0 | 0 | No whole-file claim |

[Implementation boundaries](README.md) and [lead interface](NOTES.md)
describe what runs in K. [Research](research.md) records the decisions
and comparisons. No reviewer was convened under the lane restriction.
Astra 6.3, Fable and Neon remain unfilled.

## Checks

[Evidence](evidence.json) records the pinned host, toolchains, commands,
site counts and cross-language call counts. The rows below overlap.

| Workload | Result |
|---|---|
| Native and Wasm release with Lean | Each approved 1,367 sites and kept 740 runtime checks |
| Laser optimized, ASan/UBSan and Pilot | 400 passed per arm, including 12 private checks |
| Wasm replay | All 388 vectors matched |
| Mutation probes | 28 of 28 sampled changes refused, two per file. A combined seed failed 87 tests |
| Linked route tests | 41 passed including six codec tests. Cold transport passed separately |
| Published request and routed item fixtures | Seven passed and one failed. Stock and linked outputs match on 505 files |
| [Joined history and expressions](providers.json) | Same seven passes, one failure and 505 matches |
| Full exact-static-web | Both builds passed 1,038, failed 46 and ignored 250. Library alone passed 455 and ignored 117 |
| Full exact-web-routes-check | Both passed 85, failed six and ignored 21 |
| Repository gate | npm run check timed out at 60 seconds. All four parts passed separately, including 22 budget tests and 1,978 references in 299 LLP documents |

The 512-route publication walk passed on both builds of routing. The
final run exercised 4,848 publication rows, 4,848 manifest writes and
8,500 session builds. The separate ignored shell test emitted its
documents then failed in Bun.
The action log is split across the complete linked run, the stock rerun
and the expanded vector pass on the same routing source digest. A separate
probe joins two additional providers. The Rust adapter is scaffolding.

## Blockers and limits

* Both packages have identical failing test names on stock and linked
  builds. [Failure logs](oracle/failures) preserve the outcomes. The
  publication matrix exceeds ten raw or Brotli ceilings. Two dependent
  checks fail on missing records for awaited routes. Four others fail on
  the declared split byte delta, keyboard seed, tab source limit and
  local server startup.
  Other web failures include recorded output bytes, style, browser
  and fixture cases. Fix the reference or host and rerun before claiming
  integration.
* The browser harness cannot import rolldown/parseAst. Installs and
  network access are prohibited. Loopback listeners fail. The optional
  exact-session-web probe also needs process inspection and nested CLI
  builds. Its library passed six and failed 62, its conformance tests
  failed three, and the extra CLI probe was stopped. It supplies no credit.
* The route codec, declared location and URL resolution, page expansion,
  history retention, mutation, launch facts, expression helpers, plan
  traversal and page and census owners still need K integration. Runtime
  checks do not establish ownership of every host object or failure path.
  Source inspection and work-counter seeds still target Rust. The sample
  of mutations cannot establish whole-file equivalence.
* The optimized [tabs selector](baseline.json) cost 13.02 times Rust at
  the paired median. Both reserve 19,552 output bytes. In the separate
  [test-profile publication run](publication-cost.json), the joined
  median ratio was 1.27 over four pairs. Median peak RSS was 203.3 MiB
  joined and 211.2 MiB stock. Optimized integrated parity is unresolved.
* A counted launch loop failed the Lean cutpoint check. The working
  implementation uses while cursors. The lane BLOCKERS.md includes a
  compiler-only reproducer. No compiler changes are required to run
  these checks.
