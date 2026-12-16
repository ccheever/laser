# Contract analysis

Experimental K group for [the CLI join](../PLAN.md). The table fixes names and
ownership. [Coverage](coverage.csv) records what has actually landed. Use
`./check.sh` in the lane environment, or set RUST_TREE, CARGO_TARGET_DIR,
LASER_CACHE_DIR, LASER and LASER_LEAN_CHECK as in PORTING.md.

## Public interface

The corresponding shared types come from [the frozen schema](../shared.lsrk).

| Module | Rust | K | Owner |
|---|---|---|---|
| `build_advice` | `Advised { compiled, surfaces, clocks }` | `CliAdvised` | Lowering |
| `build_advice` | `compile_path_advised` | `cli_compile_path_advised` | Lowering |
| `build_advice` | `compile_path_for_build` | `cli_compile_path_for_build` | Lowering |
| `build_advice` | `surface_findings` | `cli_surface_findings` | Lowering |
| `build_advice` | `resource_clock_warnings` | `cli_resource_clock_warnings` | Lowering |
| `collection` | `CompiledCollection { envelope, plan, map, directory }` | `CliCompiledCollection` | Lowering |
| `collection` | `PortCompiled { Ordinary, Collection }` | `CliPortCompiled` | Lowering |
| `collection` | `compile_path_ported` | `cli_compile_path_ported` | Lowering |
| `collection` | `compile_path_ported_for_target` | `cli_compile_path_ported_for_target` | Lowering |
| `collection` | `PortCompiled::captured` | `cli_port_compiled_captured` | Lowering |
| `collection` | `compile_path_collection_mapped` | `cli_compile_path_collection_mapped` | Lowering |
| `termination` | `Termination { coverage, list_sites, list_loops, render_loops, max_list_steps, max_render_rows, declared_maxima, warnings }` | `CliTermination` | Lowering |
| `termination` | `AppTermination { entries, refused }` | `CliAppTermination` | Lowering |
| `termination` | `EntryTermination { kind, name, source, report }` | `CliEntryTermination` | Lowering |
| `termination` | `check_app_termination` | `cli_check_app_termination` | Lowering |
| `termination` | `check_app_termination_omitting_bindings` | `cli_check_app_termination_omitting_bindings` | Lowering |
| `termination` | `check_app_termination_without_entry_maps` | `cli_check_app_termination_without_entry_maps` | Lowering |
| `termination` | `check_termination` | `cli_check_termination` | Lowering |

## Internal interface

| Rust | K | Owner |
|---|---|---|
| CheckedDiagnostics (holes, texts) | CliCheckedDiagnostics | Checker owns hole facts and graph retains source leases |
| compile_path_warned, compile_path_warned_in, compile_path_warned_inline, compile_path_warned_with_holes_in | cli_compile_path_warned_in with path mode | Session lends context. Analysis selects tier, snapshots, warnings and check mode |
| compile_publication, compile_publication_in | cli_compile_publication_in | Analysis chooses boundary, stream policy and target. Graph loads |
| compile_loaded, compile_loaded_lowered | cli_compile_loaded | Analysis sequences manifest, views, surface, strings, lowering, admission and map |
| compile_file_once, compile_file_inline, compile_file_lowered | cli_compile_file_lowered | Analysis orders passes, handles retention and publishes the result |
| ordinary | cli_analysis_ordinary | Analysis restricts projection to an admitted result |
| collection::ported_in, collection::compile_in | cli_collection_begin | Analysis owns the pending publication, directory resolution and result tag |
| build_advice::compile_in | cli_advice_begin | Analysis keeps admission separate from compilation, surface and clock findings |
| termination::compile_file_warned | cli_compile_file_warned | Analysis owns the retry and warning suffix |

State lasts one attempt. The caller lends initialized storage, pins referenced
objects through the last read and releases scratch even on refusal. The graph
owns files and path identity. Types and expansion belong to the checker,
bounds and lower products to contract-lower. The driver takes the plan,
optional map and ordered findings on publication. A refused attempt cannot
publish a plan. Preserve independent diagnostics and completed charges.

## Summary slice

`cli_termination_summary` borrows four columns. Bit 0 marks unknown steps,
bit 1 unknown instances, bit 2 a region and bit 3 Each. The reducer writes
all eight CliTermination cells in schema order only after validation.
The incoming coverage and warning IDs remain owned by the report store.
Rust still computes Check, resolves paths and warning locations, and
builds the report object. The first harness has 258 Rust lines including
benchmark and edge scaffolding. The adapter is pending.
