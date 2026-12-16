# Contract driver

The table describes the interface at the join. [Coverage](coverage.csv)
records which parts execute today. Re-exports refer to the defining
module in the [crate table](../README.md). Use the [group order](../PLAN.md).
The driver borrows a session context and immutable source leases. The
graph owns loaded files. Analysis holds its scratch until returning a
plan and optional map together, or a refusal that may contain no diagnostics. The driver
selects the first error or the full list, retaining warnings independently.
Only published roots outlive an attempt. The caller releases them.
Bake owns the live session. The driver decides which initial values and
arguments the builder may commit. Publication owns disk replacements.

Property checks borrow the loaded file and expansion. The driver chooses
the expansion, inherited steps and standalone root, and publishes selected
row IDs before releasing its scratch. Test compilation owns its warning
order and refusal selection. File operations and other groups' passes are
synchronous completions. No call-local view survives a request.

| Rust module | Public Rust item | K counterpart | Owner |
|---|---|---|---|
| `lib` | `cache::CacheStats` | `same as cache entries` | Defining module |
| `lib` | `session::CompileSession` | `same as session entries` | Defining module |
| `lib` | `build_advice::{ compile_path_advised, compile_path_for_build, resource_clock_warnings, surface_findings, Advised, }` | `same as build_advice entries` | Defining module |
| `lib` | `collection::{ compile_path_collection_mapped, compile_path_ported, compile_path_ported_for_target, CompiledCollection, PortCompiled, }` | `same as collection entries` | Defining module |
| `lib` | `mod agent_manifest` | `agent_manifest entries below` | Per entry |
| `lib` | `mod edits` | `edits entries below` | Per entry |
| `lib` | `mod workspace_policy` | `workspace_policy entries below` | Per entry |
| `lib` | `edits::{ check_and_fix_path, check_path, check_path_source, check_path_source_with_policy, CheckDiagnostic, CheckReport, DiagnosticFix, FileReplacement, FixApplicability, TextReplacement, }` | `same as edits entries` | Defining module |
| `lib` | `workspace_policy::WorkspacePolicy` | `same as workspace_policy entries` | Defining module |
| `lib` | `formatting::format_source_at` | `same as formatting entries` | Defining module |
| `lib` | `mod testing` | `testing entries below` | Per entry |
| `lib` | `excerpt::{ cap_diagnostics, excerpt }` | `same as excerpt entries` | Defining module |
| `lib` | `mod faces` | `faces entries below` | Per entry |
| `lib` | `mod functions` | `functions entries below` | Per entry |
| `lib` | `mod gallery` | `gallery entries below` | Per entry |
| `lib` | `grants::kept_names as kept_secret_names` | `cli_kept_names` | Defining module |
| `lib` | `mod lean` | `lean entries below` | Per entry |
| `lib` | `migrate_styles::migrate_source` | `same as migrate_styles entries` | Defining module |
| `lib` | `preflight::{ preflight, PreflightDiagnostic }` | `same as preflight entries` | Defining module |
| `lib` | `mod previews` | `previews entries below` | Per entry |
| `lib` | `previews::{ previews_path_json, verify_previews_path_json }` | `same as previews entries` | Defining module |
| `lib` | `mod native` | `native entries below` | Per entry |
| `lib` | `mod picker` | `picker entries below` | Per entry |
| `lib` | `mod resolved_use` | `resolved_use entries below` | Per entry |
| `lib` | `mod root` | `root entries below` | Per entry |
| `lib` | `retained::{ check_path_reusing, retention_build, Check, Kept, Retained, Stop }` | `same as retained entries` | Defining module |
| `lib` | `publication::{ publish_plan, publish_plan_output }` | `same as publication entries` | Defining module |
| `lib` | `surface::SURFACE_ARGUMENTS_FILE` | `same as surface entries` | Defining module |
| `lib` | `contract_analyze::SuggestionCheck` | `borrow SuggestionCheck from contract_analyze` | Defining module |
| `lib` | `properties::{ check_properties_path, check_suggestions_path, load_program, load_program_for_verification, properties, standalone_root, tests, }` | `same as properties entries` | Defining module |
| `lib` | `termination::{ check_app_termination, check_app_termination_omitting_bindings, check_app_termination_without_entry_maps, check_termination, AppTermination, EntryTermination, Termination, }` | `same as termination entries` | Defining module |
| `lib` | `watch::compile_watch` | `same as watch entries` | Defining module |
| `lib` | `tests_json::{ authored_json, tests_json }` | `same as tests_json entries` | Defining module |
| `lib` | `mod forma_levels` | `forma_levels entries below` | Per entry |
| `lib` | `mod forma_params` | `forma_params entries below` | Per entry |
| `lib` | `mod forma_uses` | `forma_uses entries below` | Per entry |
| `lib` | `mod snapshot` | `snapshot entries below` | Per entry |
| `lib` | `mod terminal` | `terminal entries below` | Per entry |
| `lib` | `mod watch` | `watch entries below` | Per entry |
| `lib` | `contract_lower::vocab::collection_edge_refusal` | `borrow collection_edge_refusal from contract_lower` | Defining module |
| `lib` | `contract_lower::ComponentTier` | `borrow ComponentTier from contract_lower` | Defining module |
| `lib` | `contract_types::strings::Strings` | `borrow Strings from contract_types` | Defining module |
| `lib` | `exact_data_seam::DataSource` | `borrow DataSource from exact_data_seam` | Defining module |
| `lib` | `manifest::{ web_auth, Activity, AuthManifest, CapturedManifest, Configuration, EventStream, Manifest, Parameter, WebAuth, Widget, WEB_FIX, WEB_PATHS, }` | `same as manifest entries` | Defining module |
| `lib` | `map::{ compile_path_mapped_inline, compile_path_mapped_with_omissions, compile_path_mapped_with_omissions_and_warnings, contract_revision, contract_revision_label, paint_row, plan_digest, ComponentLocations, DevelopmentLocation, DevelopmentTable, SourceMap, }` | `same as map entries` | Defining module |
| `lib` | `module_rust::module_rust` | `same as module_rust entries` | Defining module |
| `lib` | `resolve::Origin` | `same as resolve entries` | Defining module |
| `lib` | `rust::{ compile_path_for_rust, rust, rust_json, rust_with_options, RustOptions, ValueCrate, }` | `same as rust entries` | Defining module |
| `lib` | `sources::{ code_beside, design_path, GraphBase, Package, Source, SourceGraph }` | `same as sources entries` | Defining module |
| `lib` | `symbols::{ editor_symbols_json, symbols_json, PartialSymbols }` | `same as symbols entries` | Defining module |
| `lib` | `typescript::{ design_exports, typescript, typescript_exporting }` | `same as typescript entries` | Defining module |
| `lib` | `vnext::{ previews_json, why_json, why_path_json }` | `same as vnext entries` | Defining module |
| `lib` | `strings_tables` | `cli_strings_tables` | Compilation |
| `lib` | `bake::BakeRunError` | `same as bake entries` | Defining module |
| `lib` | `BakeError { Runner, Lint }` | `CliBakeError` | Compilation |
| `lib` | `std::fmt::Display for BakeError` | `cli_bake_error_fmt_display` | Compilation |
| `lib` | `std::error::Error for BakeError` | `cli_bake_error_error_error` | Compilation |
| `lib` | `From<BakeRunError> for BakeError` | `cli_bake_error_from_bake_run_error` | Compilation |
| `lib` | `LINT_VIEWPORT` | `CLI_LINT_VIEWPORT` | Read-only |
| `lib` | `RelatedLocation { span, file, note }` | `CliRelatedLocation` | Compilation |
| `lib` | `CompileError { pass, id, message, span, file, related }` | `CliCompileError` | Compilation |
| `lib` | `CompileError::warning` | `cli_compile_error_warning` | Compilation |
| `lib` | `CompileError::is_warning` | `cli_compile_error_is_warning` | Compilation |
| `lib` | `CompileError::to_json` | `cli_compile_error_to_json` | Compilation |
| `lib` | `format_compile_errors` | `cli_format_compile_errors` | Compilation |
| `lib` | `std::fmt::Display for CompileError` | `cli_compile_error_fmt_display` | Compilation |
| `lib` | `std::error::Error for CompileError` | `cli_compile_error_error_error` | Compilation |
| `lib` | `From<contract_analyze::AnalyzeError> for CompileError` | `cli_compile_error_from_contract_analyze_analyze_error` | Compilation |
| `lib` | `compile` | `cli_compile` | Compilation |
| `lib` | `compile_at_tier` | `cli_compile_at_tier` | Compilation |
| `lib` | `compile_inline` | `cli_compile_inline` | Compilation |
| `lib` | `compile_warned` | `cli_compile_warned` | Compilation |
| `lib` | `compile_terminal` | `cli_compile_terminal` | Compilation |
| `lib` | `compile_path` | `cli_compile_path` | Compilation |
| `lib` | `compile_path_mapped` | `cli_compile_path_mapped` | Compilation |
| `lib` | `compile_path_for_verification` | `cli_compile_path_for_verification` | Compilation |
| `lib` | `edit_design_token_for_verification` | `cli_edit_design_token_for_verification` | Compilation |
| `lib` | `compile_path_source` | `cli_compile_path_source` | Compilation |
| `lib` | `MAX_DIAGNOSTICS` | `CLI_MAX_DIAGNOSTICS` | Read-only |
| `lib` | `compile_path_all` | `cli_compile_path_all` | Compilation |
| `lib` | `compile_path_all_inline` | `cli_compile_path_all_inline` | Compilation |
| `lib` | `compile_path_source_all` | `cli_compile_path_source_all` | Compilation |
| `lib` | `compile_path_source_mapped` | `cli_compile_path_source_mapped` | Compilation |
| `lib` | `source_graph` | `cli_source_graph` | Compilation |
| `lib` | `source_graph_base` | `cli_source_graph_base` | Compilation |
| `lib` | `unreached` | `cli_unreached` | Compilation |
| `lib` | `WrittenUses` | `CliWrittenUses tuple` | Compilation |
| `lib` | `fix_uses` | `cli_fix_uses` | Compilation |
| `lib` | `rerun_if_changed` | `cli_rerun_if_changed` | Compilation |
| `lib` | `SurfaceFindings { findings, newer }` | `CliSurfaceFindings` | Compilation |
| `lib` | `compile_path_terminal` | `cli_compile_path_terminal` | Compilation |
| `lib` | `shortcut_findings` | `cli_shortcut_findings` | Compilation |
| `lib` | `compile_path_all_unchecked` | `cli_compile_path_all_unchecked` | Compilation |
| `lib` | `Warned` | `CliWarned tuple` | Compilation |
| `lib` | `compile_path_all_warned` | `cli_compile_path_all_warned` | Compilation |
| `lib` | `compile_path_all_with_warnings` | `cli_compile_path_all_with_warnings` | Compilation |
| `lib` | `compile_path_all_with_warnings_inline` | `cli_compile_path_all_with_warnings_inline` | Compilation |
| `lib` | `compile_web_source` | `cli_compile_web_source` | Compilation |
| `lib` | `compile_web_source_captured` | `cli_compile_web_source_captured` | Compilation |
| `lib` | `warning_rank` | `cli_warning_rank` | Compilation |
| `lib` | `web_only` | `cli_web_only` | Compilation |
| `lib` | `information` | `cli_information` | Compilation |
| `lib` | `web_only_said` | `cli_web_only_said` | Compilation |
| `lib` | `web_only_line` | `cli_web_only_line` | Compilation |
| `lib` | `From<CompileError> for Vec<CompileError>` | `cli_vec_from_compile_error` | Compilation |
| `lib` | `bake` | `cli_bake` | Compilation |
| `lib` | `bake_with_warnings` | `cli_bake_with_warnings` | Compilation |
| `lib` | `check` | `cli_check` | Compilation |
| `lib` | `module_targets::{ admit_saved_web_plan, module_plan_map, package_admission_path, reached_module_slices, saved_package_admission, web_package_bindings, MODULE_TARGETS, }` | `same as module_targets entries` | Defining module |
| `lib` | `check_plan_target` | `cli_check_plan_target` | Compilation |
| `properties` | `properties` | `cli_properties` | Compilation |
| `properties` | `check_properties_path` | `cli_check_properties_path` | Compilation |
| `properties` | `check_suggestions_path` | `cli_check_suggestions_path` | Compilation |
| `properties` | `load_program` | `cli_load_program` | Compilation |
| `properties` | `load_program_for_verification` | `cli_load_program_for_verification` | Compilation |
| `properties` | `tests` | `cli_tests_batch` and single-test `cli_tests` | Compilation |
| `properties` | `standalone_root` | `cli_standalone_root` | Compilation |
| `testing` | `crate::bake::layout::{ compute_layout, compute_layout_with_text, Frame }` | `same as crate entries` | Defining module |
| `testing` | `compile_snapshot` | `cli_compile_snapshot` | Compilation |
| `testing` | `compile_snapshot_at` | `cli_compile_snapshot_at` | Compilation |
| `lib` | `From<contract_syntax::SyntaxError> for CompileError` | `cli_compile_error_from_contract_syntax_syntax_error` | Compilation |
| `lib` | `From<contract_types::TypeError> for CompileError` | `cli_compile_error_from_contract_types_type_error` | Compilation |
| `lib` | `From<contract_lower::LowerError> for CompileError` | `cli_compile_error_from_contract_lower_lower_error` | Compilation |

