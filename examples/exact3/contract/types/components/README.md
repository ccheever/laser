# Component checking

The caller lends the parsed component graph, scope frames, declaration
types and results of calls to inference and neighboring checkers. K
owns eligibility, visit order, dependency traversal, updates and
diagnostics. Selectors borrow declaration indices until the end
of the call. The caller retains the typed syntax and publishes
the returned values to the requested slots. A short result discards
the current candidate and retries with a new scratch loan.

| Rust module | Planned K surface | State |
|---|---|---|
| closed | ct_components_attr, ct_components_candidate, ct_components_closed | Attribute policy, local eligibility, reachability, use validation and bounded DAG |
| uses | ct_components_uses, ct_components_action, ct_components_prefer | Component lookup, provisional scopes, binding checks and error precedence |
| component/derives | ct_components_dependencies, ct_components_settle, ct_components_derive | Free reads, dependency order, cycles and refinement |
| component | ct_components_check and supporting projections | State, prop, handler and initializer checks, captures and publication |

The coverage table records which parts have evidence.
