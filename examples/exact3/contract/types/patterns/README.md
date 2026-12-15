# Patterns, resource bindings and component checks

The caller lends parsed syntax, component and scope references,
type shapes and ordered provider replies. K selects visits and
publication sites and writes diagnostics. Temporary storage belongs
to one invocation. On a short output the caller discards the reply,
grows both scratch slices and repeats the query.

| Rust entry | K entry | Ownership |
|---|---|---|
| each::args_scope, visible, answer, gate | ct_patterns_each | Cursor precedence, item and key checks, reply wrapper and gate decision |
| owned::host_rows_by_placement | ct_patterns_owned | First matching host resource, device fact exemption and refusal |
| persist::check | ct_patterns_persist | Child and root checks, slot selection and repair message |
| properties::check_requires_list, check_component_properties | ct_patterns_property, ct_patterns_old | Action binding, clause order, rewriting and refusal |
| match_arms::classify, check_arm_pattern, check_exhaustive, arm_bindings_lenient | ct_patterns_classify, ct_patterns_arm, ct_patterns_cover | Subject, bindings, coverage and missing cases |
| match_arms expression, view and owner checks | ct_patterns_visit | Ordered scope and expression requests |
| injects::check_injects | ct_patterns_inject | Provider resolution, cache and visits |

The table records the intended boundary. See coverage.csv for
the status of each implementation.
