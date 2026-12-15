# Termination analysis

The interface follows [the lowering plan](../PLAN.md). Rows 94–116 of
[the shared declarations](../types.lsrk) fix tags and field order. The
table specifies the target. See coverage.csv for implemented behavior.

| Rust | K | Owner |
|---|---|---|
| LIST_STEP_LIMIT | CL_TERMINATION_LIST_STEP_LIMIT | immutable VM threshold |
| Input and all variants | ClTermInput tags 0–20 | K provenance leaves, borrowing plan IDs |
| Inputs, Inputs::values | ClInputs, cl_termination_inputs_values | result generation owns shared causes and ordered unique leaves |
| Bound::{AtMost,FromInput,FromInputs} | ClBound tags 0–2 | result generation |
| Site and all variants | ClTermSite tags 0–8 | result generation, borrowing plan IDs |
| Assumptions::AdmittedValues | ClAssumptions tag 0 | constant per result |
| SiteBound and site, steps, instances, assumptions | ClSiteBound and same fields | result generation also retains private remedy masks |
| SiteBound::holds_for_all_admitted_values | cl_termination_site_bound_holds_for_all_admitted_values | pure scalar projection |
| termination_bounds | cl_termination_bounds | K pass publishes ordered bounds |
| Check, Check::new, with_render_bindings | ClCheck, cl_termination_check_new, cl_termination_check_with_render_bindings | cl_termination_check owns pass, evaluation stack, graph and scoped cache |
| Check::coverage, iteration_sites, bounds | cl_termination_check_coverage, cl_termination_check_iteration_sites, cl_termination_check_bounds | borrow published analysis |
| Coverage, Coverage::rows | ClCoverage, cl_termination_coverage_rows | K visited sets and expected counts, static labels |
| Check::has_warnings, warnings | cl_termination_check_has_warnings, cl_termination_check_warnings | K scans bounds, formats step and row diagnostics |
| plan_warnings, plan_warnings_mapped, append_warnings | cl_termination_plan_warnings, cl_termination_plan_warnings_mapped, cl_termination_append_warnings | K formats ordered step diagnostics and resolves source spans |

The caller lends an admitted Plan projection for a synchronous call. K
allocates within exclusive scratch, publishes on success and abandons
unpublished storage on capacity refusal. Retry starts a fresh pass. No
loan crosses return. The result owner retains output until its last reader.
Rust supplies the reference, table projection and ABI transport. Run
`./check.sh` with the environment in PORTING.md, or `./check.sh bench`
for paired optimized samples.