## Measurement plan

Compare optimized Rust and native K on the same mixed diagnostic strings,
with alternating paired runs, checking output bytes. Report raw elapsed
times and peak process memory. Include boundary and allocation costs.
This is a baseline for the diagnostic operation only.

## Implemented slices

The interface table is a plan. Only the paths in coverage.csv have K
implementations here. The driver owns the following decisions.

* Compile dispatch covers text passes, path and supplied text, map and
  verification mode, inline compilation, first or all refusals and stable
  warning order. K reconstructs path progress from the latest producer
  completion. It ranks the packed ID and message in one call and sorts
  CliRankedWarning rows for both path and web publication. Profiles
  also cover tier, warned and terminal text.
  A stopped result can be empty. The shared protocol extension is in
  NOTES.md. The web account selector precedes module admission.
* K writes display rows from raw path bytes, spans and UTF-8 messages.
  It emits related locations and the import refusal, ranks warnings and
  collapses repeated web-only warnings. Display rows and launch steps
  use exclusive byte ends. Each call releases its own scratch. Short
  writers return -1 and the unpublished prefix is discarded.
* K checks the six resource fact families in first-frame order. MIDI and
  activities use the bake group's nested checks. K parses journal trap
  sites, selects eligible initial values and recognizes the unavailable
  source exception. The three-round import repair rule and optional
  consulted input classification are in profiles.lsrk.
