# Contract source locations

This is the interface plan. The table includes proposed entry points.
See coverage.csv and the boundaries below for the implemented subset.
NOTES.md maps the shared operations to their producer dependencies.
The compilation owns the source graph and lowering store. The map holds
leases on both through its last query. Publication owns the declarations
it copies. Development tables own the digest, revision and ordered
locations. Component locations own file and range indexes. Each call
owns its transient indexes and publishes into disjoint caller loans.
The caller releases the loans after consuming the result. An ordinary
writer failure publishes nothing. A trap discards the attempt.

## Ownership today

K owns the sorted XST index, revision selection, digest and seal,
caller and page walks, binding and part lists, lexical member ordering,
and map and selection JSON. It also owns the cost groups, repeated
code charges, coverage of the pool, style IDs, token walks and omitted
alias decisions. K consumes Forma grammar rows for style sites and
omissions. The map and selection adapters do not use serde. Each full
document is published only after a successful K write. See NOTES.md
for the shared record imports, generation handles and scratch loans.

The lead modules listed in support/lead.imports supply the published
records. K chooses command rewrites, snapshots and declaration requests,
checks the replacement source generation, filters graph publication,
batches diagnostics and advances mapped reads. It matches lowering
extents by coordinate and filters eligible design sources. The same
immutable table backs the style, omission and selection projections.

Rust still produces the compiled plan, graph and Sites leases. It
handles the original filesystem and driver operations, including path
relocation, manifest and event views, and supplies Plan rows, checked
Forma tuples, lower tag metadata and ordered extent columns. It mirrors returned
locations for borrowed references. Several public query projections
are tested only as K kernels. The public names below include reserved
driver-dependent entries. Do not substitute the entire map module.

The implementing K sources total 2,801 lines. Base snapshot 007 supplies
1,748 lines. Five unmodified Forma source files from the lead vendor
tree supply 1,590 lines. Neither vendored dependency counts as new CLI
code. The Rust and Python adapter includes instrumentation and joins,
and does not count toward covered lines.

## Reproduction

In the port environment set RUST_TREE to the pinned Exact3 tree and
provide LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR,
K_PIN and EXACT3_PIN. Include kmutate on PATH for the mutation stage.
Use ./check.sh to regenerate evidence.json. It compares stock and
adapted failures by test name and abort status. The assigned and
dependent tests must pass. Matching unrelated stock failures still
prevent a rung 3 claim. Allow scratch room
for a copy of the Rust tree and its isolated test target.

| Command | Scope |
|---|---|
| ./check.sh build | Build the native K library and bindings without Rust inputs. |
| ./check.sh replay | Test committed vectors and private cases on three K arms. |
| ./check.sh differential | Link stock Rust, compare captured vectors, build native and Wasm with Lean, run Wasm and the three arms, then check costs, isolated panics and peak RSS. |
| ./check.sh integration | Use the built library and run both Rust suites on stock and adapted trees. |
| ./check.sh corpus | Compare the two built libraries on every portable map input. Run after integration. |
| ./check.sh reach | Run original cases in isolation, require post-native witnesses and repeat with each binding skipped and with a stock result substituted after K runs. Run after corpus. |
| ./check.sh audit | Check sweep inputs, result hashes and equivalences. The cost and definition bundles each have a two-job sample of 40. Changes to a bundle invalidate its result. |
| ./check.sh bench | Record paired plan digest samples and Rust allocator byte requests. |

The generated differential checks one million cases with seed
69bb7c4195d8ef03. It compares plan digests, revision digests and labels,
public path acceptance via the stock table reader, table decoding and
lookups, the shared XST payload fields and generated Code spans
charged to the original hello map. The corpus additionally compares
both graph views, publication with and without a local reader, path
relocation on a clone, and supplied and disk capture modes. The
diagnostic test rejects a dropped row or changed ID after native
success independently of binding bypasses.
A second seed, 629abc912fa7d115, drives a million synthetic Plans
and a million acyclic node maps through the real Rust cost methods.
Both receive the same Sites columns and Plan types. The Rust methods
come from the pinned source at test time. K has no generator or Rust
dependency. The scale workload times each public cost call, including
result construction and destruction, with 17 alternating pairs on
1,000, 4,000 and 16,000 distinct names or spans. Keep the individual
samples and compare paired ratios. Memory samples use five fresh
processes per side and workload. No boundary in this group takes a
floating-point value.

