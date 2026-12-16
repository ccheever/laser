# Contract CLI analysis handoff

The analysis group is experimental and blocked below rung 3. Keep
shipping Rust. The [ownership table](README.md) separates implemented
operations from the providers and state still in Rust. See
[coverage.csv](coverage.csv), [evidence.json](evidence.json),
[the study](research.md) and [blockers](BLOCKERS.md).

## Coverage

| Highest rung | Files | Assigned lines | Status |
|---|---:|---:|---|
| 0 | 5 | 1,746 | Replayed Rust tests |
| 1 | 0 | 0 | |
| 2 | 4 | 1,560 | Partial source files |
| 3 | 0 | 0 | |
| 4 | 0 | 0 | |
| Total | 9 | 3,306 | No complete source files |

These are the assigned files' physical lines. PLAN counts one trailing
empty segment per path. Partial rows include unported lines. No harness,
test adapter or generated binding counts toward production coverage.

## Checks

Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f, rustc 1.100.1,
Laser 3214567e49a7c269f30b969994aa3e2fde1541a2, macOS arm64.
The compiler executable and pin file agreed. The pre-change rerun
replayed 102 tests on each target, retained the five pinned mutation
samples and ended with `failures ['stock', 'adapted']`. Each Contract
suite had 2,275 passes, 116 failures, one abort and two ignored tests.
Each dependent suite passed 19. The current check compares failures by
name and preserves each Cargo exit separately.

## Changes since the pre-change check

No coverage row advanced. The four source commits moved the following work into K.

| Source | Commit | Newly owned by K |
|---|---|---|
| lowered.rs | `1e0f9241bf` | Typed-hole index, duplicate replacement and lookup by four coordinates |
| termination.rs | `3550fe238b` | Report and refusal order, main source string and four placement messages |
| build_advice.rs | `291ac7223e` | Warning ranks using the lower group's classifier on checked ranges |
| collection.rs | `476c49aa30` | Error prefix, missing map, directory request and required collection branches |

## Differential results

* Nine release library builds had 479 approved CheckIr sites out of
  682, with 203 residual. The joined wasm32 root had 2,676 of 2,837
  approved. The separate builds can count shared code more than once.
  Runtime checks remain enabled. Vendored base matched snapshot 007.
* All 157 cases passed on each of optimized native, ASan/UBSan, Pilot
  and wasm32. The Rust oracle checked 22 termination programs, 24 edge
  cases, 3 collection outcomes, 5 advice inputs, a paging digest,
  36 ordering vectors and 48 new fixtures.
* Of 360 seeded faults, 354 were refused and six were equivalent.
  The [survivors](mutation-survivors.tsv) include three comparisons
  where equality is unreachable. There were no final timeouts. The
  [sample tables](oracle/samples) include pins and input hashes.
  The placement audit includes two mapped u32 boundary cases.
* All five native projection checks passed 4,096 generated inputs each.
  All six negative controls were rejected. The eight additional
  workloads passed a million cases each. Their Rust references include original functions,
  extracted expressions and explicit models as detailed in research.md.
  These are section comparisons. No float parameter is involved.
* All 28 adapter entries passed positive controls. The check detected
  28 corrupted results, 28 skipped calls and 28 substitutions of the
  original Rust body. Two public omission modes used supplemental cases. See the recorded
  counts under `consumer_probes`. A stock-body substitution passes
  the normal Rust assertion despite the poisoned K return. The harness
  detects this loss of sensitivity and the missing binding call.

## Obstacles and handoff

Graph has no loader yet. The 897-line lowered row needs `cli_load_in`,
the 301-line termination row needs `cli_compile_entries`, the 236-line
advice row needs `cli_graph_base_in`, and the 126-line collection row
needs `cli_read_entry_source`. Recheck with `python3 repro/check.py`.
Individual loans beyond u32 still need streaming support in the bridge.
Assertions, profiles, locations and the lower
checker expose only parts or projections of the required inputs.
The [per-file list](BLOCKERS.md) identifies the outstanding provider
joins, ownership and diagnostics. The next step is to supply graph and
checked-plan leases, connect retention and map creation, then compare
fully materialized outputs and the original suite. No shared schema
change requested. The lane brief excludes reviewers, so Astra 6.3,
Fable and Neon were unavailable. No substitution or independent signoff.

[Prepared](oracle/bench.csv) K/Rust was 2.147 (95% interval 1.911–2.364).
[Including column packing](oracle/joined.csv) on 22 real plans it was
4.243 (3.806–4.283). These describe separate workloads. Each has
21 alternating pairs and a repeat-Rust control. The [additional pairs](oracle/cost.csv)
show K/Rust 1.986 for 64 descending hole rows and 6.162 for 512.
Ranking was 1.503, report IDs 0.909, refusal text 2.510 and the reply
1.060. Peak combined RSS was 3,440,640 bytes for that binary. The
research gives the intervals and exclusions. The full production
CLI remains unmeasured. The research records memory, remaining checks
and the test-profile dependency limitation.

## Integration results

The full `./check.sh` comparison exited 0. The integration tests
remain red. The unchanged tests ran with `cargo test --offline --locked --no-fail-fast
-p contract -p exact-agent-mcp -- --test-threads=2` on the stock copy
and on the scratch overlay. Both exited 101. No failures were added
or cleared. The command stopped the it binary at the same stack failure.
The runner replayed the 517 unreported names from that binary in
smaller groups, keeping the 2 MiB stack limit. Totals include recovery.

| Suite | Passed | Failed | Aborted | Ignored |
|---|---:|---:|---:|---:|
| Contract stock | 2,275 | 116 | 1 | 2 |
| Contract adapter | 2,275 | 116 | 1 | 2 |
| exact-agent-mcp stock | 19 | 0 | 0 | 0 |
| exact-agent-mcp adapter | 19 | 0 | 0 | 0 |

All 45 assigned cases reached K and 43 passed. The suite and recovery
recorded 63,171 binding returns across 26 operations. One child-process
case also needed its own isolated trace to establish attribution.
Those calls are separate from the suite total.

| Assigned tests | Passed | Reached K |
|---|---:|---:|
| collection_checks | 3/3 | 3 |
| collection_port | 5/5 | 5 |
| it/collection_bounds | 14/14 | 14 |
| ported | 7/9 | 9 |
| termination_coverage | 12/12 | 12 |
| In-module tests | 2/2 | 2 |

Both runs reported the following failures in scope and the same abort
outside it. The complete sets of failed names are in evidence.json.
Raw logs remain under `$CARGO_TARGET_DIR/cli-analysis` in stock.log,
adapted.log, stock_recovery.log and adapted_recovery.log.

```text
a_ported_entry_that_keeps_no_omissions_is_refused ... FAILED
every_app_compiles_to_the_same_plan_through_the_ported_entry ... FAILED
apps/frame/app.contract: the plan bytes differ
fatal runtime error: stack overflow, aborting
ABORT stack_depth::deep_whens_fit_a_small_stack -6
```

## Repository check

The follow-up `npm run check` passed budgets, all 22 cap tests and issue
formatting. During the last step it reported the following output.

```text
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.
2 check(s) failed in 60.01s.
```

All four commands passed separately with exit 0 under the compiler
team's timeout procedure. The budget check inspected seven categories.
The caps suite passed 22 of 22, issue formatting passed, and ref-check
validated 337 LLP documents and 2,372 references in 66,440 files with
zero errors and zero unchecked references. See the lane scratch logs
repo-steer.log, steer-caps.log, steer-caps-tests.log, steer-issues.log
and steer-references.log.