* The properties and testing entries use the five-word completion history
  in sequence.lsrk. They select graph and expansion passes, standalone
  diagnostics, inherited launches, historical reads and first failure.
  One CliDriverStep arena holds the file and all of its tests. K returns
  a vector of step IDs with one exclusive end per test. On a failed
  canonicalization it validates the original completion before falling
  back. Snapshot calls borrow each producer batch and use the shared
  CliCompileError arena to select and retag warnings. A trailing index
  identifies the first refusal or the absent ID.

The adapter still owns conversion to foreign types and retention of
foreign lists and objects. Session overlays, syntax parsing, analysis,
lowering, maps, graph and file effects, manifest and edit producers,
JSON diagnostics, runner boot, lint and plan publication remain Rust.
See REPORT.md for the resulting gaps by source and test file.

## Running

Set RUST_TREE to the pinned workspace and use the environment from
PORTING.md. Run ./check.sh to build, regenerate and compare vectors,
replay all three test arms and Wasm, check mutation records, and run the
unmodified contract and exact-agent-mcp tests twice. A passing comparison
requires the same named failures and target failures in both runs. See
the raw suite exits in evidence.json before interpreting that result.
Run ./check.sh replay for the differential portion only or ./check.sh
bench for the optimized paired workload. During development,
./check.sh focus properties selects one module's K tests and runs
1,000 generated cases. It leaves the full evidence file intact.

