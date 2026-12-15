# Component lowering

Run `bash check.sh` with the tool and scratch variables in PORTING.md and
RUST_TREE pointing to the pinned workspace. The interface below describes
the target. Only coverage.csv records implemented work. Names of operations
in the table have the prefix cl_. No item in these files is public outside
contract-lower.

| Rust | K | Owner |
|---|---|---|
| ContextKey, def_name | ClContextKey, components_def_name | preparation owns the two flags, builder owns name bytes |
| CompiledDef, Compiled, Mappings | ClCompiledDef, ClCompiled, ClMappings | job owns definition index, prop and action captures, active mapping and restore stack |
| Prepared, AdmissionWork, prepare, prepare_with_expanded_tier | ClPrepared, three work counters, components_prepare_with_expanded_tier | preparation owns ordered template, site and definition maps and selected expansion until handoff |
| declare_component_defs | components_declare | builder reserves arms and ordered ranges before bodies |
| lower_component_bodies, in_declaration | components_bodies, components_mapping | job saves scope and dispatches bodies, restores on refusal |
| lower_component_use, lower_component_slot | components_use, components_slot | builder owns bindings, fill arms and published slots |
| framed_candidate, has_children_slot, direct_use_targets | components_frames, components_children, components_targets | admission borrows generation and owns feature and edge lists |
| prune_nested_dag, reachable_component_use_counts | components_prune, components_counts | admission owns reachability, depths and keep set |
| split_action_arg, extra_framed_reads | components_split_action, components_reads | job owns capture set, borrows argument ranges |
| project_types | components_project | admission owns instance correspondence and projected type indices |
| is_non_literal_symbol_expr, is_numeric_only_sides_expr | components_symbol, components_numeric | predicates borrow expression and type rows |
| style_results, style_prop_reads, bundled_family | components_results, components_style_reads, components_family | admission owns pending results, visited derives and family decisions |
| MAX_SHARED_DEPTH, Sharing, new, SharingMeter | CL_COMPONENTS_SHARED_DEPTH, ClSharing, sharing_new, meter words | job owns ancestor index, pending thunks, cached rows, depth stack, scopes, regions and arm owners |
| nodes, nodes_ordered | sharing_nodes | entry owns visitor stack, sharing saves arm and instance and advances order |
| prepare_when, prepare_each, prepare_match, when_key | sharing_region, sharing_key | builder owns regions and keys, job owns scoped arm table and route restore |
| shared_expression | sharing | job owns recursion guard and pending work, builder receives finished derives |
| SvgFold, hoist_svg | ClSvgFold, sharing_svg | job lends function declarations and owns fold work, graphics owns hoisting |

All fields of each shared type follow types.lsrk in declaration order.
The five admission tests and the three internal sharing tests stay in Rust.
The test meters belong to their harnesses. The oracle and runner are scaffolding. See the evidence for counts.
