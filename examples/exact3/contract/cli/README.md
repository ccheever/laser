# Contract compiler CLI in Laser K

This experimental port targets Exact3 fa6a2bcc. Shipping Rust remains
the reference. Each group has its own coverage.csv with one row per assigned file.
The root check compares every table against the pinned tree. A whole
table can count physical lines or include each final empty line. The
crate totals include that line, matching the assignment. The evidence
lists any tables using physical line counts. [PLAN](PLAN.md) defines ownership, lifetimes,
failure and the group interfaces. See [GROUPS](GROUPS.tsv) for writers.

The lead tracks [CLI seams](SEAMS.tsv) and [external needs](NEEDS.md).
See [stable K exports](EXPORTS.md) for signatures and
[group notes](LEAD-NOTES.md) for integration points.
The root starts with `./check.sh --shared`, which joins all shared K
modules and their clients and executes each test natively and on Wasm.

Run `python3 -B oracle/seams.py` in the same lane environment to
check the index against the pinned source paths, lengths, order and
published API list. Its totals separate overlapping CLI assignments
from the web and terminal host rows. The [web consumer](EXPORTS.md#web-source-locations-symbols-and-checker-facts)
uses typed source locations, definitions and resolved references.
The [terminal consumer](EXPORTS.md#terminal-contract-result-for-hosttui-stub)
receives a typed plan view and its encoded payload or the ordered
diagnostics of a failed stage. These interfaces are available to
consumers independently of a complete compiler port.

## Current implementation

All 48 groups have their own check and coverage ledger. The lead
maintains [paths](paths/README.md) and the ten test groups from
corpus_cases through diag_cases. Independent lanes maintain
[command](command/README.md), the [Forma server](forma_server/README.md),
[Forma watch](forma_watch/README.md) and the other open groups.
The published [assignment](GROUPS.tsv) and [lead notes](LEAD-NOTES.md)
identify the handoffs. Run a group's check in its own directory, for
example `cd forma_server && ./check.sh`.

The combined driver exercises shared interfaces, paths, render,
[agent](agent/README.md) and [grants](grants/README.md). These include
SDK discovery, tool faces, manifests, diagnostics, workspace budgets,
directory walks and import resolution. The integrated render adapter
covers only the excerpt and diff APIs described below. Consult
[LEAD-NOTES.md](LEAD-NOTES.md) for the combined run and the separate
crate and dependent results.

The 149 public record declarations in [shared.lsrk](shared.lsrk)
are interface commitments. They do not establish coverage. The K build
uses only committed K sources, including [base snapshot 007](vendor/base/).
The full CLI still requires Rust, its dependencies and a Unix host.

| K entry | Input and state | Result |
|---|---|---|
| [cli_excerpt](render/excerpt.lsrk) | File presence, one-based line, byte columns, phase, source bytes, writable bytes. The immutable request retains the same file and span across calls. | K returns 0 for absent text, selects the read and renders the chosen line. Phase 0 starts. Reply -4 requests one overlay lookup. Resume at 2 with overlay bytes or 1 for a miss. Reply -5 requests a disk read. Resume at 3 with bytes or 4 for failure. |
| [cli_quoted](render/excerpt.lsrk) | A single UTF-8 line and its coordinates. K owns trimming, column translation, clipping, tabs, gutter and carets. | Byte length. A 1,024-byte destination suffices for the 140-scalar window. |
| [cli_cap_diagnostics](render/cap.lsrk) | Byte loan plus nine u32 words per diagnostic. ID, file and message occupy half-open pairs, with source ID, line and column before message. Two maximum words mean no file. Paths are raw Unix bytes. | K validates, probes the scratch table and returns a count of retained indices in original order. Lend at least one slot and one output index per input for guaranteed room. |
| [cli_unified](render/diff.lsrk) | UTF-8 path and before/after texts, writable u32 and byte loans and two u64 counts. K owns line offsets, anchor chains, changes, context and newline markers. | Byte length. On -1 retry first with the required word count, then with the output byte count. Both counts are in the two-word response. |

Input slices are immutable. The caller supplies initialized, disjoint
backing, keeps scratch private and releases it after copying successful
output. K selects the storage layout and publishes only the returned
prefix. On -1 grow storage. On -2 discard malformed input. On -3 a
diff size exceeds the u32 slice limit. Discard all work after a trap.
There is no asynchronous cancellation in either source API.

The [adapter](oracle/adapter) supplies physical storage, performs the
requested lookup and read, and converts K bytes and indices to Rust
strings and the original errors. It replaces both implementations in a
scratch copy and preserves their inline Rust test modules byte for byte.
The formatter, stdin processing, compilation, file publication, and
the remaining APIs in the table are still Rust. Two passing test files
cannot yet earn full input replay for those paths.

## Running

Set `LASER`, `LASER_LEAN_CHECK`, `CARGO_TARGET_DIR`, `LASER_CACHE_DIR`
and `RUST_TREE` to the compiler, checker, disposable build and cache
directories and pinned Exact3 tree. Use Linux with the pinned Rust
toolchain, offline Cargo cache, Git, Python 3, Node, Clang, ar and
`kmutate` on PATH. With KPORT set, the driver reads its exact3-pin and
compiler-pin files at runtime. Otherwise use `EXACT3_PIN` and `LASER_PIN`
for archive checkouts or use binaries built in the respective Git trees.
In the lane, source its lane-env.sh first. From this directory run
the following sequentially.

```bash
./check.sh
./check.sh bench
```

The first command rebuilds the Rust oracle, compares its output to
[vectors.tsv](oracle/vectors.tsv), verifies the K modules with Lean,
runs all three test arms, a native sweep, Wasm, 62 targeted mutations,
40 more sampled mutations per implementation file with kmutate, and
the original and adapted Rust suites. It records both pins, counts,
commands and failures in [render/evidence.json](render/evidence.json).
The root [evidence.json](evidence.json) indexes group checks and their exits.
The runner also saves the shared build, four lead groups and combined
Cargo result to `lead-evidence.json` before starting independent checks.
Run `./check.sh --lead` to repeat just that stage. Pending groups are
listed explicitly. This stage never awards crate-wide integration credit.
Render, paths, agent and grants share a single integration build.
The root stages each of these four libraries and its Rust comparisons.
Each driver waits at the audit boundary for the root to schedule its
remaining checks. The combined suite runs as soon as the four libraries
are ready, and the mutation runs use isolated copies. CARGO_BUILD_JOBS
of 1 or 2 allows up to two active drivers, including the suite. Other
groups run serially. Missing or stale evidence, mismatched pins and a
failure in any stage all fail the root check. Standalone group checks
run the same stages without pausing.
A failure in an independent group still fails the root check. It leaves
the shared integration runnable so the report retains both results. Each sampled
mutation uses the same three-arm vector check in an isolated copy.
[Survivors](mutation-survivors.tsv) require an equivalence explanation.
An unexpected survivor fails the command. The native driver also
tests five early returns injected only into scratch adapter copies.
The unmodified adapter control must match Rust and each early return
must produce the corresponding mismatch. Cargo artifact paths come
from its JSON build messages. The original
suite has failures, so expect a nonzero exit. The second command
prints nine paired samples for the 604-byte quoted line. Run it even
after a failed integration. Logs stay under
`$CARGO_TARGET_DIR/contract-check`, called `$WORK` in the evidence.
`$CLI` denotes this directory. The gallery checks treat a path containing
`target` as a cache. Set Cargo's target directory so its parent is outside
`target` and `node_modules`. The harness keeps integration fixtures in
a sibling `contract-fixtures` directory. It overwrites its own scratch
copy and leaves the reference tree intact.

A clean scratch directory runs every mutation. Following the compiler
update 6 guidance, later checks may reuse a complete kmutate table
from the same scratch directory. The cache key covers the actual K
source, generated replay, vector transcripts, command and kmutate
executable. The original import closure is recorded separately. A
dependency-only refresh keeps the sample and identifies both closure
hashes in the evidence. The check verifies the raw table and log hashes,
compares each surviving edit with the current ledger and records the
original compiler pin in audit_pin. Set CLI_FRESH_MUTATIONS=1 for a
fresh sweep. Builds, generated inputs, bypass probes and integration
always run on the active compiler.

For a native K-only build, stage shared.lsrk, render/*.lsrk and
vendor/base/{fields,number,text}.lsrk as siblings. Run
`"$LASER" build diff.lsrk --release --lean --static-lib libdiff.a`
there and repeat for cap and excerpt. The Wasm driver joins shared,
fields, text, number, excerpt, cap and diff in that order.

The table counts source lines under each oracle directory. The Adapter
column counts files in adapter subdirectories. No harness or
adapter lines count as ported code.

| Directory | Oracle | Adapter |
|---|---:|---:|
| Root and render | 2,020 | 231 |
| Shared | 820 | 0 |
| paths | 5,205 | 1,890 |
| agent | 3,081 | 800 |
| grants | 3,591 | 555 |
| modules | 2,633 | 866 |
| assertions | 4,049 | 1,144 |
| bake | 4,521 | 2,038 |
| profiles | 2,999 | 585 |
| projection | 2,786 | 1,477 |
| emit | 4,031 | 1,077 |
| proof | 1,557 | 1,385 |
| vocabulary | 3,359 | 544 |
| publish | 2,554 | 2,550 |
| session | 4,728 | 1,266 |
| locations | 3,998 | 1,849 |
| forma_edit | 3,136 | 1,215 |
| forma_emit | 2,939 | 776 |
| manifest | 3,305 | 1,137 |
| packages | 2,815 | 783 |
| targets | 2,030 | 1,229 |
| native | 1,575 | 175 |
| imports | 2,012 | 675 |
| graph | 2,462 | 397 |
| analysis | 1,764 | 927 |
| driver | 1,886 | 1,237 |
| snapshot | 2,103 | 712 |
| edits | 2,352 | 1,054 |
| symbols | 1,794 | 680 |
| gallery | 2,323 | 686 |
| forma_params | 2,846 | 1,087 |
| forma_view | 2,172 | 831 |
| forma_watch | 2,174 | 393 |
| forma_server | 2,664 | 576 |
| command | 1,895 | 526 |
| preflight_cases | 1,304 | 101 |
| component_cases | 1,229 | 194 |
| runtime_cases | 1,397 | 416 |
| vnext_cases | 1,831 | 58 |
| diag_cases | 493 | 0 |
| warning_cases | 322 | 0 |
| style_cases | 327 | 0 |
| layout_cases | 209 | 0 |
| media_cases | 491 | 0 |
| route_cases | 259 | 0 |
| list_cases | 370 | 0 |
| control_cases | 372 | 0 |
| motion_cases | 250 | 0 |
| corpus_cases | 7,586 | 0 |

These counts exclude launch scripts, vectors, vendored sources and
generated bindings. The unchanged schema dependency adapter adds 908 lines of scaffolding. See
[research.md](research.md) for limitations, timing and allocation counts.

## Interface

The table covers explicit public declarations in library and executable
modules, including declarations inside private modules. A path is
relative to src. Names designate the planned K interface. Public fields
keep their names in [shared.lsrk](shared.lsrk) with reserved names
suffixed by _id and inline spelled inline_bit. Tuple fields use arg0
onward. Sum cases are tagged in the indicated order, with field order
and payload types recorded alongside the declaration. Type aliases
describe the ordered tuple. Reexports use the original entry and borrow
the original owner's state. Trait conversions and standard derives on
returned Rust views belong to the ABI adapter. K builds the actual
values, diagnostics and display text. A row here grants no coverage.

The owner in each row controls publication and release. A method
borrows its receiver from that owner until return. A session, map,
retention or server result transfers a lease to its caller. The caller
releases each such result through its owner. All other returned values
are copied before scratch is reset. Constants are immutable. Test
generators and adapters are excluded from coverage.

| Rust module | Public item or reexport | K counterpart | Owner |
|---|---|---|---|
| `agent_manifest` | `AgentManifest { schema_version, app_id, manifest_digest, routes, query_params, shapes, tools }` | `CliAgentManifest` | Manifest projection |
| `agent_manifest` | `RouteEntry { name, pattern, url_template, path_params, parent, tab, render, activate }` | `CliRouteEntry` | Manifest projection |
| `agent_manifest` | `ShapeEntry { name, schema }` | `CliShapeEntry` | Manifest projection |
| `agent_manifest` | `ToolAnnotations { read_only_hint, consequential_hint, untrusted_content_hint }` | `CliToolAnnotations` | Manifest projection |
| `agent_manifest` | `ToolEntry { name, title, description, consequence, additive, idempotent, closed, has_available_guard, has_fails_guard, input_schema, parameter_entities, output_schema, annotations, doors, face_digest }` | `CliToolEntry` | Manifest projection |
| `agent_manifest` | `RouteEntry::to_json` | `cli_to_json` mode 6 | Manifest projection |
| `agent_manifest` | `ShapeEntry::to_json` | `cli_to_json` mode 7 | Manifest projection |
| `agent_manifest` | `ToolAnnotations::to_json` | `cli_to_json` mode 8 | Manifest projection |
| `agent_manifest` | `ToolEntry::to_json` | `cli_to_json` mode 9 | Manifest projection |
| `agent_manifest` | `AgentManifest::to_json` | `cli_to_json` mode 5 | Manifest projection |
| `agent_manifest` | `agent_manifest` | `cli_manifest_start`, `cli_prepare_face`, `cli_append_tool`, `cli_manifest_finish`, `cli_manifest_hash` | Manifest projection |
| `agent_manifest` | `public_web_manifest` | `cli_public_web`, `cli_manifest_hash` | Manifest projection |
| `agent_manifest` | `mcp_progressive_tools` | `cli_mcp_progressive` mode 3 | Manifest projection |
| `agent_manifest` | `project_mcp_progressive` | `cli_mcp_progressive` mode 4 | Manifest projection |
| `agent_manifest` | `project_webmcp` | `cli_project` mode 0 | Manifest projection |
| `agent_manifest` | `project_apple_intents` | `cli_project` mode 1 | Manifest projection |
| `agent_manifest` | `project_android_appfunctions` | `cli_project` mode 2 | Manifest projection |
| `bake::layout` | `Frame { x, y, width, height }` | `CliLayoutFrame` | Bake |
| `bake::layout` | `compute_layout` | `cli_compute_layout` | Bake |
| `bake::layout` | `compute_layout_with_text` | `cli_compute_layout_with_text` | Bake |
| `bake` | `BakeRunError { KernelSchemaMismatch, AppMismatch, Plan, Trap, Kernel, Data, Shape, Route, Eval }` | `CliBakeRunError` | Bake |
| `build_advice` | `Advised { compiled, surfaces, clocks }` | `CliAdvised` | Lowering |
| `build_advice` | `compile_path_advised` | `cli_compile_path_advised` | Lowering |
| `build_advice` | `compile_path_for_build` | `cli_compile_path_for_build` | Lowering |
| `build_advice` | `surface_findings` | `cli_surface_findings` | Lowering |
| `build_advice` | `resource_clock_warnings` | `cli_resource_clock_warnings` | Lowering |
| `cache` | `MAX_CACHE_ENTRIES` | `CLI_MAX_CACHE_ENTRIES` | Read-only |
| `cache` | `CacheStats { file_hits, file_misses, design_hits, design_misses, data_hits, data_misses }` | `CliCacheStats` | Session |
| `cache` | `SessionCache` | `CliSessionCache` | Session |
| `cache` | `SessionCache::stats` | `cli_session_cache_stats` | Session |
| `cache` | `SessionCache::reset_stats` | `cli_session_cache_reset_stats` | Session |
| `cache` | `SessionCache::clear` | `cli_session_cache_clear` | Session |
| `cache` | `SessionCache::parse_design` | `cli_session_cache_parse_design` | Session |
| `collection` | `CompiledCollection { envelope, plan, map, directory }` | `CliCompiledCollection` | Lowering |
| `collection` | `PortCompiled { Ordinary, Collection }` | `CliPortCompiled` | Lowering |
| `collection` | `compile_path_ported` | `cli_compile_path_ported` | Lowering |
| `collection` | `compile_path_ported_for_target` | `cli_compile_path_ported_for_target` | Lowering |
| `collection` | `PortCompiled::captured` | `cli_port_compiled_captured` | Lowering |
| `collection` | `compile_path_collection_mapped` | `cli_compile_path_collection_mapped` | Lowering |
| `component_costs` | `SourceMap::component_code_costs` | `cli_source_map_component_code_costs` | Map |
| `diff` | `unified` | `cli_unified` | Report |
| `edits` | `FixApplicability { MachineApplicable, PossiblyWrong, None }` | `CliFixApplicability` | Edit transaction |
| `edits` | `FixApplicability::as_str` | `cli_fix_applicability_as_str` | Edit transaction |
| `edits` | `TextReplacement { start, end, text }` | `CliTextReplacement` | Edit transaction |
| `edits` | `FileReplacement { file, revision, replacements }` | `CliFileReplacement` | Edit transaction |
| `edits` | `DiagnosticFix { title, applicability, files }` | `CliDiagnosticFix` | Edit transaction |
| `edits` | `DiagnosticFix::to_json_value` | `cli_diagnostic_fix_to_json_value` | Edit transaction |
| `edits` | `CheckDiagnostic { error, hole, fixes }` | `CliCheckDiagnostic` | Edit transaction |
| `edits` | `CheckDiagnostic::to_json_value` | `cli_check_diagnostic_to_json_value` | Edit transaction |
| `edits` | `hole_info_json` | `cli_hole_info_json` | Edit transaction |
| `edits` | `CheckReport { file, ok, diagnostics, files }` | `CliCheckReport` | Edit transaction |
| `edits` | `CheckReport::error_count` | `cli_check_report_error_count` | Edit transaction |
| `edits` | `CheckReport::to_json_value` | `cli_check_report_to_json_value` | Edit transaction |
| `edits` | `sha256_revision` | `cli_sha256_revision` | Edit transaction |
| `edits` | `span_byte_range` | `cli_span_byte_range` | Edit transaction |
| `edits` | `fixes_for_error` | `cli_fixes_for_error` | Edit transaction |
| `edits` | `check_path` | `cli_check_path` | Edit transaction |
| `edits` | `check_path_source_with_policy` | `cli_check_path_source_with_policy` | Edit transaction |
| `edits` | `check_path_source` | `cli_check_path_source` | Edit transaction |
| `edits` | `apply_machine_fixes` | `cli_apply_machine_fixes` | Edit transaction |
| `edits` | `check_and_fix_path` | `cli_check_and_fix_path` | Edit transaction |
| `excerpt` | `excerpt` | `cli_excerpt` | Report |
| `excerpt` | `cap_diagnostics` | `cli_cap_diagnostics` | Report |
| `faces` | `tool_signature` | `cli_tool_signature` | Manifest projection |
| `faces` | `face_digest` | `cli_face_digest` | Manifest projection |
| `faces` | `type_text` | `cli_type_text` | Manifest projection |
| `forma` | `run` | `cli_forma_run` | Design server |
| `forma_check` | `Checker::made` | `cli_checker_made` | Design watch |
| `forma_check` | `Checker::poll` | `cli_checker_poll` | Design watch |
| `forma_check` | `Checker::known` | `cli_checker_known` | Design watch |
| `forma_check` | `Checker::failed` | `cli_checker_failed` | Design watch |
| `forma_check` | `Checker::seen_failed` | `cli_checker_seen_failed` | Design watch |
| `forma_check` | `Checker::seen_passed` | `cli_checker_seen_passed` | Design watch |
| `forma_check` | `Checker::busy` | `cli_checker_busy` | Design watch |
| `forma_export` | `run` | `cli_forma_export_run` | Forma conversion |
| `forma_export` | `export` | `cli_export` | Forma conversion |
| `forma_export` | `baselines` | `cli_baselines` | Forma conversion |
| `forma_export` | `keep` | `cli_keep` | Forma conversion |
| `forma_export` | `kept` | `cli_kept` | Forma conversion |
| `forma_gen` | `camel` | `cli_camel` | Forma conversion |
| `forma_gen` | `screaming` | `cli_screaming` | Forma conversion |
| `forma_gen` | `typescript` | `cli_forma_gen_typescript` | Forma conversion |
| `forma_gen` | `css` | `cli_css` | Forma conversion |
| `forma_gen` | `rust` | `cli_forma_gen_rust` | Forma conversion |
| `forma_gen` | `swift` | `cli_swift` | Forma conversion |
| `forma_gen` | `kotlin` | `cli_kotlin` | Forma conversion |
| `forma_gen` | `admitted` | `cli_admitted` | Forma conversion |
| `forma_gen` | `run` | `cli_forma_gen_run` | Forma conversion |
| `forma_history` | `edit_json` | `cli_edit_json` | Forma edit |
| `forma_history` | `compare` | `cli_history_compare` | Forma edit |
| `forma_history` | `revert_plan` | `cli_revert_plan` | Forma edit |
| `forma_import` | `plan_alone` | `cli_plan_alone` | Forma conversion |
| `forma_import` | `run` | `cli_forma_import_run` | Forma conversion |
| `forma_import` | `plan` | `cli_plan` | Forma conversion |
| `forma_import` | `op_json` | `cli_op_json` | Forma conversion |
| `forma_import_css` | `run` | `cli_forma_import_css_run` | Forma conversion |
| `forma_levels` | `HOPS` | `CLI_HOPS` | Read-only |
| `forma_levels` | `Step { level, name }` | `CliStep` | Param index |
| `forma_levels` | `Designs { file, app, packages, app_params, roles, lines, names }` | `CliDesigns` | Param index |
| `forma_levels` | `Names` | `CliNames` | Param index |
| `forma_levels` | `Designs<'a>::read` | `cli_designs_read` | Param index |
| `forma_levels` | `Designs<'a>::parsed` | `cli_designs_parsed` | Param index |
| `forma_levels` | `Designs<'a>::set` | `cli_designs_set` | Param index |
| `forma_levels` | `Designs<'a>::role` | `cli_designs_role` | Param index |
| `forma_levels` | `Designs<'a>::reference` | `cli_designs_reference` | Param index |
| `forma_levels` | `Designs<'a>::walk` | `cli_designs_walk` | Param index |
| `forma_levels` | `Designs<'a>::levels` | `cli_designs_levels` | Param index |
| `forma_levels` | `Designs<'a>::annotate` | `cli_designs_annotate` | Param index |
| `forma_levels` | `Designs<'a>::reaches` | `cli_designs_reaches` | Param index |
| `forma_levels` | `bare` | `cli_bare` | Param index |
| `forma_params` | `edit_design_token` | `cli_edit_design_token` | Param index |
| `forma_params` | `AppParams { tokens, library, identities, files, paths, failed, packages, inline, package_roots, shown_index }` | `CliAppParams` | Param index |
| `forma_params` | `ShownIndex` | `CliShownIndex` | Param index |
| `forma_params` | `std::fmt::Debug for ShownIndex` | `cli_shown_index_fmt_debug` | Param index |
| `forma_params` | `AppParams::folds` | `cli_app_params_folds` | Param index |
| `forma_params` | `AppParams::shown` | `cli_app_params_shown` | Param index |
| `forma_params` | `params_of` | `cli_params_of` | Param index |
| `forma_params` | `relocate` | `cli_relocate` | Param index |
| `forma_params` | `located` | `cli_located` | Param index |
| `forma_params` | `laid` | `cli_laid` | Param index |
| `forma_params` | `fold_with` | `cli_fold_with` | Param index |
| `forma_params` | `joined_all` | `cli_joined_all` | Param index |
| `forma_params` | `hide` | `cli_hide` | Param index |
| `forma_params` | `library` | `cli_library` | Param index |
| `forma_params` | `components` | `cli_components` | Param index |
| `forma_serve` | `PROTOCOL` | `CLI_PROTOCOL` | Read-only |
| `forma_serve` | `run` | `cli_forma_serve_run` | Design server |
| `forma_serve` | `digest` | `cli_digest` | Design server |
| `forma_uses` | `names` | `cli_names` | Param index |
| `forma_uses` | `sites` | `cli_sites` | Param index |
| `forma_uses` | `aliases` | `cli_aliases` | Param index |
| `forma_uses` | `motion_sites` | `cli_motion_sites` | Param index |
| `forma_uses` | `shown` | `cli_shown` | Param index |
| `forma_uses` | `relative_files` | `cli_relative_files` | Param index |
| `forma_uses` | `icon_sites` | `cli_icon_sites` | Param index |
| `forma_uses` | `motion_instances` | `cli_motion_instances` | Param index |
| `formatting` | `format_source_at` | `cli_format_source_at` | Edit transaction |
| `functions` | `Row { call, rule, example }` | `CliRow` | Vocabulary |
| `functions` | `Function { name, signature, rows }` | `CliFunction` | Vocabulary |
| `functions` | `signature` | `cli_signature` | Vocabulary |
| `functions` | `functions` | `cli_functions` | Vocabulary |
| `functions` | `function` | `cli_function` | Vocabulary |
| `gallery` | `cells` | `cli_cells` | Preview |
| `gallery` | `Cell { component, identity, values, varied, refused }` | `CliCell` | Preview |
| `gallery` | `Gallery { source, cells }` | `CliGallery` | Preview |
| `gallery` | `generate` | `cli_generate` | Preview |
| `grants` | `kept_names` | `cli_kept_names` | Grant scan |
| `lean` | `sharing::shared_expressions` | `same as sharing entries` | Defining module |
| `lean` | `components::{ lean_components, lean_components_path }` | `same as components entries` | Defining module |
| `lean` | `lean` | `cli_lean` | Lean emitter |
| `lean` | `lean_path` | `cli_lean_path` | Lean emitter |
| `lean` | `lean_plain` | `cli_lean_plain` | Lean emitter |
| `lean` | `lean_path_plain` | `cli_lean_path_plain` | Lean emitter |
| `lean` | `emit_checked` | `cli_emit_checked` | Lean emitter |
| `lean` | `string` | `cli_string` | Lean emitter |
| `lean` | `ty` | `cli_ty` | Lean emitter |
| `lean::components` | `lean_components` | `cli_lean_components` | Lean emitter |
| `lean::components` | `lean_components_path` | `cli_lean_components_path` | Lean emitter |
| `lean::sharing` | `shared_expressions` | `cli_shared_expressions` | Lean emitter |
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
| `manifest` | `auth::{ web_auth, AuthManifest, WebAuth, WEB_FIX, WEB_PATHS }` | `same as auth entries` | Defining module |
| `manifest` | `widgets::{ Configuration, Parameter, Widget }` | `same as widgets entries` | Defining module |
| `manifest` | `activities::Activity` | `same as activities entries` | Defining module |
| `manifest` | `watch::{ WatchEntry, WATCH_KIND }` | `same as watch entries` | Defining module |
| `manifest` | `Manifest { json, id, name, declared }` | `CliManifest` | Manifest |
| `manifest` | `EventStream { on_event, on_open, on_end, idle_ms }` | `CliEventStream` | Manifest |
| `manifest` | `CapturedManifest { bytes, generated }` | `CliCapturedManifest` | Manifest |
| `manifest` | `Manifest::rust_mode` | `cli_manifest_rust_mode` | Manifest |
| `manifest` | `Manifest::placement` | `cli_manifest_placement` | Manifest |
| `manifest` | `Manifest::read` | `cli_manifest_read` | Manifest |
| `manifest` | `Manifest::read_diagnostics` | `cli_manifest_read_diagnostics` | Manifest |
| `manifest` | `Manifest::authored_diagnostics` | `cli_manifest_authored_diagnostics` | Manifest |
| `manifest` | `Manifest::generated_stale` | `cli_manifest_generated_stale` | Manifest |
| `manifest` | `Manifest::host` | `cli_manifest_host` | Manifest |
| `manifest` | `Manifest::version` | `cli_manifest_version` | Manifest |
| `manifest` | `Manifest::build_number` | `cli_manifest_build_number` | Manifest |
| `manifest` | `Manifest::painter` | `cli_manifest_painter` | Manifest |
| `manifest` | `Manifest::windows_window` | `cli_manifest_windows_window` | Manifest |
| `manifest` | `Manifest::keys` | `cli_manifest_keys` | Manifest |
| `manifest` | `Manifest::channel` | `cli_manifest_channel` | Manifest |
| `manifest` | `Manifest::appdrop_origin` | `cli_manifest_appdrop_origin` | Manifest |
| `manifest` | `Manifest::activate` | `cli_manifest_activate` | Manifest |
| `manifest` | `Manifest::store` | `cli_manifest_store` | Manifest |
| `manifest::activities` | `Activity { kind, title, description, component, state, preview, push, frequent }` | `CliActivity` | Manifest |
| `manifest::activities` | `Manifest::live_activities` | `cli_manifest_live_activities` | Manifest |
| `manifest::auth` | `AuthManifest { issuer, authorization_endpoint, token_endpoint, client_id, scopes, callback, secret }` | `CliAuthManifest` | Manifest |
| `manifest::auth` | `Manifest::web_account_refusal` | `cli_manifest_web_account_refusal` | Manifest |
| `manifest::auth` | `Manifest::auth` | `cli_manifest_auth` | Manifest |
| `manifest::auth` | `WebAuth { issuer, session, sign_in, sign_out }` | `CliWebAuth` | Manifest |
| `manifest::auth` | `WEB_FIX` | `CLI_WEB_FIX` | Read-only |
| `manifest::auth` | `WEB_PATHS` | `CLI_WEB_PATHS` | Read-only |
| `manifest::auth` | `web_auth` | `cli_web_auth` | Manifest |
| `manifest::auth` | `AuthManifest::secret_grant` | `cli_auth_manifest_secret_grant` | Manifest |
| `manifest::auth` | `CompileError::auth_required_construct` | `cli_compile_error_auth_required_construct` | Manifest |
| `manifest::watch` | `WATCH_KIND` | `CLI_WATCH_KIND` | Read-only |
| `manifest::watch` | `WatchEntry { source, component }` | `CliWatchEntry` | Manifest |
| `manifest::watch` | `Manifest::watch` | `cli_manifest_watch` | Manifest |
| `manifest::widgets` | `Widget { kind, title, description, families, watch_families, component, props, refresh, requires_secrets, preview, configuration }` | `CliWidget` | Manifest |
| `manifest::widgets` | `Configuration { title, description, parameters }` | `CliConfiguration` | Manifest |
| `manifest::widgets` | `Configuration::json` | `cli_configuration_json` | Manifest |
| `manifest::widgets` | `Parameter { name, title, values, default }` | `CliParameter` | Manifest |
| `manifest::widgets` | `Manifest::widgets` | `cli_manifest_widgets` | Manifest |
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
| `migrate_styles` | `migrate_source` | `cli_migrate_source` | Edit transaction |
| `migrate_styles` | `crate::CompileSession::migrate_path_source` | `cli_crate_compile_session_migrate_path_source` | Edit transaction |
| `module_rust` | `module_rust` | `cli_module_rust` | Code emitter |
| `module_targets` | `MODULE_TARGETS` | `CLI_MODULE_TARGETS` | Read-only |
| `module_targets` | `reached_module_slices` | `cli_reached_module_slices` | Admission |
| `module_targets` | `module_plan_map` | `cli_module_plan_map` | Admission |
| `module_targets` | `check_plan_target` | `cli_module_targets_check_plan_target` | Admission |
| `module_targets` | `package_admission_path` | `cli_package_admission_path` | Admission |
| `module_targets` | `saved_package_admission` | `cli_saved_package_admission` | Admission |
| `module_targets` | `admit_saved_web_plan` | `cli_admit_saved_web_plan` | Admission |
| `module_targets` | `web_package_bindings` | `cli_web_package_bindings` | Admission |
| `native` | `packages::{ bound, plan_packages, rust_packages, write_desktop_packages, Bound }` | `same as packages entries` | Defining module |
| `native` | `slot::{ native_slot, NativeSelection, NativeSlot }` | `same as slot entries` | Defining module |
| `native` | `roster` | `cli_roster` | Native binding |
| `native` | `data_words` | `cli_data_words` | Native binding |
| `native` | `hatch_words` | `cli_hatch_words` | Native binding |
| `native` | `HATCH_PLATFORMS` | `CLI_HATCH_PLATFORMS` | Read-only |
| `native` | `hatches_on` | `cli_hatches_on` | Native binding |
| `native` | `hatch_rows` | `cli_hatch_rows` | Native binding |
| `native` | `rust_hatch_entry` | `cli_rust_hatch_entry` | Native binding |
| `native` | `write_desktop_hatches` | `cli_write_desktop_hatches` | Native binding |
| `native` | `android_entry` | `cli_android_entry` | Native binding |
| `native` | `android_reach` | `cli_android_reach` | Native binding |
| `native` | `android_permissions` | `cli_android_permissions` | Native binding |
| `native` | `derived` | `cli_derived` | Native binding |
| `native` | `android_write_permissions` | `cli_android_write_permissions` | Native binding |
| `native` | `app_text` | `cli_app_text` | Native binding |
| `native` | `rust_hatches` | `cli_rust_hatches` | Native binding |
| `native::packages` | `Bound { extension, root, class }` | `CliBound` | Native binding |
| `native::packages` | `bound` | `cli_bound` | Native binding |
| `native::packages` | `rust_packages` | `cli_rust_packages` | Native binding |
| `native::packages` | `plan_packages` | `cli_plan_packages` | Native binding |
| `native::packages` | `write_desktop_packages` | `cli_write_desktop_packages` | Native binding |
| `native::slot` | `NativeSlot { package, declaration, root, class, native }` | `CliNativeSlot` | Native binding |
| `native::slot` | `NativeSelection { slot, watched }` | `CliNativeSelection` | Native binding |
| `native::slot` | `native_slot` | `cli_native_slot` | Native binding |
| `omitted_sites` | `SourceMap::omitted_style_record_count` | `cli_source_map_omitted_style_record_count` | Map |
| `package_views` | `PackageView { tag, extension, package, displayed, binds, agent, declared }` | `CliPackageView` | Declaration |
| `package_views` | `DeclarationError { id, message }` | `CliDeclarationError` | Declaration |
| `package_views` | `standard_with` | `cli_standard_with` | Declaration |
| `picker` | `handled` | `cli_handled` | Profile check |
| `preflight` | `PreflightDiagnostic { code, file, pointer, remedy, name }` | `CliPreflightDiagnostic` | Admission |
| `preflight` | `PreflightDiagnostic::to_json` | `cli_preflight_diagnostic_to_json` | Admission |
| `preflight` | `preflight` | `cli_preflight` | Admission |
| `previews` | `previews_path_json` | `cli_previews_path_json` | Preview |
| `previews` | `verify_previews_path_json` | `cli_verify_previews_path_json` | Preview |
| `properties` | `properties` | `cli_properties` | Compilation |
| `properties` | `check_properties_path` | `cli_check_properties_path` | Compilation |
| `properties` | `check_suggestions_path` | `cli_check_suggestions_path` | Compilation |
| `properties` | `load_program` | `cli_load_program` | Compilation |
| `properties` | `load_program_for_verification` | `cli_load_program_for_verification` | Compilation |
| `properties` | `tests` | `cli_tests` | Compilation |
| `properties` | `standalone_root` | `cli_standalone_root` | Compilation |
| `publication` | `publish_plan` | `cli_publish_plan` | Publisher |
| `publication` | `publish_plan_output` | `cli_publish_plan_output` | Publisher |
| `resolve` | `Origin { App, Package, Builtin, Pinned }` | `CliOrigin` | Workspace |
| `resolved_use` | `Frame { region, item, bound }` | `CliUseFrame` | View resolver |
| `resolved_use` | `UseViews` | `CliUseViews` | View resolver |
| `resolved_use` | `EnclosingArm { id, use_id }` | `CliEnclosingArm` | View resolver |
| `resolved_use` | `ResolvedNode { node, use_id }` | `CliResolvedNode` | View resolver |
| `resolved_use` | `UseViews<'p>::new` | `cli_use_views_new` | View resolver |
| `resolved_use` | `UseViews<'p>::resolve` | `cli_use_views_resolve` | View resolver |
| `resolved_use` | `UseViews<'p>::nodes` | `cli_use_views_nodes` | View resolver |
| `resolved_use` | `ResolvedNode<'_, 'p>::arms` | `cli_resolved_node_arms` | View resolver |
| `resolved_use` | `ResolvedNode<'_, 'p>::use_source` | `cli_resolved_node_use_source` | View resolver |
| `resolved_use` | `ResolvedNode<'_, 'p>::bindings` | `cli_resolved_node_bindings` | View resolver |
| `resolved_use` | `ResolvedNode<'_, 'p>::id_binding` | `cli_resolved_node_id_binding` | View resolver |
| `resolved_use` | `ResolvedNode<'_, 'p>::test_id` | `cli_resolved_node_test_id` | View resolver |
| `resolved_use` | `ResolvedNode<'_, 'p>::argument` | `cli_resolved_node_argument` | View resolver |
| `resolved_use` | `ResolvedNode<'_, 'p>::argument_alias` | `cli_resolved_node_argument_alias` | View resolver |
| `resolved_use` | `ResolvedNode<'_, 'p>::argument_alias_in` | `cli_resolved_node_argument_alias_in` | View resolver |
| `resolved_use` | `ResolvedNode<'_, 'p>::caller_frames` | `cli_resolved_node_caller_frames` | View resolver |
| `resolved_use::evaluator` | `ResolvedNode<'_, '_>::literal_value` | `cli_resolved_node_literal_value` | View resolver |
| `retained` | `Kept` | `CliKept` | Session |
| `retained` | `Retained { retention, candidates, kept, reused, stale, rows, paths, left }` | `CliRetained` | Session |
| `retained` | `Stop { View, Refusal }` | `CliStop` | Session |
| `retained` | `retention_build` | `cli_retention_build` | Session |
| `retained` | `Check { first, reused }` | `CliCheck` | Session |
| `retained` | `check_path_reusing` | `cli_check_path_reusing` | Session |
| `root` | `sdk_root` | `cli_sdk_root` | Workspace |
| `root` | `find_for_executable` | `cli_find_for_executable` | Workspace |
| `rust` | `compile_path_for_rust` | `cli_compile_path_for_rust` | Code emitter |
| `rust` | `ValueCrate { DataSeam, Plan }` | `CliValueCrate` | Code emitter |
| `rust` | `RustOptions { value_crate, emit_value, emit_sources, emit_json }` | `CliRustOptions` | Code emitter |
| `rust` | `Default for RustOptions` | `cli_rust_options_default` | Code emitter |
| `rust` | `rust` | `cli_rust` | Code emitter |
| `rust` | `rust_json` | `cli_rust_json` | Code emitter |
| `rust` | `rust_with_options` | `cli_rust_with_options` | Code emitter |
| `selection_sites` | `SourceMap::compile_path_capturing` | `cli_source_map_compile_path_capturing` | Map |
| `selection_sites` | `SourceMap::compile_path_source_capturing` | `cli_source_map_compile_path_source_capturing` | Map |
| `selection_sites` | `SourceMap::selection_keys` | `cli_source_map_selection_keys` | Map |
| `selection_sites` | `SourceMap::selection_table` | `cli_source_map_selection_table` | Map |
| `session` | `CompileSession` | `CliCompileSession` | Session |
| `session` | `CompileSession::observe_source_paths` | `cli_compile_session_observe_source_paths` | Session |
| `session` | `CompileSession::record_input_lookup` | `cli_compile_session_record_input_lookup` | Session |
| `session` | `CompileSession::new` | `cli_compile_session_new` | Session |
| `session` | `CompileSession::with_workspace_policy` | `cli_compile_session_with_workspace_policy` | Session |
| `session` | `CompileSession::set_workspace_policy` | `cli_compile_session_set_workspace_policy` | Session |
| `session` | `CompileSession::workspace_policy` | `cli_compile_session_workspace_policy` | Session |
| `session` | `CompileSession::set_contract_overlay` | `cli_compile_session_set_contract_overlay` | Session |
| `session` | `CompileSession::set_contract_overlays` | `cli_compile_session_set_contract_overlays` | Session |
| `session` | `CompileSession::clear_contract_overlays` | `cli_compile_session_clear_contract_overlays` | Session |
| `session` | `CompileSession::set_design_overlay` | `cli_compile_session_set_design_overlay` | Session |
| `session` | `CompileSession::design_overlay` | `cli_compile_session_design_overlay` | Session |
| `session` | `CompileSession::contract_overlay` | `cli_compile_session_contract_overlay` | Session |
| `session` | `CompileSession::parse_design` | `cli_compile_session_parse_design` | Session |
| `session` | `CompileSession::cache_stats` | `cli_compile_session_cache_stats` | Session |
| `session` | `CompileSession::reset_cache_stats` | `cli_compile_session_reset_cache_stats` | Session |
| `session` | `CompileSession::clear_cache` | `cli_compile_session_clear_cache` | Session |
| `session` | `CompileSession::retained` | `cli_compile_session_retained` | Session |
| `session` | `CompileSession::retained_mut` | `cli_compile_session_retained_mut` | Session |
| `session` | `CompileSession::compile_path` | `cli_compile_session_compile_path` | Session |
| `session` | `CompileSession::compile_path_all` | `cli_compile_session_compile_path_all` | Session |
| `session` | `CompileSession::compile_path_mapped` | `cli_compile_session_compile_path_mapped` | Session |
| `session` | `CompileSession::compile_path_mapped_with_omissions` | `cli_compile_session_compile_path_mapped_with_omissions` | Session |
| `session` | `CompileSession::check_target` | `cli_compile_session_check_target` | Session |
| `session` | `CompileSession::compile_path_mapped_with_omissions_and_warnings` | `cli_compile_session_compile_path_mapped_with_omissions_and_warnings` | Session |
| `session` | `CompileSession::compile_path_ported_for_target` | `cli_compile_session_compile_path_ported_for_target` | Session |
| `session` | `CompileSession::compile_path_ported` | `cli_compile_session_compile_path_ported` | Session |
| `session` | `CompileSession::compile_path_for_build` | `cli_compile_session_compile_path_for_build` | Session |
| `session` | `CompileSession::source_graph` | `cli_compile_session_source_graph` | Session |
| `session` | `CompileSession::source_graph_base` | `cli_compile_session_source_graph_base` | Session |
| `session` | `CompileSession::params_of` | `cli_compile_session_params_of` | Session |
| `session` | `CompileSession::edit_design_token` | `cli_compile_session_edit_design_token` | Session |
| `session` | `CompileSession::retention_build` | `cli_compile_session_retention_build` | Session |
| `session` | `CompileSession::check_path_reusing` | `cli_compile_session_check_path_reusing` | Session |
| `session` | `CompileSession::symbols_json` | `cli_compile_session_symbols_json` | Session |
| `session` | `CompileSession::editor_symbols_json` | `cli_compile_session_editor_symbols_json` | Session |
| `session` | `CompileSession::excerpt` | `cli_compile_session_excerpt` | Session |
| `session` | `CompileSession::check_path_source` | `cli_compile_session_check_path_source` | Session |
| `session` | `CompileSession::check_path_source_with_overlays` | `cli_compile_session_check_path_source_with_overlays` | Session |
| `snapshot` | `refresh::{ bake_app, bake_app_with_warnings, check_refreshes, entries, source_plan }` | `same as refresh entries` | Defining module |
| `snapshot` | `PROPS_SLOT` | `CLI_PROPS_SLOT` | Read-only |
| `snapshot` | `STATE_SLOT` | `CLI_STATE_SLOT` | Read-only |
| `snapshot` | `activities::{ compile_activity, payload_bytes, shape_digest, state_schema }` | `same as activities entries` | Defining module |
| `snapshot` | `VIEWPORT_SLOT` | `CLI_VIEWPORT_SLOT` | Read-only |
| `snapshot` | `CONFIGURATION_SLOT` | `CLI_CONFIGURATION_SLOT` | Read-only |
| `snapshot` | `entry::{ compile, compile_entries, compile_entries_for_build, entry_build_warnings, write_entries, Declaration, Entry, }` | `same as entry entries` | Defining module |
| `snapshot` | `admits` | `cli_snapshot_admits` | Snapshot |
| `snapshot` | `admits_prop` | `cli_snapshot_admits_prop` | Snapshot |
| `snapshot::activities` | `compile_activity` | `cli_compile_activity` | Snapshot |
| `snapshot::activities` | `state_schema` | `cli_state_schema` | Snapshot |
| `snapshot::activities` | `shape_digest` | `cli_shape_digest` | Snapshot |
| `snapshot::activities` | `payload_bytes` | `cli_payload_bytes` | Snapshot |
| `snapshot::entry` | `Entry { declaration, plan, admission }` | `CliEntry` | Snapshot |
| `snapshot::entry` | `Declaration { Widget, Activity, Watch }` | `CliEntryDeclaration` | Snapshot |
| `snapshot::entry` | `Declaration::kind` | `cli_declaration_kind` | Snapshot |
| `snapshot::entry` | `compile_entries` | `cli_compile_entries` | Snapshot |
| `snapshot::entry` | `compile_entries_for_build` | `cli_compile_entries_for_build` | Snapshot |
| `snapshot::entry` | `entry_build_warnings` | `cli_entry_build_warnings` | Snapshot |
| `snapshot::entry` | `write_entries` | `cli_write_entries` | Snapshot |
| `snapshot::entry` | `compile` | `cli_snapshot_compile` | Snapshot |
| `snapshot::refresh` | `entries` | `cli_entries` | Snapshot |
| `snapshot::refresh` | `check_refreshes` | `cli_check_refreshes` | Snapshot |
| `snapshot::refresh` | `bake_app` | `cli_bake_app` | Snapshot |
| `snapshot::refresh` | `bake_app_with_warnings` | `cli_bake_app_with_warnings` | Snapshot |
| `snapshot::refresh` | `source_plan` | `cli_source_plan` | Snapshot |
| `sources` | `tail::GraphBase` | `same as tail entries` | Defining module |
| `sources` | `design_path` | `cli_design_path` | Graph |
| `sources` | `code_beside` | `cli_code_beside` | Graph |
| `sources` | `Source { path, origin }` | `CliSource` | Graph |
| `sources` | `Package { name, version, root, manifest }` | `CliPackage` | Graph |
| `sources` | `SourceGraph { sources, packages, consulted, errors, owners }` | `CliSourceGraph` | Graph |
| `sources::tail` | `GraphBase` | `CliGraphBase` | Graph |
| `sources::tail` | `GraphBase::design_facts` | `cli_graph_base_design_facts` | Graph |
| `sources::tail` | `GraphBase::tail` | `cli_graph_base_tail` | Graph |
| `sources::tail` | `GraphBase::tail_with_design` | `cli_graph_base_tail_with_design` | Graph |
| `sources::uses` | `UseLine { line, text }` | `CliUseLine` | Import walk |
| `style_sites` | `SourceMap::style_rows` | `cli_source_map_style_rows` | Map |
| `surface` | `SURFACE_ARGUMENTS_FILE` | `CLI_SURFACE_ARGUMENTS_FILE` | Read-only |
| `symbols` | `PartialSymbols { json, errors }` | `CliPartialSymbols` | Symbol index |
| `symbols` | `symbols_json` | `cli_symbols_json` | Symbol index |
| `symbols` | `editor_symbols_json` | `cli_editor_symbols_json` | Symbol index |
| `terminal` | `Admission { Cell, Admit, Quantize }` | `CliAdmission` | Profile check |
| `terminal` | `admission` | `cli_admission` | Profile check |
| `termination` | `Termination { coverage, list_sites, list_loops, render_loops, max_list_steps, max_render_rows, declared_maxima, warnings }` | `CliTermination` | Lowering |
| `termination` | `AppTermination { entries, refused }` | `CliAppTermination` | Lowering |
| `termination` | `EntryTermination { kind, name, source, report }` | `CliEntryTermination` | Lowering |
| `termination` | `check_app_termination` | `cli_check_app_termination` | Lowering |
| `termination` | `check_app_termination_omitting_bindings` | `cli_check_app_termination_omitting_bindings` | Lowering |
| `termination` | `check_app_termination_without_entry_maps` | `cli_check_app_termination_without_entry_maps` | Lowering |
| `termination` | `check_termination` | `cli_check_termination` | Lowering |
| `testing` | `crate::bake::layout::{ compute_layout, compute_layout_with_text, Frame }` | `same as crate entries` | Defining module |
| `testing` | `compile_snapshot` | `cli_compile_snapshot` | Compilation |
| `testing` | `compile_snapshot_at` | `cli_compile_snapshot_at` | Compilation |
| `tests_json` | `tests_json` | `cli_tests_json` | View resolver |
| `tests_json` | `authored_json` | `cli_authored_json` | View resolver |
| `typescript` | `typescript` | `cli_typescript` | Code emitter |
| `typescript` | `typescript_exporting` | `cli_typescript_exporting` | Code emitter |
| `typescript` | `design_exports` | `cli_design_exports` | Code emitter |
| `verify` | `run` | `cli_verify_run` | Command |
| `vnext` | `previews_json` | `cli_previews_json` | Scenario |
| `vnext` | `why_json` | `cli_why_json` | Scenario |
| `vnext` | `why_path_json` | `cli_why_path_json` | Scenario |
| `vocab` | `run` | `cli_vocab_run` | Vocabulary |
| `vocab::card` | `function_lines` | `cli_function_lines` | Vocabulary |
| `vocab::card` | `TagLine { tags, attrs, events }` | `CliTagLine` | Vocabulary |
| `vocab::card` | `tag_lines` | `cli_tag_lines` | Vocabulary |
| `vocab::card` | `steps` | `cli_steps` | Vocabulary |
| `vocab::card` | `operations` | `cli_operations` | Vocabulary |
| `vocab::card` | `part_calls` | `cli_part_calls` | Vocabulary |
| `vocab::card` | `How { title, rule, kind, code }` | `CliHow` | Vocabulary |
| `vocab::card` | `hows` | `cli_hows` | Vocabulary |
| `vocab::card` | `card` | `cli_card` | Vocabulary |
| `vocab::concepts` | `Concept { name, title, names, answer }` | `CliConcept` | Vocabulary |
| `vocab::concepts` | `concepts` | `cli_concepts` | Vocabulary |
| `vocab::concepts` | `concept` | `cli_concept` | Vocabulary |
| `vocab::concepts` | `Concept::contract` | `cli_concept_contract` | Vocabulary |
| `vocab::concepts` | `Concept::text` | `cli_concept_text` | Vocabulary |
| `vocab::recipes` | `RECIPES` | `CLI_RECIPES` | Read-only |
| `vocab::recipes` | `PATTERNS` | `CLI_PATTERNS` | Read-only |
| `vocab::recipes` | `recipe` | `cli_recipe` | Vocabulary |
| `vocab::recipes` | `pattern` | `cli_pattern` | Vocabulary |
| `watch` | `admits` | `cli_watch_admits` | Profile check |
| `watch` | `admits_prop` | `cli_watch_admits_prop` | Profile check |
| `watch` | `check` | `cli_watch_check` | Profile check |
| `watch` | `compile_watch` | `cli_compile_watch` | Profile check |
| `workspace_policy` | `DEFAULT_MAX_FILE_BYTES` | `CLI_DEFAULT_MAX_FILE_BYTES` | Read-only |
| `workspace_policy` | `DEFAULT_MAX_TOTAL_READ_BYTES` | `CLI_DEFAULT_MAX_TOTAL_READ_BYTES` | Read-only |
| `workspace_policy` | `WorkspacePolicy` | `CliWorkspacePolicy` | Workspace |
| `workspace_policy` | `WorkspacePolicy::new` | `cli_workspace_policy_new` | Workspace |
| `workspace_policy` | `WorkspacePolicy::root` | `cli_workspace_policy_root` | Workspace |
| `workspace_policy` | `WorkspacePolicy::max_file_bytes` | `cli_workspace_policy_max_file_bytes` | Workspace |
| `workspace_policy` | `WorkspacePolicy::max_total_read_bytes` | `cli_workspace_policy_max_total_read_bytes` | Workspace |
| `workspace_policy` | `WorkspacePolicy::resolve_relative_path` | `cli_workspace_policy_resolve_relative_path` | Workspace |
| `workspace_policy` | `WorkspacePolicy::read_relative_file` | `cli_workspace_policy_read_relative_file` | Workspace |
| `workspace_policy` | `WorkspacePolicy::list_contract_files` | `cli_workspace_policy_list_contract_files` | Workspace |
| `workspace_policy` | `WorkspacePolicy::normalize_path_str` | `cli_workspace_policy_normalize_path_str` | Workspace |
| `workspace_policy` | `WorkspacePolicy::scrub_message` | `cli_workspace_policy_scrub_message` | Workspace |
| `lib` | `From<contract_syntax::SyntaxError> for CompileError` | `cli_compile_error_from_contract_syntax_syntax_error` | Compilation |
| `lib` | `From<contract_types::TypeError> for CompileError` | `cli_compile_error_from_contract_types_type_error` | Compilation |
| `lib` | `From<contract_lower::LowerError> for CompileError` | `cli_compile_error_from_contract_lower_lower_error` | Compilation |
