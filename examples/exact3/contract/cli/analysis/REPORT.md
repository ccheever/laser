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
The compiler executable and pin file agreed. Checks ran in stages on
the same pins, with separate Cargo jobs for stock and the adapter.
Run `./check.sh` for the full sequence, including the failing suites.

* Five lean-checked release libraries had 103 approved sites out of
  127, with 24 residual. The joined wasm32 test root had 2,125 of
  2,149 approved. Runtime checks remain enabled.
* All 102 cases passed on each of optimized native, ASan/UBSan, Pilot
  and wasm32. The oracle checked 22 original termination programs,
  24 edge cases, 3 collection outcomes, 5 advice inputs, a paging
  digest and 36 ordering vectors.
* Of 200 seeded mutations, 197 were refused and three were equivalent.
  No timeout. See [survivors](mutation-survivors.tsv). The placement
  audit includes two native u32 length boundaries.
* The native binding comparison ran 4,096 generated inputs per operation
  on five operations. All six controls were rejected when omitting
  one operation or perturbing an ID.
* Each of the 20 observed binding results was corrupted in isolation
  and the chosen passing Rust case failed every time. In a second build
  all 20 positive runs passed and all 20 early returns before K failed.
  This proves use of the selected outputs, with no claim for hidden
  producer state or unobserved entry points.

## Obstacles and handoff

Graph has no loader yet. Assertions, profiles, locations and the lower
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
21 alternating pairs and a repeat-Rust control. The full production
CLI remains unmeasured. The research records memory, remaining checks
and the test-profile dependency limitation.

## Integration results

The unchanged tests ran with `cargo test --offline --locked --no-fail-fast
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

Every assigned case reached K. There were 62,535 binding returns in
the adapted suite and recovery across 20 operations. One child-process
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

The first `npm run check` passed budgets, all 22 cap tests and issue
formatting. During the last step it reported the following output.

```text
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.
2 check(s) failed in 60.01s.
```

All four commands passed separately with exit 0 under the compiler
team's timeout procedure. The budget check inspected seven categories.
The caps suite passed 22 of 22, issue formatting passed, and ref-check
validated 337 LLP documents and 2,371 references in 66,385 files with
zero errors and zero unchecked references. See the lane scratch logs
repo.log, caps.log, caps-tests.log, issues.log and references.log.
