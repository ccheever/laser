# Dependency probes

Run `python3 repro/probe.py` from the group with the lane environment.
It scans the Contract K implementation tree for the four documented
declarations, then checks the isolated calls. The lowerer now provides
`cl_compile_route_pages_plan`. Its joined selector test returns an
attribute ordinal. The [provider coverage](../../../lower/expressions/coverage.csv)
records Rust preparation and temporary plan publication. The calls show the minimum inputs
needed by the consumer. Their eventual signatures depend on the provider.

The other three examples deliberately call unresolved names. The missing declarations in
the integration tree are the evidence of the gap. A standalone unknown
call only shows how the compiler reports it. None is a compiler defect
or a production module. No dummy implementation is linked.

| Consumer | Needed capability | Public name source | Affected Rust ranges |
|---|---|---|---|
| assert_scenarios.rs | Lower a checked and analyzed one-use wrapper | [lower](../../../lower/README.md) | 270–340 and 520–1201, 753/1419 (53.1%) |
| route_pages.rs | Evaluate a plan rooted at the checked routes and return a checked table | [lower](../../../lower/README.md) | 29–38, 66–94 and 228–234, 46/353 (13.0%) |
| vnext.rs | Borrow a graph with partial file, type and span information | [CLI](../../README.md) | 389–1104 and 1166–1253, 804/1253 (64.2%) |
| static_data_pages.rs | Format a parsed static data declaration independently of CLI compilation | [syntax](../../../syntax/README.md) | 395–418, 24/990 (2.4%) |

Counts include complete mixed blocks and their internal comments.
They measure how many lines touch a missing interface. K already owns
some decisions in these ranges. In particular, K controls the route
pass, failures and item leases. The Rust glue still supplies checked
data, the evaluator and table, and converts handles to public values.
The graph probe uses its public entry. The query also needs its
private partial loader. The formatter case alone prevents complete
test replay. Driver and editor cases also use Rust dependencies.
