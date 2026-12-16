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

## What runs

* Stage `shared/shared.lsrk`, `shared/diagnostics.lsrk` and
  `shared/compile_call.lsrk` from the parent unchanged. Build
  `termination`, `collection`, `build_advice`, `lowered` and
  `placement` separately, then join their tests. These modules depend
  only on K. The original Rust tree supplies the oracle and suite.
* `./check.sh --differential` runs the oracle, Lean builds, all three
  native arms, the joined Wasm replay and the mutation audit.
  `./check.sh` adds the complete stock and adapter suites, recovery,
  generated comparisons and negative controls. Run `./check.sh bench`
  for the prepared termination workload. Check logs are under
  `$CARGO_TARGET_DIR/cli-analysis`. Each run rebuilds evidence for
  the selected gates. A successful comparison can include stock test
  failures. See the names and Cargo exit codes in evidence.json.
* The installed adapter changes only the four modules in a scratch
  tree. It links the emitted Rust bindings as a private library to
  preserve Contract's unsafe-code restriction. It keeps in-module
  assertions and compares integration test and dependent sources
  byte for byte. Tests retain their Rust inputs. The trace identifies
  calls by test name. Child cases get a separate process and log.
  A trace establishes reach, not equality of hidden producer state.

## Boundaries

| K file | Owns | Still supplied by Rust |
|---|---|---|
| termination | Validates site columns and aggregates list and render work. Publishes eight CliTermination cells | Check, coverage, source and warning objects, manifest walk and entry strings |
| placement | Chooses capture and retry, checks encoded plan equality, classifies IDs and merges a private suffix | Map lookup, encoded bytes, applied moves and refusal messages |
| collection | Chooses publication parameters, requests the directory only on a collection, builds the private row store, writes the missing-collection diagnostic | Context, compile and filesystem completions, payload leases, Rust enum and diagnostic materialization |
| build_advice | Selects independent passes and ranks the warning IDs through the lead's sorter | Surface declarations and standalone lookup bodies, clock and terminal producers, load and warning rank |
| lowered | Chooses path and manifest policy, typing mode, assertion and lowering calls, view order, route and envelope branches | Actual graph, check, AST rewrites, retention state, error handling, plan assembly, encoding, map and admission providers |

The public table describes the intended interface. Some operations
produce only the first request. A scalar resume call is synchronous
within its parent attempt. The parent holds the request and all live
IDs. The current join does not implement a persistent graph owner.
The termination flags mark unknown steps, unknown instances, region
and Each in bits zero through three. For collection, the bridge expands
the two four-word headers to u64 slots, then five payload cells. The
returned status determines which slots may be read.

## Scaffolding

The Rust oracle, comparison and benchmark files contain 507 lines.
The adapter has 411 Rust lines and 161 Python lines, including its
observer and installer. Generated bindings and test roots are scratch
artifacts. No harness or bridge lines count toward production coverage.
