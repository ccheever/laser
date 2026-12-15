# Contract view and test projection

This group implements the four paths in [coverage.csv](coverage.csv).
The table is the interface commitment. Coverage records what runs.

| Rust item | K counterpart | State owner |
|---|---|---|
| Frame { region, item, bound }, Clone, Default | CliUseFrame, copy and absent fields | K evaluator frame stack |
| UseViews | CliUseViews | Resolver borrows one pinned plan |
| EnclosingArm { id, use_id }, Copy, Clone | CliEnclosingArm | Resolved node's ordered arm list |
| ResolvedNode { node, use_id } | CliResolvedNode | K resolution result, borrowing views |
| UseViews::new | cli_use_views_new | K starts a fresh index |
| UseViews::resolve | cli_use_views_resolve, cli_resolve | K joins caller and declaration arms |
| UseViews::nodes | cli_use_views_nodes | K indexes and enumerates in plan order |
| ResolvedNode::arms | cli_resolved_node_arms | Resolved node lends the scope chain |
| ResolvedNode::use_source | cli_resolved_node_use_source | Map owns path bytes and spans |
| ResolvedNode::bindings | cli_resolved_node_bindings | Plan owns binding rows |
| ResolvedNode::id_binding | cli_resolved_node_id_binding | K selects the first test ID property |
| ResolvedNode::test_id | cli_resolved_node_test_id | K extracts string values |
| ResolvedNode::argument | cli_resolved_node_argument | Plan lends name and code |
| ResolvedNode::argument_alias | cli_resolved_node_argument_alias | K selects the innermost body scope |
| ResolvedNode::argument_alias_in | cli_resolved_node_argument_alias_in | K owns constructor and owner walk |
| ResolvedNode::caller_frames | cli_resolved_node_caller_frames | K selects a borrowed prefix |
| ResolvedNode::literal_value | cli_resolved_node_literal_value | K owns scope, fuel and constant evaluation |
| tests_json | cli_tests_json | K owns test and step ordering and byte writer |
| authored_json | cli_authored_json | K owns test and property projection |

Use [the lead's store and refusal conventions](../PLAN.md). All input
loans last one synchronous operation. The caller supplies disjoint,
initialized storage and releases it after copying the published prefix.
On short space discard scratch and retry. On trap discard the attempt.
No API suspends. Rust owns upstream parsing, compilation and the original
tests. No lasting cache or mutable process global crosses the boundary.

The named timing workload is the first login test in tests_decl.rs.
Compare optimized calls on identical declarations, including packing,
result allocation and drop. Alternate order, check bytes, report elapsed
nanoseconds and allocation bytes. This exploratory run establishes no
replacement threshold.

The second workload enumerates test IDs for two Badge mounts from
compiled_components/reviewed.rs. Include plan packing, resolution,
evaluation and destruction on every call. Time 20 groups of 512 calls
after two warmups, reversing each three-call order. Columns are shipping
Rust, integrated K, and a second Rust measurement as noise control.
Report median paired ratios and the middle 80% of pairs. Count requested
Rust heap bytes including growth separately. The K arena uses a 1024-byte
inline buffer per live arena before spilling.
