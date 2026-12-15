# Sites group report

All four assigned files have K implementations. Stock Rust and the
adapter each fail the pinned census, so no file earns rung 3. No K
capability blocks any of the assigned lines. The check used compiler
2f0700f0 and Rust 1.100.1.

| Highest rung | Rust files | Physical source lines |
|---|---:|---:|
| 1 | 0 | 0 |
| 2 | 4 | 1,164 |
| 3 | 0 | 0 |

The rows cover panels.rs (60), sites.rs (812), tags.rs (224) and
visibility.rs (68). This group owns no Rust test files. See
[coverage.csv](coverage.csv), [the interface](README.md) and
[the study](research.md).

## Evidence

* The standalone native build verified with 446 Lean-approved sites
  and 497 residuals. The two test sources had 830 approved and 534
  residuals, and 500 approved and 518 residuals, respectively.
* Native optimized K, ASan/UBSan and Pilot agreed on 70 of 70 tests.
  The same 70 passed on wasm32. The suites contain 113 clock inputs,
  65 plans with 8,846 ordered replies and four private tests.
* The generated comparison matched Rust on 1,148,576 inputs each
  for clock text, vocabulary, visibility key lists, diagnostic text,
  bytecode and progress queries. The total was 6,891,456 comparisons.
  K now rejects malformed key boundaries splitting a UTF-8 scalar.
  The original regression returned 17 in all three engines.
* All 40 entry results matched Rust and each called its expected
  K function or query. Forcing early returns failed the entry test
  with all 40 missing calls. The collector verified the exact set.
* Native K matched 1,452,450 replies on all 2,582 test plans. The
  committed digest excludes the three extra build-script inputs. A
  fresh observer initially counted 2,585 plans and failed its digest
  assertion. Compiling with harvesting disabled before the test run
  yielded exactly the committed digest on the final observer.
* kmutate refused 33 of 33 deterministic samples. Four additional
  explicit faults were refused. One sample failed syntactically.
* The full check exits 1. Cargo exits 101 in stock, observer and
  adapter modes. The observer adds boundary and entry tests.
  The adapter adds entry and generated-input tests. Both builds
  passed their two extra tests. The table excludes these additions.
  The stock and adapter outcomes match by test name and status.
  Their generated census files are byte-identical.

| Unmodified suite | Passed | Failed | Ignored |
|---|---:|---:|---:|
| exact-core-plan | 457 | 1 | 0 |
| exact-core-cost | 25 | 0 | 6 |

The pinned census expects 81 apps and 101 plans. Both builds report 83
and 103. The additional entries are frame and web-fixture/routes/appearance.
Run `python3 -B repro/census.py` to reproduce the first line from the
pinned directories. Both Cargo builds reported

```
test app_and_declared_fixture_plans ... FAILED
census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger
error: test failed, to rerun pass `-p exact-core-plan --test census`
```

The initial dependent exact-core-link fails to build the seed examples.
Two Links initializers lack clipboard. The chosen dependent
exact-core-cost passed all active tests. At aa1a78cb3 the combined build
stops on the missing second SC_NONE declaration in the native projection.
An independent diagnostic then found two providers for base_Decimal.
The lead owns the join and the shared ledger. The exact errors and resolved earlier
failures are in [BLOCKERS.md](BLOCKERS.md). No other group's files
or pinned inputs were edited.

## Measurements and limitations

The clock-mixed median was 7.288 ms in K, 2.037 ms in Rust and
3.331 ms in the identical Rust control per 452,000 calls. Joint peak
RSS was 2,268 KiB. The census reported 156.02 seconds with the adapter
and 4.49 seconds in stock Rust. These are separate runs on a shared
machine. The adapter rebuilds projections for graph queries, and the
native replay validates its plan for every request. Neither measurement
predicts the cost of a persistent K plan owner.

Run `./check.sh` for the whole gate. The recorded run rebuilt the
library, both test suites, the three Cargo modes and every mutation
sample in one invocation. An earlier attempt ended at the collector
with an import error, documented in research.md. The recorded commands, pins, counts
and failures are in [evidence.json](evidence.json).

The repository check passed all 22 gate tests and checked 271 LLP
documents and 1,673 references with no errors or unchecked references. The read-only lead
ledger check reports `coverage.csv differs from the pin or group ledgers`.
All four sites rows matched the lead renderer in memory. The shared
ledger has 19 pending updates across groups and belongs to the lead.
