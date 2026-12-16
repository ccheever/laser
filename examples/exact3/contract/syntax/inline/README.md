# Contract syntax expansion

The table names the interface target. See [coverage.csv](coverage.csv) for
the implemented subset. Inputs are checked document IDs in the order and
representation of [PLAN.md](../PLAN.md). A pass owns its temporary
generation, counters, stacks, maps and result rows. The caller lends
disjoint storage for the duration of the call. No pointer survives a
reset. Exhaustion discards the generation, retry starts fresh, and a trap
discards it with unknown charge. Diagnostics retain source order. Only
the caller publishes completed lengths.

| Rust in src/inline.rs unless qualified | K counterpart | Owner |
|---|---|---|
| lifted, hoisted | cs_lifted, cs_hoisted | expansion name storage |
| DEVICE_FACTS, device_fact, reads_device | CS_DEVICE_FACTS, cs_device_fact, cs_reads_device | immutable spellings and borrowed resource |
| Expanded | CsExpanded | expansion result including root, thunk list, owners, instances, body and declaration indexes, captures, regions, owned requests, early states and exclusions |
| OwnedRow, Thunk | CsOwnedRow, CsThunk | expansion result, expression and visibility IDs in its document |
| Owner (Root, Instance, Arm), Instance | CsOwner, CsInstance | expansion stack and result, parent and optional caller span by ID |
| Expanded::component_actions | cs_component_actions | result borrows paired actions and instance IDs |
| inline, expand, expand_mapped | cs_inline, cs_expand, cs_expand_mapped | expansion publishes first error or result |
| expand_all, expand_for_verification | cs_expand_all, cs_expand_for_verification | expansion owns hygiene and caller capture mode |
| expand_checked, expand_checked_selective, expand_checked_for_verification | cs_expand_checked, cs_expand_checked_selective, cs_expand_checked_for_verification | expansion before hygiene, caller loans exclusions |
| expand_typed, expand_selective, expand_selective_sites | cs_expand_typed, cs_expand_selective, cs_expand_selective_sites | expansion owns ascriptions, compiled bodies and instance maps |
| hygiene, is_action | cs_hygiene, cs_is_action | expansion borrows declarations, substitute owns action hygiene |
| attribute_values, commands | cs_attribute_values, cs_commands | queries borrow attributes and statements |
| owned::ResourceDecl::request_reads | cs_request_reads | expansion owns sorted names and binding stack |
| routes::ROUTE_ENTRY_VAR, ROUTE_TAB_VAR, ROUTE_HOLD_SLOT | CS_ROUTE_ENTRY_VAR, CS_ROUTE_TAB_VAR, CS_ROUTE_HOLD_SLOT | immutable bytes |
| routes::collect_expr_idents, guard_root_resources, has_settled_route_guards | cs_collect_expr_idents, cs_guard_root_resources, cs_has_settled_route_guards | expansion owns scoped walk, visited derives and ordered sets |
| routes::expand_outlets, normalize_stack_splits | cs_expand_outlets, cs_norm_splits | expansion edits a private view, normalization owns the shared split operation |
| calls module, resolved_derives, subst_values | cs_expand_file and calls helpers, cs_resolved_derives, cs_subst_values | substitute group owns these three modules |

The group has no direct exact-motion call. It consumes normalized declarations.
No shipping Rust files change. Check and oracle scaffolding are excluded from
port totals.

With the lane environment active and RUST_TREE set to the reference
workspace, run ./check.sh for replay or ./check.sh bench for the paired
samples. ./check.sh build needs no Rust sources. The first output line
names a fresh scratch directory containing the logs and, on a successful
full check, evidence.json. The tracked copy is the last verified snapshot.
