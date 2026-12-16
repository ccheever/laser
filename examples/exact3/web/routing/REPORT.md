# Routing handoff after the second audit

**Keep shipping Rust.** The independent review at 31a620780c confirmed
the nine [coverage rows](coverage.csv). Neither production file qualifies
for promotion. The rollout still needs the owners listed under
[For the lead](NOTES.md) and optimized integrated parity.

| Highest rung | Files | Rust lines | Status |
|---|---:|---:|---|
| 0 | 3 | 1,376 | Incomplete test replay |
| 1 | 6 | 3,636 | Two partial source files and four replayed tests |
| 2, 3, 4 | 0 | 0 | No whole-file claim |

## What changed

* [Audit response](AUDIT-RESPONSE.md) addresses G1 and G2 and records
  the previous F1 and F2 fixes. The production spelling comparison now
  has a direct K test for a longer value preserving the entire original
  prefix. The m1b edit fails that test. A noncanonical U+2028 escape in
  an already encoded manifest row is preserved byte for byte.
* In routes.rs, K checks duplicate outputs, assembles manifests and
  writes URL rows and retention keys. The route owner canonicalizes
  parts. K processes href, templates, hooks and manifest rows across
  byte windows. Rust still keeps the prior output table, converts
  returned JSON to Value, filters CodecSpec, projects the plan and
  bytecode, expands static pages, and owns page updates, census and
  diagnostics. The affected script function is 122 of 1,377 lines.
* In route_requests.rs, K selects a route through shared plan strings,
  resolves parameter positions through route_run and stores admitted
  rows and sorted sources. It can publish launch fragments in pieces.
  Rust supplies the route supplement, settled LaunchSet, expression
  state, control hooks and carried requests, constructs diagnostics
  and publishes Launch. The affected document function is 217 of 811
  lines. These are function sizes, not residual line counts.

## Results

The [current run](evidence.json) uses Laser 3214567e, Exact3 fa6a2bcc
and rustc 1.100.1. Counts overlap. Each package retains its raw exit
status. The check compares failure names, multiplicities and totals.
Shared failures keep complete false.

| Workload | Result |
|---|---|
| Native and Wasm release with Lean | Each approved 3,479 sites and kept 1,220 runtime checks. K also built without a Rust tree. |
| Optimized native, ASan/UBSan, Pilot | 502 passed per arm. The combined fault produced 89 failures as expected. |
| Wasm | All 443 committed vectors matched |
| Generated comparisons | 44,000,490 over 41 entries. Detected 41 early returns, 41 discarded returns, 63 binding skips and four modified buffers. |
| [Large input](oracle/large.rs) | Streamed 4,294,967,309 bytes. Flat and segmented launch answers matched under eight flag combinations. |
| [Mutation ledger](mutation-summary.json) | 704 refused and 16 [equivalent](mutation-survivors.tsv) edits across 18 files. Reran only chunks.lsrk and url_rows.lsrk, 40 each. |
| Routing library | 41 passed, three ignored. Cold transport passed separately. |
| 512-route publication walk | Passed with 4,848 publication rows, 4,848 manifest writes and 8,500 session builds |
| Request fixtures | Seven passed, one failed. All 505 output files matched stock. |
| Route shell | Missing rolldown/parseAst in Bun |
| Full exact-static-web | Each passed 1,038, failed 46 and ignored 250. The matrix passed on both. |
| Full exact-web-routes-check | Each passed 85, failed six and ignored 21. |
| [Joined providers](providers.json) | 5,157 Lean approvals and 1,810 runtime checks per target. Seven passed, one failed and all 505 files matched. The encoder checked 1,480 documents. |
| Repository | `npm run check` exceeded its 60-second budget during LLP references. All four commands passed separately, including 22/22 budget tests and 2,475 references in 337 LLP documents with zero errors or unchecked references. |

`./check.sh` exited zero because the linked runs matched the stock
controls. This establishes agreement on the observed failures. Both
integration records remain incomplete.

The [paired publication runs](publication-cost.json) measured a median
of 1.220 times stock CPU time and 1.388 times stock elapsed time.
Median peak RSS was 203.90 MiB with joined providers and 201.35 MiB
with stock Rust. These four pairs used the Cargo test profile on a
shared host. Optimized integrated parity remains unproven.

## Remaining blockers

* [Library reach](oracle/library.tsv) shows K ran in 28 of the 35
  active routing tests. Four routes_tests.rs cases check source or
  sibling hooks and three route_walk.rs cases exercise Rust counters
  and borrowed handler state. The ignored route_tests.rs shell case
  needs the unavailable browser dependency. The host blocks loopback
  and the lane prohibits installs. The historical session-web probe
  supplies no credit.
* [Fixture reach](oracle/fixtures.tsv) covers all eight publication
  cases. The publication exceeds ten raw or Brotli ceilings in Rust
  and K. The dependent failures concern missing awaited-route records,
  a split byte delta, a keyboard seed, the tab source limit and local
  server startup. Other web failures include output sizes, styles,
  browsers and fixtures. See [failure output](oracle/failures).
* [Earlier isolated matrix controls](oracle/failures/matrix-replay.txt)
  recorded intermittent TextColor errors on both builds. The current
  comparison uses the fresh full runs without substituting retries.
* The large-input probe reused a one-MiB block. It did not allocate a
  contiguous four-GiB string. Projected tables, expression packets,
  launch keys and origins, route queries and filename indexes still
  have single-slice limits. Those require segmented provider contracts.
* [Paired timings](baseline.json) show a median K/Rust ratio of 8.346
  on the large href workload, 6.874 on large template choices, 1.234
  on large manifests and 55.309 on the last of 512 filename lookups.
  [Research](research.md) gives uncertainty and memory costs. Profile
  repeated table validation, plan conversion and serialization before
  adopting the port.

The lane prohibits convening reviewers. Astra 6.3, Fable and Neon
were left open. This response addresses the supplied independent audit.
