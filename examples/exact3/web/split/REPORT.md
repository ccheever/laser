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

## Ownership changes on compiler 3214567e

The library adapter now passes raw Oxc occurrences to K. K assigns name
IDs, builds local arenas for ranks and use records, sorts references and
sets statement ranges. It also checks an earlier scope for collisions
before accepting another module. Eight comparisons with shipping share
cover that order. The previous adapter wrongly diagnosed module b when
module a already disabled sharing. Oxc still owns syntax and resolution.
No row advanced a rung.

## Changes after the second audit

The [audit response](AUDIT-RESPONSE.md) maps G1 and G2 and the earlier
six findings to checks. K now checks module count and activation
headers before each parse. The adapter propagates an invalid parent
chain as an error and grows retry buffers through u32::MAX. The
[lead notes](NOTES.md) specify which inputs remain unavailable.
Set RUST_TREE to the Exact3 checkout at its pin and run `./check.sh` for the combined
comparison. See [evidence](evidence.json) for commands and test names.

## Results on compiler 3214567e and Rust 1.100.1

The full comparison exited zero. The adapter and local stock Rust had
the same failures by name and target. Both full web invocations still
exited 101. They had the same 43 failure messages after path cleanup.
No new web failures appeared on this machine.

* Native and wasm32 each had 2,736 Lean approvals and 1,743 residual
  checks. The 13-group join exported 601 functions including 23 from split.
  Both targets had 16,738 approvals and 7,725 residual checks. The
  1,702,387-byte Wasm artifact passed 189 embed calls. The first
  ten-group run stopped at native verification.
* The six Rust harvest tests plus the loader and file-map references
  reproduced 239 vectors. With 40 additional checks all 279 passed
  optimized native, ASan/UBSan, Pilot and wasm32. Eight direct wasm ABI
  calls passed.
* Eight million reader and writer inputs, one million selector subjects
  and one million boots passed. A further million binding inputs compared
  scope conflicts, Rust sorted keys and use triples or refusal statuses. Valid inputs use Rust reference answers.
  Invalid binding inputs check refusal classes. All 1,112,064 Unicode
  scalars matched on both sides of a word.
* All nine executable changes failed on completed tests. The exact
  separator mutation failed four Rust cases, including the 557-byte
  E18 boot. Unedited K files retain historical samples at their original
  pins. The binding sweep rejected 39 of 40 changes. Its first run missed
  role 16 in a statement. A new test killed that fault. The remaining
  [equivalent comparison](mutation-survivors.tsv) tests equality where
  the IDs must already differ. Sample refusals include compiler errors.
* All 16 original split tests passed. Fourteen reached split directly
  and two used the regions eligibility provider. Each of the 23 direct
  K bypasses failed at least one test. Skipping each of 24 Rust bindings
  failed a test that passed after restoration. All 24 controls that
  substituted the original Rust answer were rejected by the check
  for sensitivity to a poisoned K result. Two dedicated tests
  cover the document and runtime writers now called internally.
  Returning early from web_split_files, web_split_activations or
  web_split_route_test failed routed_data_apps_share_authenticated_modules.
* The partial build matched all 52 published files and 833,455 bytes
  across Notes, the routed fixture, read routes, stack routes and Shop.

| Rust suite | Passed | Failed | Ignored |
|---|---:|---:|---:|
| Full web, both builds | 1041 | 43 | 250 |
| Web library, stock control | 455 | 0 | 117 |
| SDUI server dependent through partial adapter | 40 | 0 | 0 |
| Routes dependent, both builds | 86 | 5 | 21 |
| Cold-scroll alone, both builds | 0 | 1 | 0 |
| Events and authored data, stock subset | 39 | 2 | 3 |
| Route requests, stock subset | 4 | 1 | 0 |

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
   The adapter packs complete fields and aggregates into u32 spans.
   Larger inputs still require streaming and some packing conversions
   can panic. No full ownership or large-input parity is claimed.
3. The pinned startup contract has `&& marks != 0:` where the original
   cold-scroll test requires `and marks != 0` followed by a newline.
   Line 28 reports zero matches instead of one before any build.
   The sibling turn-journey.rs line 47 expects the current syntax
   and its nine tests passed.
4. Browser dependencies are missing. Rust reproduced the routes
   failures for missing records, release byte delta, keyboard seed
   and source size. The local stock run reproduced all 43 web
   failures, including the snapshot, Notes and route-request size
   failures. The byte ceilings, fixtures and test assertions remain
   unchanged.
5. In the [paired loader measurements](baseline.json), K lost all
   14 pairs. Median K/Rust ratios were 11.95 without a library and
   23.99 with one. Peak combined RSS was 2,605,056 bytes. Editing 256
   files and inserting two through the [converted map](file-cost.json)
   took a median 130.58 times the Rust cost with a wide range, 23.44
   to 1,056.17. Peak combined RSS was 7,454,720 bytes. At 40,000
   documents and templates, the [census](scale.json) took 27.21 ms
   at the median, down from 4,080 ms before sorting changed. K won
   all five pairs at this size. The process peaked at 109,559,808
   bytes. The [selector](selector-cost.json) took 31.35 times the
   Rust time through the adapter and 0.464 times with a prepared view.
   The process peaked at 31,719,424 bytes. [Library extraction](library-cost.json)
   took a median 2.204 times Rust for four declaration pairs and 0.453
   times Rust for 128 pairs. Both ranges cross parity. Peak combined RSS
   was 12,058,624 bytes. The [study](research.md)
   reports paired ranges and limitations. No whole-publisher performance
   comparison or parity claim follows from these isolated measurements.

Run `./check.sh bench` for the loader, census and map, and
`./check.sh selector-cost` for the plan reader and library. Compiler friction
and the affected line counts are in [BLOCKERS.md](BLOCKERS.md).
The short-suffix example traps only on Pilot. Production uses guarded
windows. Lending a mutable word arena as a slice still reports LSR0107.

## Repository checks

The combined repository command `npm run check` passed on retry in
37.96 seconds. The first attempt exceeded its time budget. Running
the four commands separately also passed all seven budget
categories, 22 caps tests, issue formatting and 2,475 references in
337 LLP documents across 74,414 files. There were zero errors and zero
unchecked references. The earlier attempt reported

```
caps tests: spawnSync node ETIMEDOUT
issues: spawnSync node ETIMEDOUT
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.
4 check(s) failed in 60.06s.
```

The web totals use the last summary per harness. Nested runs printed
extra summaries. There were 90 summary lines on the adapted build and
91 on stock Rust. Both covered 88 harnesses with 23 failed targets.
The ledger keeps the individual exit codes, test names and excerpts.