Build outputs stay under CARGO_TARGET_DIR. oracle/stage.py joins the
shared compile protocol with the bake readers, selected plan definitions
and the driver files in order. Shared records and diagnostics are imported
unchanged. The joined arena sorter is private on the Wasm boundary.
The lower foundation and syntax launch files use their own staged
imports. Base files are checked against the latest published snapshot.
The harness uses Cargo offline and locked. All edits to Rust for the
comparison occur on an indexed scratch copy. The source tests stay intact.

The default check runs the ignored Duo Lab profile separately for each
build. In a test-only copy it perturbs each imported return and requires
an observable mismatch or a failing probe. For each changed entry it
also links a binary that selects the original Rust body from the pin.
The adapted entry must detect the scoped K fault. Restoring the Rust
body must remove that effect and reproduce the stock answer. An
execution flag confirms the restored body ran. The manifest in
oracle/adapter/required.txt prevents a removed call or entry from
silently shrinking the controls. A panic in an injected-fault run
demonstrates consumption only. All ordinary probes must match stock.

The 1,886 lines of harness directly under oracle include 819 lines of
Rust. The 1,312 lines under oracle/adapter include 839 lines of Rust
and 75 required names. Both totals include test code. They exclude
generated bindings, vendor code, borrowed bake packing helpers, the
lead's integration harness and the 60 vector rows. None is port credit.
The files under repro are isolated dependency probes outside the build.
