# Contract compiler and CLI

Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f. The lead maintains
[shared.lsrk](shared.lsrk), this plan, [GROUPS.tsv](GROUPS.tsv), the
crate interface and the aggregate checks, vendor tree and coverage. The
lead owns the group marked `lead` in GROUPS.tsv. Each other writer owns its directory,
including its own source order, check, oracle, mutation cases, evidence
and proposed coverage rows. Send changes to shared types to the lead.
Never fork a dependency schema. Rust test files stay Rust, including
the support modules. Their group owns case capture and replay.

## Frozen interface v1

The frozen v1 definitions live in shared.lsrk. The sibling
[shared/shared.lsrk](shared/shared.lsrk) points to this same file.
Copy its contents when staging a consumer. Update 6 adds shared operations and new layouts in [shared](shared), listed in [EXPORTS.md](EXPORTS.md). Import selected public
records by name from a sibling copy staged unchanged in scratch.
See [LLP 0040.001.000](../../../../llp/0040.001.000-native-record-imports.rfc.md#schema-only-revision).
A type-only file works on 2f0700f0. Keep private invariants inside the
implementing module. Prefix functions with cli_, constants with CLI_,
types with Cli and tests with test_cli_. See the README for exact public
names. Keep private helpers specific to their module.

* Each variable-size result belongs to one K store. The owner selects
  allocation order, reserves within disjoint initialized loans, and
  requests more backing space or returns a capacity error before committing
  the new root. All views are synchronous. Address rows by zero-based u32
  ID. CliStoreRow packs four u32 words in field order. Its first and count
  address u64 cells, one per field in shared declaration order. Use the
  kind number in the schema and tag zero for a struct. Enum rows use the
  listed zero-based tag and only that case's cells. The flat tag, first,
  count representation is the shared sum. Reject other tags or arities.
* A primitive occupies its declared width in the low bits. Boolean u8 is
  0 or 1. Float payloads are raw bits. Portable byte totals are u64. Use
  u32 lengths, indices and offsets within loans. A complex field holds
  another row ID, never a pointer. Reserve 0xffffffff for absent IDs.
  Present optional scalars use boxed cells. Store kind 0 uses tag 0 for
  UTF-8 bytes, 1 for path or binary bytes, 2 for an ordered list of edge
  IDs, 3 for a tuple, 4 for a boxed scalar, 5 and 6 for Ok and Err.
  For tags 0 through 2, first and count refer directly to bytes or u32
  edges. Maps are lists of pair tuples in the observable Rust order.
  Validate incoming UTF-8. Preserve OS path bytes, apply lossy display
  only where requested. Pin external documents by lease and use a tuple
  of lease ID and foreign row ID. Keep their row layout unchanged.
* The general pass takes a root ID, byte, edge, row and cell slices,
  mutable disjoint output slices of the same kinds, and a mutable four
  word response in CliResult order. Return the status as u32. Value is
  the published root or refusal list ID. Progress charges attempted
  items, remaining records the unused credit. Each completed prefix stays
  charged on ordinary refusal. Queries can use scalar arguments. Pure
  writers take input slices and an editable byte destination and return
  i64 length, -1 short storage, -2 malformed input, -3 overflow. Only a
  successful prefix is visible. The caller releases its loans after
  consuming the result. A trap discards the attempt with unknown charge.
* The current compiler accepts a function taking a plain record when
  its declaration is also imported directly. Keep each shared layout
  in shared.lsrk and import the same type at both ends. Use scalar
  and slice signatures at host boundaries. Join helpers sharing mutable
  contexts, owners, arenas or private sums with their implementing source
  in dependency order.
  Join session, graph, lowering and driver for direct CompileCx calls,
  bake with its tree and frame helpers, and Forma server with its
  mutable walk and edit helpers. Assemble schema once first, then group
  sources in table order, then vector replays. Resolve callbacks via
  request and resume. Do not retain call-local loans across an effect.
  The render Wasm build still stages a single source for its four exports.

## State and release

* Workspace owns SDK discovery, path resolution and per-operation limits.
  Session owns observed paths, policy, canonical and raw overlays, the
  three bounded caches and retained check state. Each compilation borrows
  its own context. Pop nested observations into the parent even on
  refusal. Drop cache holds on eviction, reset or session close. A
  retained graph or map holds its own lease. Generations cannot wrap
  into a live identity. No shared mutable session state.
* Graph owns file identities, imports, declarations, digests and loaded
  documents. Analysis owns attempt-local syntax rewrites, type, scope,
  lowering and warning rows. Driver publishes the plan and map together
  on success or the ordered diagnostics on failure. Preserve explicitly
  partial symbol and recovery results. Reports, views, code emitters,
  profile checks and tests borrow pinned input, own their scratch, and
  release it after copying their result. The final lease release frees
  the graph and its child holds.
* Bake owns slots, resources, pending reads, evaluation frames, layout,
  sites and journal through settlement. Snapshot owns admitted entries
  and payloads until publication. Edit and publication transactions
  reserve all required output first, check revisions before commit and
  retire temporary paths and handles in reverse acquisition order.
  The design server owns its worker, revisions, history, retained walks
  and issued jobs until completion or cancellation. Discard stale replies.
* Command owns argv, output ordering, exit code and pending effects.
  For each operation issue one CliRequest and require a matching
  CliCompletion with immutable prior history. The first three fields
  identify session, generation and sequence. Use op 0 to finish, 1 to
  grow backing and 2–20 as in the [filesystem protocol](../../filesystem/README.md).
  The remaining six completion fields carry the filesystem result log.
  Higher codes are local to the requesting operation. K chooses every
  path, flag, retry, callback, cleanup and first failure. The host only
  executes requests, holds OS handles and returns bytes and results.
  Drain cleanup on cancellation. Recover a crash from visible files,
  including a rename preceding a failed directory sync, following
  [delivery](../../delivery/README.md).

## Dependency order

Each row names the writer, Rust lines from the brief, prerequisite groups,
state owner and K interface. GROUPS.tsv is the exact file assignment.
Every open group is ready. The needs column records
the integration order. Start with the published types and use a local
stand-in for any missing operation. Record each stand-in in research.md
and switch to the producer once available. The coverage-only directories
are assignment ledgers. They do not imply that another lane is active.
Groups can start from constructed rows and recorded completions. Back edges
such as session calls into driver, profile compilation and maps asking
for lowering use completed inputs until the join. Run the full suites
only after assembling their producers. A fixture group publishes replay
tests and releases its isolated stores after each case.

The table describes the intended interfaces for integration.
For current status see [the handoff](LEAD-NOTES.md) and each
group's coverage.csv. A rung 2 replay can exercise K on every
case's inputs while Rust still produces the plan and runs the
application. Each fixture README lists the actual comparisons.
Only the integrated run tests replacement of the Rust entry points.

| Directory | Lines | Needs | K owner | Interface |
|---|---:|---|---|---|
| render | 959 | — | Report | cli_excerpt and cli_cap_diagnostics consume source bytes and ordered keys. cli_unified renders a path and two texts into a UTF-8 byte loan. |
| paths | 1,984 | — | Workspace | cli_resolve_in resolves origin and path under an active policy. cli_workspace_policy_read_relative_file charges the same read budget on every lookup. |
| agent | 1,216 | — | Manifest projection | cli_tool_signature and cli_face_digest consume plan rows. cli_agent_manifest publishes route, shape and tool projections. |
| grants | 1,713 | — | Grant scan | cli_kept_names and cli_grants_check scan literals and produce ordered grant uses and diagnostics. |
| modules | 1,766 | — | Module expansion | cli_desugar and cli_bind take a syntax file and declarations, stage schema rewrites and return a rewritten root or errors. |
| assertions | 4,019 | — | Scenario | cli_eval_scenarios, cli_eval_asserts and cli_eval_route_pages borrow a plan and return ordered observations, pages or failures. |
| bake | 3,926 | — | Bake | cli_boot and cli_compute_layout consume plan, viewport and data completions. Publish the settled plan, frame tree, journal and lint sites. |
| profiles | 1,676 | — | Profile check | cli_admission, cli_check_manifest and cli_compile_loaded_watch take tag and row views, syntax and manifest IDs. Return diagnostics or the watch plan. |
| projection | 2,476 | — | View resolver | cli_resolve and cli_tests_json walk caller frames over plan and site rows. Emit test IDs, bindings and authored JSON. |
| emit | 2,558 | — | Code emitter | cli_rust_with_options, cli_module_rust and cli_typescript_exporting render plan and module shapes into bounded text. |
| proof | 1,954 | — | Lean emitter | cli_lean and cli_shared_expressions lower syntax trees and sharing tables to Lean terms or refusal rows. |
| vocabulary | 4,903 | — | Vocabulary | cli_functions, cli_card and cli_vocab_run take table keys and output ordered help, text and JSON. |
| publish | 1,255 | — | Publisher | cli_publish_plan_output stages artifact ranges and paths, yields file requests and reports committed replacements and failures. |
| session | 1,523 | — | Session | cli_compile_session_new, overlay setters, cli_parse_unit and cli_retention_build manage cache generations and pass a context to driver callbacks. |
| locations | 4,367 | — | Map | cli_plan_digest and cli_source_map_selection_table combine lowering sites and source IDs into retained locations and revision indexes. |
| forma_edit | 5,087 | — | Forma edit | cli_parse_ops and cli_edit turn requested operations and original bytes into ordered edits, inverse history or row errors. |
| forma_emit | 3,838 | — | Forma conversion | cli_export, cli_forma_gen_run and cli_plan_alone consume named token tables and produce generated files, CSS or pending operations. |
| manifest | 2,858 | paths, grants | Manifest | cli_inspect and cli_read_with_source_in validate captured or read manifest bytes, strings, entries and authentication and return diagnostics. |
| packages | 5,190 | paths, modules | Declaration | cli_declaration_read and cli_declared_with validate package metadata, implementation digests, dependencies and declared views. |
| targets | 4,533 | packages, manifest | Admission | cli_check_plan_target and cli_preflight combine loaded declarations and manifest requirements, returning saved admissions and issues. |
| native | 1,523 | packages | Native binding | cli_native_slot and cli_bound select a package implementation and output watched paths, host configuration and generated source. |
| imports | 4,366 | paths, packages, session | Import walk | cli_read_entry_source, cli_link_members and cli_import_scopes produce located imports, scopes, fixes and refused names. |
| graph | 3,633 | imports, targets | Graph | cli_load_in and cli_graph_base_in build ordered files, data, design, package and consultation tables with graph tail queries. |
| analysis | 3,315 | graph, assertions, profiles, locations | Lowering | cli_compile_loaded and cli_compile_path_warned_in take a context, capture mode and file, returning an ordinary or collection plan, sites and warnings. |
| driver | 2,990 | analysis, render, bake, publish | Compilation | cli_compile, cli_compile_path_all_in, cli_bake and cli_check drive ordered passes. Publish a checked plan or a refusal list and independent warnings. |
| snapshot | 4,828 | driver, manifest | Snapshot | cli_compile_entries and cli_bake_app validate payloads and variants. Stage entry plans and write requests only after admission. |
| edits | 3,841 | driver | Edit transaction | cli_check_path_source, cli_format_source_at and cli_migrate_source stage revision-checked replacement lists or diagnostics against unchanged input. |
| symbols | 4,342 | driver, emit | Symbol index | cli_editor_symbols_json publishes definitions, references and hints with partial errors on recovered files. |
| gallery | 4,474 | driver | Preview | cli_generate and cli_verify_previews_path_json synthesize inert calls and validate layout, returning cells or refusal diagnostics. |
| forma_params | 5,668 | graph, locations | Param index | cli_params_of_in, cli_designs_levels and cli_sites collect app and package tokens, use locations and shown indexes. |
| forma_view | 5,028 | forma_params, forma_edit | Design view | cli_describe, cli_explain and cli_package_value project named expression and package views and located diagnostics. |
| forma_watch | 3,951 | forma_params, forma_edit | Design watch | cli_recheck, cli_checker_poll and cli_scrub_fold own retained walk keys, pending jobs and checked snapshots. |
| forma_server | 5,904 | forma_watch, forma_view, forma_emit | Design server | cli_forma_serve_run consumes protocol frames. Issue one journal, worker or file request at a time and publish revisioned replies. |
| command | 2,648 | driver, snapshot, edits, symbols, gallery, vocabulary, forma_server, native, proof, agent, projection | Command | cli_main_begin, cli_main_request and cli_main_complete drive one command. cli_build_begin and cli_build_complete retain build state through publication. See command/README.md for the stream and loan order. |
| preflight_cases | 3,797 | targets | Fixture | test_cli_preflight_cases_* replays provider, dependency and remedy cases through cli_preflight against the indicated K entry points. The harness keeps the Rust assertions. |
| component_cases | 4,024 | driver | Fixture | test_cli_component_cases_* replays component plans and lifetime traces through cli_compile_at_tier against the indicated K entry points. The harness keeps the Rust assertions. |
| runtime_cases | 3,964 | driver | Fixture | test_cli_runtime_cases_* replays runner commands, behavior and call values over cli_compile plans against the indicated K entry points. The harness keeps the Rust assertions. |
| vnext_cases | 4,149 | driver, edits | Fixture | test_cli_vnext_cases_* replays new grammar, preview and check reports through cli_compile and cli_check_path against the indicated K entry points. The harness keeps the Rust assertions. |
| diag_cases | 3,946 | driver, edits | Fixture | test_cli_diag_cases_* replays ordered compile failures and locations through cli_compile_path_all against the indicated K entry points. The harness keeps the Rust assertions. |
| warning_cases | 4,048 | command | Fixture | test_cli_warning_cases_* replays warning order, scope and depth through cli_compile_warned and cli_build_begin against the indicated K entry points. The harness keeps the Rust assertions. |
| style_cases | 4,643 | driver | Fixture | test_cli_style_cases_* replays style rows and scheme tokens through cli_compile against the indicated K entry points. The harness keeps the Rust assertions. |
| layout_cases | 3,921 | driver | Fixture | test_cli_layout_cases_* replays layout and binding plans through cli_compile and cli_compute_layout against the indicated K entry points. The harness keeps the Rust assertions. |
| media_cases | 4,038 | driver | Fixture | test_cli_media_cases_* replays media, text and vector rendering plans through cli_compile against the indicated K entry points. The harness keeps the Rust assertions. |
| route_cases | 3,922 | driver | Fixture | test_cli_route_cases_* replays window, navigation and route entries through cli_compile_path against the indicated K entry points. The harness keeps the Rust assertions. |
| list_cases | 4,126 | driver | Fixture | test_cli_list_cases_* replays list and row state over cli_compile plans against the indicated K entry points. The harness keeps the Rust assertions. |
| control_cases | 3,706 | driver | Fixture | test_cli_control_cases_* replays element, anatomy and accessibility cases through cli_compile against the indicated K entry points. The harness keeps the Rust assertions. |
| motion_cases | 2,579 | driver | Fixture | test_cli_motion_cases_* replays timeline, time formatting and resource updates over cli_compile plans against the indicated K entry points. The harness keeps the Rust assertions. |
| corpus_cases | 3,347 | command | Fixture | test_cli_corpus_cases_* replays cross-feature corpus and regression fixtures through cli_main_begin and cli_compile_path against the indicated K entry points. The harness keeps the Rust assertions. |
