# Contract source graph

Experimental graph group for the [CLI plan](../PLAN.md). The table fixes
the intended interface first. [Coverage](coverage.csv) records what runs.
All identifiers refer to the lead's immutable store or a live provider
lease. The graph owns each load's scratch, file order, path identity,
consultations, declarations and diagnostics. A successful graph or a
partial graph retains its child leases until the last consumer releases
it. Discard unpublished allocations on capacity failure or a trap.
Session owns the compilation context, overlays, caches and policy budget.
The filesystem performs requested operations. No borrowed slice spans
a request.

| Rust item | K interface | State owner |
|---|---|---|
| sources::Source { path, origin } | CliSource | Graph |
| sources::Package { name, version, root, manifest } | CliPackage | Graph |
| sources::SourceGraph { sources, packages, consulted, errors, owners } | CliSourceGraph | Graph |
| sources::design_path, design_path_in | cli_design_path, cli_design_path_in | Graph selects a path from manifest, file and session facts |
| sources::code_beside | cli_code_beside | Graph selects binding eligibility |
| sources::tail::GraphBase (also re-exported) | CliGraphBase | Graph retains the compiled base independently of design changes |
| GraphBase::design_facts | cli_graph_base_design_facts | Graph owns output, Forma and lower own token results |
| GraphBase::tail, tail_with_design | cli_graph_base_tail, cli_graph_base_tail_with_design | Graph allocates a fresh tail per call |
| Sources, Import, LOADS | CliSourceTable and graph import rows, oracle counter | Graph owns correlated unit columns, test owns counter |
| Sources::{paths, digested, home, path, resolve, relocate} | cli_source_unit, cli_source_resolve, cli_source_relocate, cli_graph_move | Graph via shared/source_table |
| Sources::entry_name | cli_graph_entry_name | Graph owns scoped names |
| check_source_types | cli_graph_check_source_types | Graph selects type check, types owns result |
| load, load_in, read_all_in, graph_base_in | cli_load, cli_load_in, cli_read_all_in, cli_graph_base_in | Graph owns active and completed file IDs, refused prefix, finish stages |
| load::load_partial_in, load_partial_with_sources | cli_load_partial_in, cli_load_partial_with_sources | Graph retains revisions through refusal |
| Loader::load_resolved, package_path | cli_graph_load_resolved, cli_graph_package_path | Graph owns DFS and parent steps |
| load::take_components, digest | cli_graph_take_components, cli_graph_digest | Graph owns ordered components and hash output |
| Loader::{data_sources_from, names_module} | cli_graph_data_sources_from, cli_graph_names_module | Graph owns visited aliases and source names |
| Loader::{load_data_packages, link_locals, load_implicit_packages, load_view_packages} | cli_graph_load_data_packages, cli_graph_link_locals, cli_graph_load_implicit_packages, cli_graph_load_view_packages | Graph owns package and binding sets |
| static_data::{check_text_data_decls, MAX_STATIC_DATA_BYTES} | cli_check_text_data_decls, CLI_GRAPH_DATA_LIMIT | Graph selects first external declaration and cap |
| Loader::load_static_data | cli_graph_load_static_data | Graph owns cache and attachment order |
| tail::graph_base_from_compiled | cli_graph_base_from_compiled | Graph borrows compiled sources and freezes snapshots |

Other crate-private re-exports retain their defining group's interface.
Entry reads, use fixes, helpers, refused names and members belong to
imports. Admitted loads and preflight belong to targets. Only the lead
defines shared layouts.

Run `./check.sh` with the lane environment or the variables in PORTING.md.
Use `./check.sh bench` for paired samples. Oracle and adapter code is
scaffolding excluded from coverage.
