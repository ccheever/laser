# Sites group report

All four assigned files have K implementations at rung 2. The original
Rust census assertion fails in both stock and K-backed builds, blocking
rung 3. No assigned file is partial or untouched. This group owns no
Rust test files. The check used Laser 91ed8193 and Rust 1.100.1.

| Highest rung | Rust files | Physical source lines |
|---|---:|---:|
| 1 | 0 | 0 |
| 2 | 4 | 1,164 |
| 3 | 0 | 0 |

The rows cover panels.rs (60), sites.rs (812), tags.rs (224) and
visibility.rs (68). See [coverage.csv](coverage.csv), [the interface](README.md),
[the audit response](AUDIT-RESPONSE.md) and [the study](research.md).

## Results

* The standalone build worked with RUST_TREE and EXACT3_BASE unset.
  Lean approved 448 sites with 497 residual checks. The two test
  sources had 1,183 approved with 543 residual and 533 approved with
  518 residual. The vendored base text matches snapshots 005 and 006.
* The 33 quick and 80 extended tests passed on native optimized K,
  ASan/UBSan, Pilot and wasm32. They include 113 clock inputs, 101
  complete traces with 17,701 ordered replies and 11 private tests.
* Native K matched all 2,014,449 replies on 2,587 plans across all
  36 operations. Every committed stream appeared in the fresh harvest.
* Eight generated comparisons passed on 1,148,576 inputs each.
  Those 9,188,608 comparisons include a vocabulary check against the
  observer's word numbering. Separate checks compare layout decisions
  with the pinned Rust table_part and form_control implementations.
* All 40 entry results matched Rust. Every entry called the expected
  K function or operation. Forcing early returns produced exactly
  40 missing calls and the expected failing test.
* The 24 independent audit edits, their four-edit combined library,
  three earlier query edits and four other explicit seeds were all
  refused. The sampler also refused 192 of 192 edits across eight
  files. A sampled edit can be rejected by compilation. The named
  audit edits each compiled and failed at least one test.
* The repository's npm gate passed 22 of 22 tests. The lead ledger
  command rendered 115 unique paths with all four group rows intact.
  The parent source join succeeded in memory. After the integration
  merge at 513a16a27 the repository check passed again, including
  310 LLP documents and 2,089 references with zero errors or unchecked
  references.

## Integration blocker

`./check.sh` exits 1. Cargo exits 101 in stock, observer and adapter
modes. All original test names and statuses match. The observer adds
two passing tests for reference entries and boundary vectors. The
adapter adds three passing tests for entries, generated inputs and
the committed replies. This table excludes those extra tests.

| Unmodified suite | Passed | Failed | Ignored |
|---|---:|---:|---:|
| exact-core-plan | 457 | 1 | 0 |
| exact-core-cost | 25 | 0 | 6 |

The pinned census expects 81 apps and 101 plans. All three builds
produce 83 apps and 103 plans. The additional app entries are frame
and web-fixture/routes/appearance. The candidate files are byte-identical.
`python3 -B repro/census.py` reproduces the first line from the pinned
directories. The original test and its fixture remain unchanged.

```
test app_and_declared_fixture_plans ... FAILED
census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger
error: test failed, to rerun pass `-p exact-core-plan --test census`
```

The initial dependent exact-core-link fails to build its stock examples.
Two Links initializers lack clipboard. The chosen dependent
exact-core-cost passed all active tests. See [BLOCKERS.md](BLOCKERS.md)
for those diagnostics, the census hash and earlier compiler friction.

## Measurements and limitations

Median times per 452,000 mixed clock calls were 3.666 ms in K, 1.938 ms
in Rust and 1.977 ms in the identical Rust control. The joint process
peak was 2,268 KiB. See [baseline.tsv](baseline.tsv). These shared-host
samples do not establish a speed ratio. The adapter now projects local
rows or parent chains for ordinary per-node queries. Global and
region-linked queries still rebuild full projections. The native
replay validates the plan on each request. The failing census took
4.29 seconds in stock Rust and 146.55 seconds with the adapter,
so projection and integration cost remain a concern.

The Update 4 comparison on 9d7587d8 is in d812c33a8. The next run
exhausted disk space during adapter linking. The retry omitted Cargo
test debug symbols and used the newly exported 91ed8193 compiler.
The first expanded run still accepted two style edits and one buffer
boundary edit. The subsequent tests cover all 256 style bits and the
exact output capacity. See [the main evidence](evidence.json),
[the audit edit results](oracle/seeded.json) and
[the sample logs](oracle/mutations) for commands, counts and outcomes.