Another million generated Forma inputs compare the exact printed
diagnostics and the accepted design columns with exact_forma. The
omission projection checks the source ID, rebased byte windows, flags
and coordinates for tokens and dials. Lowered Sites and theme name
decoding are still provided by Rust.

The archived directed suite is available as ./check.sh directed.
Historical samples and their original pins are in oracle/historical.json.
They are excluded from the new sweep counts. The new inputs and the eight
targeted outcomes are in oracle/cost-mutations.json. Its TSV records
both the initial outcome and the result after testing the survivors.

Table vectors use a dash for an empty sequence of matching node IDs.
All Cargo builds use locked offline dependencies. Staging checks the
eight-file assignment's three test files against their pinned copies.
The corpus check runs both libraries at the same absolute paths since
map JSON contains those paths. The stream digest in evidence.json is
specific to that checkout. Each comparison uses the actual framed bytes.
The raw build and test logs stay in scratch.

## Public interface

| Rust module | Rust item | K item | Owner |
|---|---|---|---|
| `component_costs` | `SourceMap::component_code_costs` | `cli_source_map_component_code_costs` | Map |
| `map` | `paint_row` | `cli_paint_row` | Map |
| `map` | `SourceMap` | `CliSourceMap` | Map |
| `map` | `PublicationDeclarations { text, replay, widget_sources }` | `CliPublicationDeclarations` | Map |
| `map` | `compile_path_mapped_with_omissions` | `cli_compile_path_mapped_with_omissions` | Map |
| `map` | `compile_path_mapped_with_omissions_and_warnings` | `cli_compile_path_mapped_with_omissions_and_warnings` | Map |
| `map` | `compile_path_mapped_inline` | `cli_loc_compile` | Map |
| `map` | `plan_digest` | `cli_plan_digest` | Map |
| `map` | `contract_revision` | `cli_contract_revision` | Map |
| `map` | `contract_revision_label` | `cli_contract_revision_label` | Map |
| `map` | `SourceMap::compiled_app_root` | `cli_source_map_compiled_app_root` | Map |
| `map` | `SourceMap::source_graph` | `cli_loc_graph` | Map |
| `map` | `SourceMap::publication_graph` | `cli_loc_graph` | Map |
| `map` | `SourceMap::publication_declarations` | `cli_loc_publication` | Map |
| `map` | `SourceMap::event_streams` | `cli_source_map_event_streams` | Map |
| `map` | `SourceMap::admitted_manifest` | `cli_source_map_admitted_manifest` | Map |
| `map` | `SourceMap::wrote_notfound` | `cli_source_map_wrote_notfound` | Map |
| `map` | `SourceMap::collection_source` | `cli_source_map_collection_source` | Map |
| `map` | `SourceMap::compiled_sources` | `cli_source_map_compiled_sources` | Map |
| `map` | `SourceMap::compiled_design` | `cli_loc_sources` | Map |
| `map` | `SourceMap::surface_signature` | `cli_source_map_surface_signature` | Map |
| `map` | `SourceMap::relocate_sources` | `cli_loc_relocate` | Map |
| `map` | `SourceMap::relocate_sources_through` | `cli_loc_relocate` | Map |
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
| `selection_sites` | `SourceMap::compile_path_capturing` | `cli_loc_compile` | Map |
| `selection_sites` | `SourceMap::compile_path_source_capturing` | `cli_loc_compile` | Map |
| `selection_sites` | `SourceMap::selection_keys` | `cli_source_map_selection_keys` | Map |
| `selection_sites` | `SourceMap::selection_table` | `cli_source_map_selection_table` | Map |
| `style_sites` | `SourceMap::style_rows` | `cli_source_map_style_rows` | Map |

## Digest experiment

The digest writer takes the original encoded plan and a caller buffer of
64 bytes. The label writer expects a 32-byte revision and 73 writable
bytes. Neither retains a pointer or touches a short destination. Snapshot
007 supplies SHA-256 and UTF-8 in vendor/base. The harness joins the
required helpers before this group's sources and stages bindings in scratch.

Measure 256 calls on the encoded hello plan per batch. Include owned
String construction and equality in every arm. Rotate the order of K,
equivalent sha2 with a hex table, shipping contract and an identical
Rust control over nine batches. Report paired ratios and the control
spread. Retain Rust unless the upper confidence bound is below one
on all primary workloads, including the integrated path.
