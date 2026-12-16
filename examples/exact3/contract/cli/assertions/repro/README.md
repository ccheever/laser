# Dependency probes

Run `python3 repro/probe.py` from the group with the lane environment.
It scans the Contract K implementation tree for the four documented
declarations, then checks the isolated calls. The lowerer now provides
`cl_compile_route_pages_plan`. Its joined selector test returns an
attribute ordinal. The [provider coverage](../../../lower/expressions/coverage.csv)
now records K control of plan jobs through borrowed compiler services.
The [expression visitor](../../../lower/expressions/coverage.csv) still
requires Rust typed scopes and expansion. A selected attribute index
alone cannot supply a compiled expression.

The other three examples deliberately call unresolved names. The missing declarations in
the integration tree are the evidence of the gap. A standalone unknown
call only shows how the compiler reports it. None is a compiler defect
or a production module. No dummy implementation is linked.

| Consumer | Needed capability | Public name source | Affected Rust ranges |
|---|---|---|---|
| assert_scenarios.rs | Lower a checked and analyzed one-use wrapper | [lower](../../../lower/README.md) | 270–340 and 520–1201, 753/1419 (53.1%) |
| route_pages.rs | Evaluate a plan rooted at the checked routes and return a checked table | [lower](../../../lower/README.md) | 29–38, 66–94 and 228–234, 46/353 (13.0%) |
| vnext.rs | Borrow a graph with partial file, type and span information | [CLI](../../README.md) | 414–421, 439–1104 and 1166–1253, 762/1253 (60.8%) |
| static_data_pages.rs | Format a parsed static data declaration independently of CLI compilation | [syntax](../../../syntax/README.md) | 395–418, 24/990 (2.4%) |

Counts include complete mixed blocks and their internal comments.
They measure how many lines touch a missing interface. K already owns
some decisions in these ranges. In particular, K controls the route
pass, failures and item leases. The Rust glue still supplies checked
data, the evaluator and table, and converts handles to public values.
The graph probe uses its public entry. The query also needs its
private partial loader. The current count excludes the provenance context, file rendering and map construction now handled by the shared K functions. The formatter case alone prevents complete
test replay. Driver and editor cases also use Rust dependencies.

## Typed array test boundary

Run `"$LASER" test repro/rows/local.lsrk --json`. On compiler
3214567e the mutable loan passes all three arms. It received LSR0107
on 335a4d45. This numeric record case is resolved. The shared
CliScenarioCell has a Boolean field and remains subject to LSR1003.

## Shared scenario boundary

Stage [allowed.lsrk](rows/allowed.lsrk) and the original
[scenario provider](../../shared/scenario.lsrk) as siblings in scratch.
Build with `"$LASER" build allowed.lsrk --release --lean --emit-abi allowed-abi --static-lib allowed.a`.
The compiler reports LSR1003 for CliScenarioCell.allowed. A full
numeric loan restores the shared arenas across calls, so the limitation
holds back zero production lines. The adapter still needs actual code
and value leases from the plan and evaluator.

## Joint plan import

The probe stages the new lower and plan providers unchanged from
the CLI lead. It checks a single root importing both. On 3214567e
the shared names PlanArg and PlanLabel conflict between lower_ops
and records. Each provider also runs separately. The wrapper probe
checks that the job reaching phase 13 cannot publish a plan until
the builder completes. Another test gets a route ordinal and initial
expression requests. The value probe round-trips the bits of negative
zero. These are provider checks only. The production selector still
uses the original K lowerer code and the host supplies the checked
expressions, VM results and public map.
