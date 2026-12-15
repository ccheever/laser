# Contract source locations

This is the interface plan. See coverage.csv for the implemented subset.
The compilation owns the source graph and lowering store. The map holds
leases on both through its last query. Publication owns the declarations
it copies. Development tables own the digest, revision and ordered
locations. Component locations own file and range indexes. Each call
owns its transient indexes and publishes into disjoint caller loans.
The caller releases the loans after consuming the result. An ordinary
writer failure publishes nothing. A trap discards the attempt.

Run ./check.sh with RUST_TREE set to the pinned Exact3 checkout and the
compiler, checker, pins and scratch directories in the port environment.
Run ./check.sh bench for raw paired plan digest timings and peak memory.
Compare alternating batches over identical plan bytes and require exact
hex output before timing. No shipping performance claim.

## Public interface

| Rust module | Rust item | K item | Owner |
|---|---|---|---|
| `component_costs` | `SourceMap::component_code_costs` | `cli_source_map_component_code_costs` | Map |
| `map` | `paint_row` | `cli_paint_row` | Map |
| `map` | `SourceMap` | `CliSourceMap` | Map |
| `map` | `PublicationDeclarations { text, replay, widget_sources }` | `CliPublicationDeclarations` | Map |
| `map` | `compile_path_mapped_with_omissions` | `cli_compile_path_mapped_with_omissions` | Map |
| `map` | `compile_path_mapped_with_omissions_and_warnings` | `cli_compile_path_mapped_with_omissions_and_warnings` | Map |
| `map` | `compile_path_mapped_inline` | `cli_compile_path_mapped_inline` | Map |
| `map` | `plan_digest` | `cli_plan_digest` | Map |
| `map` | `contract_revision` | `cli_contract_revision` | Map |
| `map` | `contract_revision_label` | `cli_contract_revision_label` | Map |
| `map` | `SourceMap::compiled_app_root` | `cli_source_map_compiled_app_root` | Map |
| `map` | `SourceMap::source_graph` | `cli_source_map_source_graph` | Map |
| `map` | `SourceMap::publication_graph` | `cli_source_map_publication_graph` | Map |
| `map` | `SourceMap::publication_declarations` | `cli_source_map_publication_declarations` | Map |
| `map` | `SourceMap::event_streams` | `cli_source_map_event_streams` | Map |
| `map` | `SourceMap::admitted_manifest` | `cli_source_map_admitted_manifest` | Map |
| `map` | `SourceMap::wrote_notfound` | `cli_source_map_wrote_notfound` | Map |
| `map` | `SourceMap::collection_source` | `cli_source_map_collection_source` | Map |
| `map` | `SourceMap::compiled_sources` | `cli_source_map_compiled_sources` | Map |
| `map` | `SourceMap::compiled_design` | `cli_source_map_compiled_design` | Map |
| `map` | `SourceMap::surface_signature` | `cli_source_map_surface_signature` | Map |
| `map` | `SourceMap::relocate_sources` | `cli_source_map_relocate_sources` | Map |
| `map` | `SourceMap::relocate_sources_through` | `cli_source_map_relocate_sources_through` | Map |
| `map` | `SourceMap::command` | `cli_source_map_command` | Map |
| `map` | `SourceMap::tool_names` | `cli_source_map_tool_names` | Map |
| `map` | `SourceMap::translation_calls` | `cli_source_map_translation_calls` | Map |
| `map` | `SourceMap::write` | `cli_source_map_write` | Map |
| `map` | `SourceMap::node` | `cli_source_map_node` | Map |
| `map` | `SourceMap::binding_source` | `cli_source_map_binding_source` | Map |
| `map` | `SourceMap::handler_source` | `cli_source_map_handler_source` | Map |
| `map` | `SourceMap::node_component` | `cli_source_map_node_component` | Map |
| `map` | `SourceMap::written_style` | `cli_source_map_written_style` | Map |
| `map` | `SourceMap::component_use` | `cli_source_map_component_use` | Map |
| `map` | `SourceMap::region` | `cli_source_map_region` | Map |
| `map` | `SourceMap::button_migrations` | `cli_source_map_button_migrations` | Map |
| `map` | `SourceMap::resource_source` | `cli_source_map_resource_source` | Map |
| `map` | `SourceMap::declared` | `cli_source_map_declared` | Map |
| `map` | `SourceMap::bake_error` | `cli_source_map_bake_error` | Map |
| `map` | `SourceMap::component_costs` | `cli_source_map_component_costs` | Map |
| `map` | `SourceMap::json` | `cli_source_map_json` | Map |
| `map` | `SourceMap::declarations_json` | `cli_source_map_declarations_json` | Map |
| `map` | `DevelopmentLocation { path, range, position }` | `CliDevelopmentLocation` | Map |
| `map` | `ComponentLocations` | `CliComponentLocations` | Map |
| `map` | `ComponentLocations::get` | `cli_component_locations_get` | Map |
| `map` | `ComponentLocations::calls` | `cli_component_locations_calls` | Map |
| `map` | `ComponentLocations::enclosing` | `cli_component_locations_enclosing` | Map |
| `map` | `DevelopmentTable` | `CliDevelopmentTable` | Map |
| `map` | `DevelopmentTable::plan_digest` | `cli_development_table_plan_digest` | Map |
| `map` | `DevelopmentTable::get` | `cli_development_table_get` | Map |
| `map` | `DevelopmentTable::contract_revision` | `cli_development_table_contract_revision` | Map |
| `map` | `DevelopmentTable::node_locations` | `cli_development_table_node_locations` | Map |
| `map` | `DevelopmentTable::component_use` | `cli_development_table_component_use` | Map |
| `map` | `DevelopmentTable::nodes_at` | `cli_development_table_nodes_at` | Map |
| `map` | `SourceMap::development_table` | `cli_source_map_development_table` | Map |
| `map` | `SourceMap::development_table_with_uses` | `cli_source_map_development_table_with_uses` | Map |
| `map` | `SourceMap::verification_table` | `cli_source_map_verification_table` | Map |
| `map` | `SourceMap::captures_callers` | `cli_source_map_captures_callers` | Map |
| `map` | `SourceMap::component_use_count` | `cli_source_map_component_use_count` | Map |
| `map` | `SourceMap::caller_record_count` | `cli_source_map_caller_record_count` | Map |
| `map` | `SourceMap::component_locations` | `cli_source_map_component_locations` | Map |
| `map` | `SourceMap::read_development_table` | `cli_source_map_read_development_table` | Map |
| `omitted_sites` | `SourceMap::omitted_style_record_count` | `cli_source_map_omitted_style_record_count` | Map |
| `selection_sites` | `SourceMap::compile_path_capturing` | `cli_source_map_compile_path_capturing` | Map |
| `selection_sites` | `SourceMap::compile_path_source_capturing` | `cli_source_map_compile_path_source_capturing` | Map |
| `selection_sites` | `SourceMap::selection_keys` | `cli_source_map_selection_keys` | Map |
| `selection_sites` | `SourceMap::selection_table` | `cli_source_map_selection_table` | Map |
| `style_sites` | `SourceMap::style_rows` | `cli_source_map_style_rows` | Map |

## Digest experiment

The digest writer takes the original encoded plan and a caller buffer of
64 bytes. The label writer expects a 32-byte revision and 73 writable
bytes. Neither retains a pointer or touches a short destination. Snapshot
006 supplies SHA-256 and UTF-8 in vendor/base. The harness joins the
required helpers before this group's sources and stages bindings in scratch.

Measure 256 calls on the encoded hello plan per batch. Include owned
String construction and equality in every arm. Rotate the order of K,
equivalent sha2 with a hex table, shipping contract and an identical
Rust control over nine batches. Report paired ratios and the control
spread. Retain Rust unless the upper confidence bound is below one
on all primary workloads, including the integrated path.
