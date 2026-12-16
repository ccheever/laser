# Web split handoff

Keep the pinned Rust implementation. The port is experimental and
blocked below rung 3. [Coverage](coverage.csv) accounts for the five
assigned paths and all 2,464 source and test lines.

| Highest rung | Files | Rust lines | Scope |
|---:|---:|---:|---|
| 0 | 1 | 106 | Cold-scroll test stopped before build |
| 1 | 1 | 1,091 | All data split tests replayed against K |
| 2 | 3 | 1,267 | Partial arms, library and split implementation |
| 3 | 0 | 0 | Integrated acceptance blocked |
| 4 | 0 | 0 | No adoption gate passed |

## Shared types

No row advanced. The larger row, data_split.rs, now reads activation
ranges and applies document edits and asset insertions in the shared
WebFile map (feef9fb174). The selector in data_arms.rs follows shared
plan rows and decodes subjects, keys and derives in K (02c60473c7).
[Notes for the lead](NOTES.md) specify the missing publication inputs
and the route-name and derive-owner ids absent from the shared view.
The other three rows retain their previous classifications.

## Results

The [evidence](evidence.json) records both pins, commands, failure
excerpts and per-test K calls. The [study](research.md) covers the
ownership boundary, early failures, mutation misses and performance.
Compiler 3214567e and Rust 1.100.1 ran the full gate. The gate remains
red. The [audit response](AUDIT-RESPONSE.md) maps F1–F6 to the checks
and the follow-up runs. Export RUST_TREE at the Exact3 pin and run
`./check.sh` from this directory for the combined gate.

* Native and wasm32 each had 2,655 Lean approvals and 1,689 residual
  checks. The ten-group join exported all 354 functions, including
  20 from split. Both targets had 7,589 approvals and 4,440 residuals.
  The combined artifact passed 189 embed calls.
* Six Rust harvest tests, the loader and file map yielded 234 vectors. With 30
  additional cases, all 264 passed on optimized native, ASan/UBSan,
  Pilot and wasm32. Eight direct wasm ABI checks passed. An empty
  tab expression in a panel now returns the same 108 bytes as Rust.
* Seven million generated inputs matched their Rust references. A
  further million selector inputs agreed with the original route_test. All 1,112,064 Unicode
  scalars agreed as both left and right word neighbors.
* All seven direct mutations failed on completed tests, including
  the three accepted by the auditor's original run. The follow-up
  tests cover four initial audit misses and three selector misses.
  Of 57 sampled mutations, 47 were refused on 3214567e and nine on
  335a4d45. One [equivalent change](mutation-survivors.tsv) returns zero early on
  an empty bytecode span. Four range changes make invalid syntax.
  The sample is not exhaustive. The first full run stopped during
  reporting after all suites finished. The [audit response](AUDIT-RESPONSE.md)
  describes how the wrapper now checks the equivalent change.
* All 16 original split tests passed. Fourteen reached split directly
  and two used the regions eligibility provider. Each of the 20 direct
  K bypasses failed at least one test. Skipping each of 21 Rust bindings
  failed a test that passed after restoration. Two dedicated tests
  cover the document and runtime writers now called internally.
  Returning early from web_split_files, web_split_activations or
  web_split_route_test failed routed_data_apps_share_authenticated_modules.
* The partial build matched all 52 published files and 833,455 bytes
  across Notes, the routed fixture, read routes, stack routes and Shop.

| Rust suite | Passed | Failed | Ignored |
|---|---:|---:|---:|
| Full web through partial adapter | 1041 | 43 | 250 |
| Web library alone, both builds | 455 | 0 | 117 |
| SDUI server dependent through partial adapter | 40 | 0 | 0 |
| Routes dependent, both builds | 86 | 5 | 21 |
| Cold-scroll alone, both builds | 0 | 1 | 0 |
| Events and authored data, both builds | 39 | 2 | 3 |
| Route requests, both builds | 4 | 1 | 0 |

Rows overlap. Browser substeps guarded by Playwright availability
did not run in SDUI. The preliminary session-web attempt had six
passes and 65 failures plus an interrupted CLI. Its literal /tmp use
and nested Cargo call were discovered during execution. It may have
created temporary files outside scratch. The completed web attempt
redirected the known Node scratch prefix without editing assertions.

## Blockers and next work

1. The Oxc parser, scope resolution, diagnostics
   and reparse checks remain in Rust. See [provider request](NOTES.md).
2. The adapter still supplies route matching, source map and plan facts,
   scope expressions, literals and headers. K now uses the pages group’s
   static-page predicate. K handles style rewriting,
   initializer classification and census JSON. Rust still sequences the
   publication, updates the import map, converts to serde_json::Value
   and installs the returned files.
   Full ownership remains unverified.
3. The pinned startup contract has `&& marks != 0:` where the original
   cold-scroll test requires `and marks != 0` followed by a newline.
   Line 28 reports zero matches instead of one before any build.
   The sibling turn-journey.rs line 47 expects the current syntax
   and its nine tests passed.
4. Browser dependencies are missing. The routes dependent has identical
   failures on Rust and K, including missing records, release byte delta,
   keyboard seed and source size. Rust reproduces the web snapshot,
   Notes and route size failures listed separately above. These and
   cold-scroll account for four of 43 web failures. All 43 names also
   occur in the [lead’s stock log](../oracle/failures/stock-exact-static-web.txt).
   The other 39 lack a paired local run. Keep the original fixtures
   and byte limits until the owners reconcile them.
5. The loader lost all 14 paired samples with median K/Rust ratios of
   10.27 without a library and 11.12 with one. Peak combined RSS was
   2,588,672 bytes. Editing 256 files and inserting two through the
   [converted map](file-cost.json) took a median 50.25 times the Rust
   cost. Peak combined RSS was 9,207,808 bytes. At 40,000 documents and templates the census K
   median fell from 4,080 ms to 32.78 ms. The revised process peaked
   at 109,510,656 bytes for both arms. The paired ratios span both
   outcomes. The [selector](selector-cost.json) took 25.46 times the Rust
   time through the current adapter and 0.437 times with a prepared
   view. The combined process peaked at 31,342,592 bytes. Whole-publisher
   performance remains unmeasured. Profile it after integration.

Run `./check.sh bench` for the loader, census and map, and
`./check.sh selector-cost` for the plan reader. Compiler friction
and the affected line counts are in [BLOCKERS.md](BLOCKERS.md).
The short-suffix example traps only on Pilot. Production uses guarded
windows. Lending a mutable word arena as a slice still reports LSR0107.

## Repository checks

A clean export passed the K-only check with no Rust tree configured. The repository
budget check passed seven categories, the caps suite passed 22 of 22
and issue formatting passed. The separate `python3 -B ref-check` run
checked 337 LLP documents and 2,305 references in 60,875 files with zero
errors and zero unchecked. The earlier audit passed `npm run check` in
48.67 seconds. Three attempts after the shared changes exceeded the
60-second budget.

```
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.
4 check(s) failed in 60.18s.
2 check(s) failed in 60.02s. (twice)
```

The Rust totals count the last summary per harness. The full run produced
91 summaries across 88 harnesses. The browser fixture printed two
nested summaries and dimensions printed one. All 43 web failures have entries in
evidence.json across 23 failing targets.
