# Routing handoff

**Experimental and blocked below rung 3. Keep shipping Rust.**

The check on Laser 91ed8193 and rustc 1.100.1 uses Exact3 fa6a2bcc.
The trial uses a scratch copy. The Rust reference and its tests stay
unchanged.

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
| Native and Wasm release with Lean | Each approved 1,486 sites and kept 791 runtime checks |
| Laser optimized, ASan/UBSan and Pilot | 407 passed per arm, including 19 private checks |
| Wasm replay | All 388 vectors matched |
| Generated comparisons | 35 million over 32 entries, all 32 early returns detected |
| Binding completion | All 54 calls audited with single-entry skips |
| Mutation probes | 30 of 30 sampled changes refused, two per file. A combined seed failed 87 tests |
| Linked route tests | 41 passed including six codec tests. Cold transport passed separately |
| Published request and routed item fixtures | Seven passed and one failed. Stock and linked outputs match on 505 files |
| [Joined history, expressions and routespec](providers.json) | Same seven passes, one failure and 505 matches |
| Full exact-static-web | Both builds passed 1,038, failed 46 and ignored 250. Library alone passed 455 and ignored 117 |
| Full exact-web-routes-check | Both passed 85, failed six and ignored 21 |
| Repository gate | npm run check timed out at 60 seconds. All four parts passed separately, including 22 budget tests and 2,089 references in 310 LLP documents |

The 512-route publication walk passed on 9d7587d8 and 91ed8193. The
latest run exercised 4,848 publication rows, 4,848 manifest writes and
8,500 session builds. The separate ignored shell test emitted its
documents then failed in Bun.

The main comparison uses the K history proof for live stores. The
joined fixture run adds the scroll, retention, codec and stateless
script writers. The encoder matrix runs again in isolation to attribute
unnamed worker calls. It checked 1,480 documents from 501 accepted
publications. [Fixture traces](oracle/fixtures.tsv) show all eight
cases reached K. [Library traces](oracle/library.tsv) show 28 of the
35 active in-scope tests reached K. The full check exits nonzero.
No complete file qualifies for exhaustive mutation testing.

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
* The mutation group has no exported web_mutation_request for the
  fetch formatter in route_requests.rs or web_mutation_emit for stateful
  activation in routes.rs. These block the 217-line document function and
  122-line script function respectively. [Minimal calls](repro/README.md)
  reproduce both missing exports. The Rust adapter still owns plan and
  launch objects, bytecode decoding, URL and record-key values, codec
  inputs, scope and application keys, location resolution, expression
  helpers, static page expansion, diagnostics and publication state.
* Four routes_tests.rs cases still inspect Rust source or sibling hooks.
  Three route_walk.rs cases check Rust counters or borrowing. The ignored
  route_tests.rs browser case stops before its seeds. All three files
  remain at rung 0. The lane BLOCKERS.md gives the line shares.
* The optimized [tabs selector](baseline.json) cost 13.19 times Rust at
  the paired median. Both reserve 19,552 output bytes. In the separate
  [test-profile publication run](publication-cost.json), the joined
  elapsed ratio had a median of 1.17 and ranged from 0.71 to 2.22 over
  four pairs. All four used more CPU time with K. Median peak RSS was
  205.3 MiB joined and 202.6 MiB stock. Optimized integrated parity
  is unresolved.
* A counted launch loop failed the Lean cutpoint check. The working
  implementation uses while cursors. The lane BLOCKERS.md includes a
  compiler-only reproducer. No compiler changes are required to run
  these checks.

## Next steps

Agree on the two mutation operations with their owner, then move the
remaining Rust projections and publication state to the relevant K
owners. Repeat the package runs when stock ceilings and fixtures, browser
dependencies and host access permit them. Recheck the complete sources
with kmutate before any whole-file claim. Profile the integrated release
build separately before reconsidering adoption.
