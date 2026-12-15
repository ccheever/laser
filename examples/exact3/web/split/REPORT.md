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
| 4 | 0 | 0 | No independent review |

## Results

The [evidence](evidence.json) records both pins, commands, failure
excerpts and per-test K calls. The [study](research.md) covers the
ownership boundary, early failures, mutation misses and performance.
Checks were run by stage. The complete check must exit nonzero while
integration tests fail.

* Native and wasm32 release builds each had 2,053 Lean approvals and
  1,333 residual checks. The lead's eight-group build passed on both
  targets with all 232 exports including 13 from split.
* Four Rust harvest tests supplied selector, library, arm, boot and
  publication vectors. Together with loader examples and K limits,
  all 134 tests passed on optimized native, ASan/UBSan, Pilot and wasm32.
  Eight direct wasm ABI checks passed.
* One million native differential cases passed. The final tests caught
  all 18 sampled mutations and the direct bypass of each split export.
* All 16 unmodified split tests passed. Fourteen reached split directly
  and two used the regions eligibility provider in the trace run.
  The partial build matched all 52 published files and 833,455 bytes
  across Notes, the routed fixture, read routes, stack routes and Shop.

| Rust suite | Passed | Failed | Ignored |
|---|---:|---:|---:|
| Full web through partial adapter | 1039 | 45 | 250 |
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

1. The Oxc parser, scope resolution, inertness classification, diagnostics
   and reparse checks remain in Rust. See [provider request](NOTES.md).
2. The adapter still supplies route matching, source map and plan facts,
   resolved tabs, SDUI rewriting, sequencing and the final census and
   file commit. No complete K ownership proof exists for these paths.
3. The pinned startup contract has `&& marks != 0:` where the original
   cold-scroll test requires `and marks != 0` followed by a newline.
   Line 28 reports zero matches instead of one before any build.
   The sibling turn-journey.rs line 47 expects the current syntax
   and its nine tests passed.
4. Browser dependencies are missing. The routes dependent has identical
   failures on Rust and K, including missing records, release byte delta,
   keyboard seed and source size. Rust reproduces the web snapshot,
   Notes and route size failures listed separately above. Other full
   web failures remain unclassified. Keep the original fixtures and
   byte limits until the owners reconcile them.
5. The loader lost all 14 paired samples with median K/Rust ratios of
   9.68 without a library and 12.38 with one. Peak combined RSS was
   2,588,672 bytes. Integrated performance remains unmeasured. Revisit
   after the ownership and integration blockers, before any adoption.

Run `./check.sh` for the complete gate and `./check.sh bench` for the
loader baseline with the pinned lane environment. Compiler friction
and the mutable word arena reproducer are in the lane's BLOCKERS.md.

## Repository checks

The fresh K-only check passed with an absent Rust tree. The repository
budget check passed seven categories, the caps suite passed 22 of 22
and issue formatting passed. The separate `python3 -B ref-check` run
checked 310 LLP documents and 2,091 references in 47,049 files with zero
errors and zero unchecked. The combined `npm run check` timed out twice.
Its first run timed out in reference validation. On retry the timeout
also affected caps tests and issues.

```
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.
2 check(s) failed in 60.02s.
4 check(s) failed in 60.04s.
```

The Rust totals count the last summary per harness. Two nested browser
results and one nested dimensions result were excluded. All 45 web
failures have entries in evidence.json across 24 failing targets.
