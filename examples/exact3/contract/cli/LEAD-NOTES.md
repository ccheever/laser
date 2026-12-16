# Contract CLI integration notes

[SEAMS.tsv](SEAMS.tsv) tracks CLI-owned boundaries. [NEEDS.md](NEEDS.md)
lists the providers outside this crate. At merge 566a11f06f the group
ledgers list 96 partial rows covering 49,276 assigned lines. This
includes the newly integrated group ledgers. The earlier resolver and
workspace snapshot had 38 partial rows covering 21,033 lines, up from
26 covering 17,387 lines. The coordinator can track the adopted 402-line
grant row. Projection's tests_decl and profiles' control_roles have left
the waiting list. The assignment
counts the final empty segment in each file. A row is counted once per
relevant seam, so adding the seam totals would double count work.

`published` means a tested implementation is available. `adopted` means
a consumer uses it under comparison. Waiting paths and sizes preserve
the initial scope for the coordinator. Current row status comes from
the group ledgers. Every path below is relative to contract/cli.

## Integration at 643e171b76

Merge 96f768aed2 contains the integration tip as its second parent.
The six reported command files were already restored at 1087b7901e.
All 42 formerly conflicted paths and all 37 open group trees match
643e171b76. A trial merge from that tip to 94b11519f9 produced exactly
the lead tree. The independent lanes remain the sole writers of their
groups, including evidence. Run their checks in scratch.

Session's 391-line src/session.rs advanced from rung 1 to rung 2
in its owner's ledger. Totals across 372 files remain 44 complete
sources, 130 partial files, 175 replayed tests and 23 untouched tests.

| Rung | Files | Assigned Rust lines |
|---|---:|---:|
| 0 | 45 | 19,045 |
| 1 | 34 | 15,416 |
| 2 | 290 | 132,031 |
| 3 | 3 | 2,030 |
| 4 | 0 | 0 |

The new render driver builds paged quote, diagnostic cap and diff
functions alongside its original libraries. The combined Cargo check
now selects the staged render adapter. It checks the source directory
of each contributing group, compares both render modules byte for
byte and requires the wide library and bindings before installing.
Running the old driver alone would miss the paged functions.

## Integration at 2eb275736a

The earlier lead snapshot dd0ada13d6 and this integration independently
ported six groups. All 42 conflicted paths and the six full directories
now match the integration side. GROUPS.tsv returns the overlapping
groups to their independent writers. The coverage below counts only
the merged ledgers. No group evidence was combined by hand.

The merged ledgers have 44 complete sources, 130 partial rows,
175 replayed test files and 23 untouched test files. The partial
rows span 72,673 assigned lines. The three rung 3 rows are snapshot
tests. The crate has not reached rung 3.

| Rung | Files | Assigned Rust lines |
|---|---:|---:|
| 0 | 45 | 19,045 |
| 1 | 35 | 15,807 |
| 2 | 289 | 131,640 |
| 3 | 3 | 2,030 |
| 4 | 0 | 0 |

The independent group commits are 5e22de29f2 for command, 165d71558e
for component_cases, 8b6adf1f30 for forma_server, 866744a68c for
preflight_cases, 7a016f03b7 for runtime_cases and 349b5b4842 for
vnext_cases. The watch lane arrived with e28935d268. Its separate
work supersedes the lead's scratch experiments.

### Forma server handoff

The lead ledger still held this group at the time of the merge.
The group lane already had an independent implementation. The
group's own files remain intact. The following table preserves
the status and notes from both writers for each of the nine paths.
The lead column is historical. The two line counts in the original
records differ by one because the assignment includes the final
empty segment. Both versions use the same Rust files.

| Rust path under contract/cli | Group lane at 8b6adf1f30 | Lead at dd0ada13d6 |
|---|---|---|
| `src/forma.rs` | partial, rung 2. K dispatches and parses local designs and modes. K formats and selects SVGs and diagnostics and writes summaries and eval lines. Rust retains params_of and fold_with and icon Home and compile results and IR JSON plus std::fs and stdout. | partial, rung 2. K owns argv and delegate selection, associated designs, mode and output policy, admission and diagnostics. Compilation, package folding and evaluation are provider calls. Final IR assembly and evaluation line formatting remain under verification. |
| `src/forma_serve.rs` | partial, rung 2. K owns framing and routing and SHA256 plus revision and journal decisions and the client and inverse arenas. Rust retains the watcher and snapshots and method JSON and journal validation plus std::fs and process locks. | complete, rung 2. K sequences lock, snapshot, recovery, read and write operations, retains history and constructs the wire reply. File and provider operations return completions. No live CLI adapter yet. |
| `tests/it/forma_cli.rs` | replayed, rung 1. Seven binary cases plus three direct imports. K parses each input design and the edited result. Rust imports CSS and JSON and applies and compiles the edits. | replayed, rung 2. Replay captured argv, files and design choices. Compiler and evaluator results enter through provider boundaries. |
| `tests/it/forma_serve.rs` | replayed, rung 1. All 22 cases enter K through the adapter. Rust still supplies method results. | replayed, rung 2. Replay recorded arguments, inputs and messages. Compare full frames using original provider fields, including events. Crash has no reply. |
| `tests/it/forma_serve_base.rs` | replayed, rung 1. Four cases use K in the server. The fifth feeds three K-parsed designs to stock check_design. Rust retains the vocabulary and semantic check. | replayed, rung 2. Replay recorded arguments, inputs and messages. Compare full frames using original provider fields, including events. Crash has no reply. |
| `tests/it/forma_serve_contract.rs` | replayed, rung 1. All 8 cases enter K through the adapter. Rust still supplies method results. | replayed, rung 2. Replay recorded arguments, inputs and messages. Compare full frames using original provider fields, including events. Crash has no reply. |
| `tests/it/forma_serve_rows.rs` | replayed, rung 1. All 16 cases enter K through the adapter. Rust still supplies method results. | replayed, rung 2. Replay recorded arguments, inputs and messages. Compare full frames using original provider fields, including events. Crash has no reply. |
| `tests/it/forma_serve_shadow_columns.rs` | replayed, rung 1. All 6 cases enter K through the adapter. Rust still supplies method results. | replayed, rung 2. Replay recorded arguments, inputs and messages. Compare full frames using original provider fields, including events. Crash has no reply. |
| `tests/it/forma_serve_slots.rs` | replayed, rung 1. Ten server cases and two native timing cases. K indexes slot chains and selects reachable chains. Rust provides folded values and checks the selected rows. | replayed, rung 2. Replay recorded arguments, inputs and messages. Compare full frames using original provider fields, including events. Crash has no reply. |

The group can retrieve the lead implementations of startup, commit,
recovery, parent directory publication, snapshot checking, read and
transaction sequencing and the joined stream tests from the first
parent at dd0ada13d6. These use a different input layout. Keep the
group's host bindings and compare individual operations before adoption.
The earlier lead result at 73b61bddb1 was 3,828 comparisons per target,
749 refusals from 760 seeded changes and eleven explained equivalents.
The later presentation probe found a gap in space handling in its test
inputs. The lead added a trailing space before this merge.

## Integration at 566a11f06f

The grants and render lanes own their evidence. This merge retained
both files byte for byte from 9103dc16d5. Run the combined comparison
in a scratch copy of the merged tree and retain its lead-evidence.json
at the crate root. Leave individual group results in scratch and report
any findings here. The incoming grants integration reported exit 101
on both suites with no difference in failed test names. The incoming
render evidence listed no failed steps.

The combined Cargo run at 566a11f06f joined render, paths, agent
and grants. Both stock and adapted runs had 2,275 passing CLI tests,
116 failures and four ignored. All 69 required cases and all 19
exact-agent-mcp cases passed on each side. The two failure sets
and all 116 panic locations matched. The first message differed
only in the measured duration at forma_rows_check.rs line 478.
Both suite exits were 101. Keep the two failures visible in the
lead evidence. At 534d2ba39d the next merge left CLI sources intact.

### Render lane follow-up

The scratch run of `./check.sh --lead` at 566a11f06f failed at
`render/oracle/cases.py` during `cases_capture`. The unmodified
`unsaved::run` in the assembled cases.rs line 474 unwrapped a
BrokenPipe on stdin. The last captured reply was the duplicate
`symbols app.contract --stdin --stdin` refusal. The next invocation
in the source is `build app.contract --stdin --stdin`, which can
exit before reading the offered text. The harness must still check
exit code 2 and its response. The five adapter controls all refused
the changed implementations. No render sources or evidence in this
branch were edited to address the subprocess failure.

An independent retry of the unchanged `./render/check.sh --group`
in a second scratch tree passed. It recorded 218 vectors. All 190
format and 28 editor checks passed on native and Wasm. The original
combined run retained render exit 1. Shared, paths, agent and grants
each exited 0. The suite failures remain recorded in
[lead-evidence.json](lead-evidence.json). The aggregate covers the
four joined adapters. It lists 41 separate drivers as pending.

The run at 60d6e75719 failed at the same write. Its last captured
reply was `symbols app.contract --name --stdin`. The next call this
time was the duplicate `symbols` refusal. This puts the race at the
pinned unsaved.rs line 27 in two different invocations. The render
observer can supply the same stdin bytes through a prefilled file
for the invalid invocations, retaining all original arguments,
status assertions, captured input and reply comparisons. The
original Rust integration tests must continue to run unchanged.

The second combined run at 60d6e75719 exited 1. Its stock suite
passed 2,275 cases, failed 116 and ignored four. The adapter passed
2,276, failed 115 and ignored four. All 115 adapter failures shared
the stock test names and panic locations. The one stock-only failure
was `forma_rows_check::a_worst_case_write_is_checked_within_the_budget`.
The breaking write took 12.098611 ms at forma_rows_check.rs line 478.
The assertion requires less than 10 ms. The same test failed on both
sides of the previous run. Both suites passed all 69 required cases
and all 19 exact-agent-mcp tests. Each Cargo invocation exited 101.
The shared, paths, agent and grants checks passed. Render failed during
capture as described above. The combined evidence retains both failures.

## Published interfaces

At f81c6e78ee all 67 requested interfaces are available. There are 50
published entries and 17 with observed adoption. These counts include
eight consumer files from web and host/tui-stub. Use
`python3 -B oracle/seams.py` to validate the assigned sizes and
record names. Neither publication nor adoption alone marks a source
file complete.

## Dependencies at 9103dc16d5

For module-schema use the updated oracle order with the contract
module and the producer's vendor/toml/diagnostic.lsrk. The filesystem
order now includes visit_tests. The shared style projection includes
relative measurements. The lower CLI consumer adds checked, builder,
records, rows, tables and effects_ops as siblings. Keep all twenty
verified modules together. Pass eight words per node to
cl_cli_row_controls. See [the fixture discrepancy](NEEDS.md).

## Provider changes at aa4e82d684

* For forma_export, forma_gen, forma_import, forma_import_css and surface
  import [fs_pins.lsrk](vendor/filesystem/shared/fs_pins.lsrk).
  Keep the request sequence, path and payload store and pin rows alive
  together. Issue `fs_pin_begin` before an OS operation, pass its
  completion to `fs_pin_finish`, and use `fs_pin_surface` for the
  chosen row. The original workspace directory service remains separate.
* For map, omitted_sites, selection_sites, style_sites and surface
  use [cli_sites.lsrk](vendor/contract/lower/shared/cli_sites.lsrk)
  with consumer/sites_ops.lsrk and consumer/document.lsrk under
  vendor/contract/lower. This is the lower owner's exact dependency.
  Use the original span table and generation through publication.
  Append nodes, styles and links before calling `cl_cli_sites_publish`.
  Check the plan ID with `cl_cli_sites_find` before any lookup.
* For retained file equality stage
  [equality.lsrk](vendor/contract/syntax/shared/equality.lsrk)
  with the adjacent syntax document.lsrk. This version adds authored
  traversal. Call `cs_file_cleared_equal` on both live stores.
  Keep a single record definition in each build.
* For ordinary, paged and account collection output see
  [plan.lsrk](vendor/plan/shared/plan.lsrk) and its sibling records.
  Read access to a complete EXCL frame is exercised separately by
  the plan owner's generated projection in corpus_cases.

## Group handoff

Eleven groups are done through rung 2. All 37 open groups now have
their own implementation, checker and coverage ledger. No group
remains unstaffed. The integration branch includes command,
component_cases, forma_server, preflight_cases, runtime_cases and
vnext_cases from the group lanes. Their ledgers and evidence now
govern those areas. The watch lane owns forma_watch.
Use [GROUPS.tsv](GROUPS.tsv) for assignment and [PLAN.md](PLAN.md)
for the interface and release rules. A directory containing only
coverage.csv has no implementation yet. Keep ownership of the
listed Rust rows in that ledger. A missing dependency can use a
documented stand-in until its owner publishes it.

Import the [frozen records](EXPORTS.md#frozen-records-for-every-group)
from the contents of shared/shared.lsrk. The file is the same schema
the earlier groups imported from the root. Use [SEAMS.tsv](SEAMS.tsv)
for cross-group operations still holding up concrete coverage rows.
The index counts each row once per operation, regardless of how many
layouts that operation uses. Most bindings are described below.

For render, keep using render/check.sh. Its driver and Rust adapter
are in the crate-level oracle directory. Coordinate any edits there
with the lead. The agent and grants drivers remain in their group
directories. All three join paths in the aggregate adapter. Each
group can run its standalone check before joining.

For every diagnostic producer, stage `shared.lsrk` and
`shared/diagnostics.lsrk` as siblings. Import `CliCompileError` from
the former and `CliDiagnosticBatch` and the functions from the latter.
See [EXPORTS.md](EXPORTS.md) for all field and failure rules. Begin with
`var rows: Arena[CliCompileError]=arena_new(0)` and
`let batch=cli_diagnostics(rows,limit)`. Construct with
`cli_diagnostic`, call `cli_diagnostic_push(edit rows:, batch:, row:)`
in encounter order and return capacity failure before publication if
it fails. Use `cli_diagnostic_write` only at the host boundary.
The Rust comparison must reject both an omitted operation and a changed
ID, independently of any function-entry bypass.

For consumers of parsed files, stage
`vendor/contract/syntax/shared/document.lsrk`. Use `cs_ast_open`,
`cs_file_add` and `cs_file_collect` when assembling the parser results.
For existing rows, publish with `cs_file_publish`. Read the root via
`cs_file_read`, obtain diagnostics with `cs_file_error` and traverse
`cs_statement_children` in authored order. Use the same live document
for expansion. The producer still needs the remaining grammar and
normalization from arbitrary source.

For the matching check, stage `vendor/contract/types/shared/checked.lsrk`.
Use `ct_checked_create` with that generation and root. Keep the
expansion and inferred types alive. Record occurrences and scope via
`ct_checked_edit`, preserve reporting order with `ct_checked_refuse`,
then `ct_checked_seal`. Read only after `ct_checked_find` returns the
expected generation and root. A success has status 2. Use
`ct_checked_release` after the last borrower. The checker still has to
produce the facts for these calls.

## grants

`src/grants.rs` uses that sequence in `publish_warnings.lsrk`.
Replace the Rust schedule loop, selection of call, path, span and error
ID, suppression and pushes into a warning vector with one
`cli_grant_publish` call. Convert the eight output words as shown in
`oracle/adapter/grants.rs`. The first six are the shared record and the
last two index message bytes. The seventh and eighth words belong to
the message table. Select them by message ID. `cli_grant_walk` in
`walk_statements.lsrk` orders the syntax loan. Pass root count and
exclusive child ends in breadth-first row order. The directory iterator
handles are indexed by K's depth. Rust executes the requested host
operations. See `oracle/app.py` for both skipped and replaced calls.

## assertions

Use the lower provider selection at aa4e82d684 for src/assert_scenarios.rs
and src/route_pages.rs. Stage vendor/contract/lower/types.lsrk, the
cli_plan and cli_app files in its shared directory, consumer/lower_ops.lsrk
and vendor/base/fields.lsrk. Use `cl_cli_plan_begin`, `cl_cli_plan_reply`,
`cl_cli_plan_finish` and `cl_cli_plan_find` for wrapper compilation.
Use `cl_cli_eval_begin` for the preset and `cl_cli_routes` for page fields.
Use exact-plan's shared/records.lsrk with shared/values.lsrk for values.

The group already resolves page owner collisions in
`assertions/route_pages.lsrk` through `cli_page_claim`. Retain slug
lists via `cli_page_list` and `cli_page_lease` in the page pass,
leases and payload modules. Both entries mark existing K ownership
in src/route_pages.rs. Scope and evaluated Plan payloads still gate it.

For src/vnext.rs import `shared/providers.lsrk` with
`shared/injectors.lsrk`. Use a separate bucket table populated with
`cli_link_key`. Replace providers_of.entry and push with
`cli_provide` for each component. For providedBy initialize a cursor
with `cli_provided_by`, then consume `cli_provider_next` until left
is zero. A missing row before that point invalidates the response.

For src/vnext.rs import `shared/injectors.lsrk`. Replace the
injectors_of BTreeMap with `cli_link_key` and `cli_link_bind` over
the syntax owner's interned names in declaration order. Start a
blast-radius walk at `cli_link_first` and follow next. For injectedBy
emit the component IDs returned by `cli_injected_by` directly,
including repeated declarations. Keep the existing cli_link_index and
cli_link_query for byte loans that have no interned IDs.

For src/vnext.rs stage `shared/provenance.lsrk` with
shared/source_table.lsrk, paths/workspace_policy.lsrk and
vendor/base/text.lsrk. Replace ProvenanceCtx construction and
attach_span with `cli_provenance_begin` and `cli_provenance_attach`.
Replace file_for with `cli_provenance_name` on the two resolved path
loans. Emit no file member when the location has an absent path.

For src/assert_scenarios.rs import `shared/scenario_scope.lsrk`.
Replace PureScope's slot, derive, executable, cut, param and store with
`cli_scenario_dispatch` using the six tags in EXPORTS.md. Supply the
same slot and derive arenas as PureScenario. Map the returned fault
code, index and pc directly to the evaluator's Trap. A write during
an action must leave other reads on the prior slot snapshot.

For src/assert_scenarios.rs import `shared/scenario.lsrk`. Replace
PureScenario::boot's vectors with `cli_scenario_new` and two arenas
filled by `cli_scenario_add`. Use `cli_scenario_find` for slot and
derive lookups. Replace the act clone and rollback with
`cli_scenario_action`, then `cli_scenario_recompute` after the VM
and write checks. Run `cli_scenario_next` and `cli_scenario_derived`
until complete and publish both tables via `cli_scenario_publish`.
Discard a failed boot. The plan and evaluator supply typed values.

Use `shared/pure_cache.lsrk` for `PureAssertScope::derive_cache`
in `src/vnext.rs` and `src/route_pages.rs`. Replace the Rust payload
vector and dense cache transport for this path with an arena of
`CliPureMemo`. Probe with `cli_pure_cached` before borrowing code.
Call `cli_pure_probe` on a miss and `cli_pure_complete` after the VM
returns. Never publish a failed result. Keep the plan lease alive.

In `src/vnext.rs` and `src/route_pages.rs` import
`shared/pure_scope.lsrk`. Replace `PureAssertScope::new` with
`cli_pure_new`. Feed the slot name, initial code or absent ID and
program counter into `cli_pure_slot`. A slot request uses a fresh
cache. For derives use `cli_pure_derive` with the current cache. On
status 1 return the malformed trap with the supplied program counter.
Execution and typed values still need the evaluator and plan leases.

Import `shared/source_table.lsrk`. In `src/vnext.rs`, replace `srcs.resolve` by
`cli_source_resolve` before serializing the query's error. It changes
the primary file even when the previous diagnostic had a file.

Import `CliCompileCx` from `shared.lsrk` and the overlay operations from
`shared/context.lsrk`. In `src/vnext.rs`, wire requests 4 and 5 of
`cli_why_step` to `cli_held_contract_text` with the canonical key and
then the authored path. Use the same overlay store for recovery on
requests 9 to 12. Do not retry the authored lookup on a canonical hit.

In `src/assert_scenarios.rs`, replace the `assert_err` construction at
the refusal return of `oracle/adapter/turns.rs` with a one-row batch.
Use the ID and message returned by `cli_turn_error` and the failing
step span. In `src/vnext.rs`, replace the push in
`oracle/adapter/asserts.rs` at operation 4 of `cli_assert_step`.
For `src/route_pages.rs`, append `cli_pages_diagnostic` results at
operation 10 of `cli_pages_step`. Keep the prior order of lowering
errors, trap details and table errors. The wrapper, checker, evaluator
and query data are still required.

## publish

For src/reach.rs stage Plan semantics and the lower dataset grammar
with shared/oracle/stage_hatches.py. Import `shared/hatch_rows.lsrk`
for operation 3. Replace native::hatch_rows by `cli_hatch_begin`
with all=true for the list spelling. For each object entry require
an array and call `cli_hatch_platform` for each named platform.
Propagate invalid or duplicate names through the original diagnostic
strings. Use `cli_hatch_add` with lexical ranks and lend the completed
ordered rows to Plan.add_hatch. Do not publish a prefix on refusal.

For src/reach.rs import `shared/auth_build.lsrk` for operations 1
and 2 of cli_reach_next. Call `cli_auth_begin` even for undeclared
input. Use `cli_auth_reply` with the parsed secret, missing marker
or malformed flag. Op 4 emits app-manifest at the input path.
For op 0 use `cli_auth_required` on the first partition and
account-call spans. For op 3 pass each lower header and valid_secret
result to `cli_auth_header`. On result 2 request cli_kept_names
once, reply and retry that header. Append each result 1 as an
app-auth-source-secret diagnostic. Resume the outer loop only when
the diagnostic batch is empty. The auth reader and header provider
must still supply the input leases.

For src/reach.rs import `shared/manifest_rows.lsrk`. Put
`cli_manifest_keep` between the app.json reader and cli_reach_next.
Keep the row even for undeclared input. Use `cli_manifest_declared`
to obtain the optional argument of the auth operation and
`cli_manifest_document` when committing a rewritten document.
Use the same identity and name leases for the Plan update. This
replaces the Rust Manifest projection in the callback loop.

For src/reach.rs the Plan owner now supplies
`vendor/plan/shared/records.lsrk`, `tables.lsrk` and `plan.lsrk`.
Use `plan_open` on the leased plan, apply `plan_edit_add_hatch` and
the face and module edits before `plan_admit` and `plan_save`.
Do not release the text, code or byte pools before encoding.

For src/publication.rs import `shared/transaction.lsrk` with
publication_steps from shared/oracle/stage_publish.py. Replace the
Rust Transaction and cursor loop with `cli_transaction_begin` on a
session-private cursor and `cli_transaction_step` on each completion.
Pass the private artifact arena and the sorted lock count. Keep the
existing operation numbers and filesystem requests. Use
tx.recovery_failed to append recovery diagnostics and tx.committed
to distinguish cleanup from rollback. Keep the slot arena alive until
the final release. The OS shim still executes the requested I/O.

For src/publication.rs import `shared/publication_slots.lsrk`.
Replace Transaction::slot with `cli_slot_path` and resolve beside=true
by replacing the output's last component. Store the two directory
leases returned by open_slots via `cli_slot_open`. Use both absent
sentinels only for NotFound. For restoration use `cli_slot_find`
and a borrowed row. At removal call `cli_slot_take` once before
returning the directory handles to the filesystem owner.

For src/publication.rs stage the unchanged publish functions using
shared/oracle/stage_publish.py and import `shared/artifacts.lsrk`.
Convert cli_publish_decode output directly through `cli_artifact_add`
with absolute_file's canonical result and the slot spelling. Use
`cli_artifact_metadata` on operation 26, `cli_artifact_find` for
a path lookup and `cli_artifact_flags` wherever the Rust flags
helper feeds cli_publish_journal or cli_publish_restore. This
replaces Vec<Artifact>. Preserve the separate sorted lock table.

For src/surface.rs import `shared/declarations.lsrk` and replace the
declaration conversion with `cli_declarations_get` on a completed
turn. Read replay and widget_sources from the committed
CliPublicationDeclarations at turn.result. A stage 0 omission needs
no serialization. Stage 3 propagates the producer error.

In src/surface.rs use `cli_map_find` from `shared/source_map.lsrk`
to obtain the immutable sites, graph and snapshot for declarations.
Hold that map until both the declarations and Plan shape are converted.

Use the shared/diagnostics.lsrk batch for src/surface.rs read and
plan validation failures. Leave the map and Plan leases live through
conversion of the diagnostic's location.

Import `shared/source_table.lsrk`. In `src/reach.rs` pass the same source table to
`check_build` for package and manifest locations. Use `cli_source_unit`
by source ID for the path and origin. Auth checks still belong to the
manifest producer.

Replace the `refused` closure in `src/reach.rs` and the equivalent
`oracle/adapter/reach.rs` allocation with a one-row batch. Pass the
app phase, K-selected ID and message, default span, manifest path and
empty related list. For `src/publication.rs` replace `output_error` at
each failed completion with the K-selected output path and error text.
Keep the first failure while continuing the rollback requests. For journal
failures retain the producer's error and use the transaction cursor.
The published auth and hatch operations above consume the resulting
manifest and Plan loans.

## proof

For src/lean.rs replace list and its eight call sites with
`cli_list_begin` in `shared/lean_list.lsrk`. Match
`cli_list_request` to the expr, stmt or node writer on turn.next.
Return the writer's fragment or CompileError ID via `cli_list_supply`
and finish with operation 4. Propagate turn.failure without appending
a partial list. The outer emitter owns all brackets and separators.

For src/lean.rs, src/lean/components.rs and src/lean/sharing.rs import
`shared/lean_emitter.lsrk`. Replace Emitter initialization and its String
with `cli_lean_begin` and `cli_lean_append` on an Arena[u8]. Use
`cli_lean_locales` before the lowerer's records call. For a localized
call, invoke that producer only when queried is false. Use
`cli_lean_formatter` for the OnceCell and the format_used decision,
then `cli_lean_format_find` for each locale. Return only the owned suffix
on success. Keep the checker and expanded root through the last append.

In src/lean/components.rs and src/lean/sharing.rs import
`shared/compile_call.lsrk`. Replace the compiler callback selection with
`cli_compile_begin`, using 0 for compile and 2 for compile_path_source.
Return each producer result via `cli_compile_resume` and finish with
`cli_compile_warnings` before exposing the result. See EXPORTS.md for
the pending operations. The producer bodies still belong to their groups.

In src/lean/components.rs and src/lean/sharing.rs send the checked
document producer's errors through shared/diagnostics.lsrk in source
order. Keep the checked document until the writer has returned.

Import `shared/source_table.lsrk`. For `src/lean.rs` use `cli_source_unit` for source
text and home lookup after `sources::load`. Keep the table alive for
the entire emission of the checked root.

Import `CliCompileCx` from `shared.lsrk` and the overlay operations from
`shared/context.lsrk`. For `src/lean.rs`, make a fresh `cli_context_empty`
for each file build. Call `cli_contract_text` before a filesystem
read in the loader, passing the canonical and raw keys in that order.
Keep the context through `compile_path_source` and string loading.

In `src/lean.rs` replace `refuse` with a one-row batch holding the
lean phase and lean-unexpanded ID, failing span, absent file and empty
related list. For `app_root` and `read` use the original path and the
use phase. Preserve the first-error selection when resolving checked
input. The emitter still needs checked terms and its record cache.

## forma_edit

For src/forma_rows.rs and the four row tests, stage
`vendor/contract/lower/shared/cli_rows.lsrk` with consumer/rows_ops.lsrk,
types.lsrk and the base table and fields modules. Use `cl_cli_row_add`,
`cl_cli_row_find`, `cl_cli_row_styles` and `cl_cli_row_controls` on a
single generation. For src/forma_ops.rs and the set_param test stage
cli_params.lsrk with consumer/params_ops.lsrk and use
`cl_cli_params_resolve` and `cl_cli_params_fold`. The provider check is
`python3 -B oracle/lower_snapshot.py --check` from the CLI root.

For src/forma_history.rs import `shared/history_edits.lsrk`.
Replace the Rust state_edits Vec and the compare-to-revert JSON
round trip with `cli_state_edits` over the two CliHistoryRead ranges.
Keep cli_fe_order for common-border sequences. Pass their literal IDs
to `cli_state_order` with the synthetic border-*-color order key.
Use `cli_state_find` for current-state requests. Resolve before and
after only at JSON serialization or cli_revert_plan.

For src/forma_history.rs import `shared/history_read.lsrk`. In
read begin each file with `cli_history_read`. Call
`cli_history_note` for literals from the syntax owner and each
spread key. Use `cli_history_find` with spread=true for edit
refusals and false for the first literal. Reuse cli_fe_border for the
border bit and intern both zero spellings to the same numeric value.
Retain each read's rest handle for the code comparison.

For src/forma_param_lines.rs and src/forma_contract.rs import
`shared/param_lines.lsrk`. Replace word and ParamLine construction
with `cli_param_word` and `cli_param_line_add`. Build attrs via
`cli_attributes_new` and `cli_attribute_insert` from the exact syntax
ordinals. Store that list ID on the line. Use `cli_param_line_find`
for remove and the appended row ID for ContractOp::AddParam.

For src/forma_rows.rs and src/forma_contract.rs put each AtRow into
`cli_at_row_add` from `shared/at_rows.lsrk`. Use the returned arena
position as the SetRowAt payload. Replace splice's digest walk and
duplicate test and sort with `cli_at_row_order`. Use `cli_at_row_find`
for a single coordinate. Apply edits by the returned permutation
without changing operation IDs.

For src/forma_contract.rs, src/forma_rows.rs and
src/forma_param_lines.rs import `shared/contract_op.lsrk`.
Replace the Rust ContractOp value with `cli_contract_store` using
the six tag layouts in shared.lsrk. Read fields through
`cli_contract_field` and replace style and declared with
`cli_contract_declared`. Keep the AtRow and ParamLine arenas live
through the edit, including on refusal.

For src/forma_ops.rs and tests/it/forma_set_param.rs import
`shared/app_params.lsrk`. Use `cli_app_library_member` during traversal,
`cli_app_params_set` for the four params_of_in load outcomes and
`cli_app_params_find` on the same path IDs. Use `cli_app_shown` to
probe and fill the cache around the vendored lowerer's
`cl_params_shown_new` and pass the retained table to
`cl_params_shown_text`. Keep the resolved fold inputs with this row.

For `tests/it/forma_rows_bound.rs` and `tests/it/forma_rows_check.rs`
use `shared/retention.lsrk` from the retained compile path. Replace
the offer, reuse, keep, verify and return logic of `src/retained.rs`
with `cli_retention_begin`, `cli_retention_try`, `cli_retention_save`,
`cli_retention_paths`, `cli_retention_verify` and
`cli_retention_return`. Build the direct result with
`cli_retention_publish`. Report a fresh refusal through
`cli_retention_refused`. The real cleared file, checked types,
design scan and lowering row identities still come from providers.

Import `shared/source_graph.lsrk` for `src/forma_contract.rs::owned`.
Read the source and package ranges from the published graph, use
`cli_graph_find` to locate a changed path and keep the consulted and
owner ranges alive through approval. This supplies graph storage for
the five integration files. Installed package discovery and the
app-owned path and suffix tests remain with the consumer.

Use `shared/session_state.lsrk` for `src/forma_contract.rs::plan`.
Replace `CompileSession::new` with `cli_session_new`, overlay changes
with `cli_session_contract` and scope `compile_path_all` with
`cli_session_enter` and `cli_session_leave`. Pass the same session cache
to all five integration fixtures named in SEAMS.tsv. Validation and
the diagnostic payload remain the compiler's responsibility. The K
session entry does not by itself implement the compiler.

Import `shared/source_table.lsrk`. For `src/forma_contract.rs` and the five test
rows, feed the loaded path and origin from `cli_source_unit` into the
graph. Use `cli_source_find` for a changed path and
`cli_source_resolve` for validation errors after compiling an edit.

Import `CliCompileCx` from `shared.lsrk` and the overlay operations from
`shared/context.lsrk`. For `src/forma_contract.rs::plan` call
`cli_overlay_set` for every changed path, with the original spelling
and its canonical key in the same row. Add the design with
`cli_design_set`. Replace the replay mutation with
`cli_advance_design_text`, rejecting an unmatched key. Carry this loan
through the path compiler in all five assigned integration files,
including calls to retention_build and compile_path_source_all.

In `src/forma_contract.rs::plan` consume the session's diagnostic batch
in order. Resolve each row's ID and message before applying the unread
and parameter hint predicates. Keep the span and file from that same
row. Replay the refusal path in `tests/it/forma_rows_bound.rs` after the
session and lowering providers are joined. The public history comparison
is `cli_history_compare` to avoid the agent comparator name.

## emit

The group completed src/typescript.rs and src/rust.rs independently
at this merge. The node callback below remains available to other
consumers. Its historical row is retained in the seam ledger. The
integration test in tests/it/typescript.rs remains partial.

For src/typescript.rs import `shared/ts_nodes.lsrk`. Replace
write_node's two Table callbacks by `cli_ts_plan_node` on Plan rows
and `cli_ts_checked_node` on type-owner rows. Bind the field range
and both names before calling. For tagged enums use the enum record
fields and emit empty field labels when anonymous. Store results via
`cli_ts_note`. Have cli_emit_editor read `cli_ts_lookup` in place
of serializing borrowed nodes through Rust. Use the existing -5-id
and -4 returns on output tags 7 and 8. The provider still has to
supply the checked shapes and aliases.

In src/rust.rs import
`shared/compile_call.lsrk`. Replace the compiler callback selection with
`cli_compile_begin`, using 1 for a file and 3 when collecting all diagnostics.
Return each producer result via `cli_compile_resume` and finish with
`cli_compile_warnings` before exposing the result. See EXPORTS.md for
the pending operations. The producer bodies still belong to their groups.

For src/rust.rs replace CompileCx::empty with `cli_context_empty`
in shared/context.lsrk. Use shared/source_graph.lsrk to start and seal
the source lease with `cli_graph_begin` and `cli_graph_seal`, then use
shared/source_table.lsrk for its ordered units. Publish read and
compilation failures through the diagnostic batch above.

Import `CliCompileCx` from `shared.lsrk` and the overlay operations from
`shared/context.lsrk`. For `tests/it/typescript.rs` use `cli_contract_text`
at `cli_emit_resume` request 21 and preserve the context for requests
22 through 25. Request 27 reads `cli_design_text` before a disk read.
This supplies the overlay selection required by the driver.

Supply the ordered diagnostic batch of `compile_path_source_all` before
the writer call in `tests/it/typescript.rs`. Use the first refusal's
ID and message for the unknown-handler case. The documentation-only
case and compiler driver still need separate evidence.

## profiles

Import `CliCompileCx` from `shared.lsrk` and the overlay operations from
`shared/context.lsrk`. For `tests/it/control_roles.rs`, create a fresh
`cli_context_empty` for the watched compile and use
`cli_contract_text` before reading the entry for request 25.
Pass the returned source ID to the warned compiler.

Replace the Rust warning push in `oracle/adapter/run.rs` with the
diagnostic constructor and append the lowering warnings in their
original order. Keep warning and fatal lists separate when calling
`compile_path_all_warned` for `tests/it/control_roles.rs`. Replay all
12 inputs once the design-row producer is available.

## session

For src/retained.rs and src/session.rs import
`shared/kept_rows.lsrk`. In keep form `cli_kept_capture` from the
checked type and expansion leases and capture.design_scan.
Pass the cleared file and strings IDs to `cli_kept_save`. Reuse via
`cli_kept_reuse` after the design parse loop. Return its types and
expansion handles directly and lend the scan through offered_scan.
Keep the earlier lease on a save refusal. Structural equality and
clearing still require the syntax owner's full file.

Use `cli_kept_checked` before save to borrow the sealed result of
`ct_checked_find` for the live `cs_file_read` root. Stage the two
owner modules as document.lsrk and checked.lsrk. Allocate a common
fresh generation per parse and check, including after any edit.

For src/cache.rs, src/cx.rs and src/session.rs import
`shared/cache_tables.lsrk`. Put `cli_cache_owner` in the session and
lend its ID through CompileCx. Call `cli_cache_reserve` per table
before the first lookup. Preserve cache_loan's content lookup and
`cli_cache_transfer`. For files apply its returned slot and spill to
`cli_cache_apply` with promote=true for a hit with a swap. On a
clean miss use `cli_cache_file` with the syntax owner's two handles.
For designs and data use `cli_cache_handle` on publication. Read hits
via `cli_cache_find`, then remap a borrowed file copy. Pair table clear
with `cli_cache_release`. This replaces the three Rust Arc vectors.
File, summary and design owners still have to supply those leases.

For src/session.rs import `shared/with_context.lsrk`. Use
`cli_call_new` to allocate a call, `cli_call_open` for the
with_cx entry and `cli_call_resume` for its return. The staged session
callbacks come from session/callbacks.lsrk. In a combined join keep a
single copy of cli_session_resume. Do not separately copy the design
overlay on return. The active row stays live across graph continuation.

For src/cx.rs and src/session.rs use `cli_policy_find` from
`shared/policy_config.lsrk` to resolve a verified root and both
limits to the policy ID expected by `cli_session_policy`. Pass
the same policy arena to `cli_session_enter`.

For src/session.rs use `cli_overlays_replace` in
`shared/overlays.lsrk` for set_contract_overlays and pass an empty
input arena for clear. In src/cx.rs keep using the old store through
`cli_contract_text` until the new session store is committed. Never
reuse a store ID held by a live context, even a context with no rows.

For src/session.rs and src/cx.rs use `shared/active_policy.lsrk` for
policy-backed source and data reads. Select the active row at cx.policy
from `cli_session_enter`. Replace per-read budget calculation and
total_read_bytes writes with `cli_policy_request` and
`cli_policy_charge` on the same row. Keep the active arena live through
the nested call. Start a fresh allowance for the next compilation.

For src/retained.rs and src/session.rs use `shared/retention.lsrk`.
Replace the optional Kept storage with `Arena[CliKept]`. Pass the
offered index to `cli_retention_begin`, then use `cli_retention_try`
and `cli_retention_save` for consume and keep. Write the observed
path list with `cli_retention_paths`. On verification supply interned
witnesses to `cli_retention_verify` or call `cli_retention_refused`.
Use `cli_retention_return` to replace the offer and
`cli_retention_publish` for the public check.

In src/session.rs import
`shared/compile_call.lsrk`. Replace the compiler callback selection with
`cli_compile_begin`, using 1 for a path, 3 for all errors and 5 for warnings.
Return each producer result via `cli_compile_resume` and finish with
`cli_compile_warnings` before exposing the result. See EXPORTS.md for
the pending operations. The producer bodies still belong to their groups.

For src/cx.rs and src/session.rs use shared/context.lsrk for both
sides of the overlay map. Insert with `cli_overlay_set` and replace
the BTreeMap reads with `cli_contract_text` for the canonical and raw
keys. In src/retained.rs call `cli_verification_edit` against the
context before selecting the verification path. Route src/session.rs
and src/retained.rs errors through the diagnostic batch above.

Stage `shared/session_state.lsrk` with `shared/context.lsrk` and
`shared.lsrk`. In `src/session.rs`, replace `new`, `set_workspace_policy`,
`set_contract_overlay`, `clear_contract_overlays` and `set_design_overlay`
with `cli_session_new`, `cli_session_policy`, `cli_session_contract`,
`cli_session_clear` and `cli_session_design`. For `with_cx`, use
`cli_session_enter` before invoking the compiler, including for a
cached compile. After the operation returns, call `cli_session_leave`
even on a compile refusal. Discard a trapped attempt. The caller still
supplies the content-addressed cache and observed-path list.

Import `shared/context.lsrk` for cx.rs. Replace `empty` with
`cli_context_empty`, both Contract lookups with
`cli_held_contract_text` and `cli_contract_text`, the design presence
and read checks with `cli_design_text`, replay with
`cli_advance_design_text` and capture matching with
`cli_verification_edit`. The mutable cache and policy root still need
their owning providers. Never reuse a cleared store ID while its
overlay log is live.

## graph

Use `shared/source_graph.lsrk` in `src/sources/tail.rs`. Replace the
root and list snapshots in `tail_with_design` with `cli_graph_begin`.
Append packages even for aliases. Run `cli_graph_owner` for package
icons before checking existence. For each icon pass its path, origin
or absent ID and the metadata response to `cli_graph_icon`. Append
other consultations in Rust order and call `cli_graph_manifests`
last. Publish with `cli_graph_seal`. A partial load keeps its inputs
and errors. Abort on arena exhaustion.

Use `shared/source_table.lsrk` for the five correlated source columns
in `src/sources.rs`. Call `cli_source_table` once per load and append
each `CliSourceUnit` in source-ID order with `cli_source_append`.
Use `cli_source_unit` for path, home and digest reads,
`cli_source_resolve` for the primary and related locations, and
`cli_source_relocate` for the final commit of the path vector. The
first matching captured or canonical prefix must still come from the
relocation walk. Preserve every column until the last consumer returns.

## bake

For src/bake/tree.rs stage builder_wire.lsrk and bake_wire.lsrk as in
shared/oracle/stage_builder.py and stage_bake.py. Use
`shared/builder_index.lsrk` for the revised kind 12. Create with
`cli_indexed_builder` and call `cli_index_build` on a fresh binary loan
using tree_loan.rs input. Retain the successful prefix as the sole
index. Use `cli_index_query` with 0 for children, 1 for owned slots and
2 for Each before requesting a frame. The old three handles drop out.

The 03cc742837 import adds the exact-plan compound store. Use
`vendor/plan/shared/records.lsrk` with `values.lsrk` for the
`plan_value_retain` and `plan_value_release` calls behind memo, cache
and frame IDs. Keep the slots and cells beside the plan. Read
`PlanCode` ranges with the table owner. For src/bake/tree.rs import
`vendor/kernel/style/shared/linked/theme.lsrk` and call `ks_theme_new`,
`ks_theme_bind`, `ks_theme_find` and `ks_theme_restore`. Restore on
failure as well as success and retain both tables through restore.

For src/bake/tree.rs and src/bake/mod.rs, replace the Rust Vec of
operations with a K arena of `KsStyleOp` from the style owner's
`style_tree.lsrk` module. Import `shared/builder_ops.lsrk`. Put
`cli_ops_begin` on the builder.ops handle. Use `cli_ops_push` for
CreateView, SetProp, SetStyle, SetChildren and AttachRoot, retaining
the child and patch loans. `cli_ops_last` searches by view. Pass the
prefix returned by `cli_ops_write` and the matching children to
`ks_style_tree_apply`. Publish the resulting columns only on status
zero. See the joined builder_ops_test.lsrk for the call order.

For src/bake/mod.rs import `shared/bake_catalog.lsrk` with the bake
wire module used below. Store a `CliCatalogSession` at the revised kind
9 boundary. `cli_catalog_session` preserves resources and eval and takes
a single catalog ID. Replace construction of the four flag arrays with
`cli_catalog_publish` into a fresh kind 0 binary loan. On success retain
only the returned prefix, then use `cli_catalog_find` for the session
and `cli_catalog_flags` by resource ID. No changes to the v1 layouts.

For src/bake/mod.rs and src/bake/tree.rs, stage bake_wire.lsrk and
text.lsrk as in shared/oracle/stage_bake.py and import
`shared/bake_memo.lsrk`. Put `cli_memo_pair(table:,values:)` on the
existing evaluator's cached_derives row. The first ID identifies a
binary row with an eight-byte header and four bytes per derive. The second ID identifies a private list of
owner Value row IDs. Use `cli_memo_reset` at boot and round changes,
`cli_memo_find` for lookups and `cli_memo_save` only after successful
evaluation. This replaces the Rust payload vector indexed by handles.

The e8e8008207 join already uses the group’s K indexes in
`bake/members.lsrk` for children and slots and `bake/view_index.lsrk`
for key lookup. Keep those implementations and the fixed and text
callbacks in `bake/layout.lsrk` and `bake/text_leaf.lsrk`. The latter
uses `ks_pt_measure`. The inherited style read remains in NEEDS.
These adoptions cover operations in tree.rs and layout.rs. Neither
enclosing row is complete.

For mod.rs and tree.rs import `KsStyleOp` from `vendor/kernel/style/types.lsrk`
and stage the owner's `shared/linked/tree.lsrk` for
`KsTreeBatch`, `ks_style_op_set` and `ks_style_tree_apply`.
Use `vendor/data/seam/shared/data.lsrk` for `seam_data_store`,
`seam_data_seed`, `seam_data_read`, `seam_data_dispatch` and
`seam_data_complete` in boot and refresh. For layout.rs use
`vendor/layout/api/shared/layout_job.lsrk` and `layout_walk.lsrk`
to start, poll, reply and publish the job, then traverse with
`la_layout_walk` and `la_layout_next`. The sibling frames and solvers
modules retain the call stack. Keep the existing K leaf measurements
as callbacks. Typed Plan Value and Code leases remain outstanding.

For `src/bake/mod.rs` import `shared/baked_session.lsrk`. Put the
session in `cli_baked_add` and locate it with `cli_baked_find`.
Replace the viewport, time and root font mutations with
`cli_baked_set`. Replace the resource refresh loop with
`cli_refresh_begin`, one `cli_refresh_fact` per resource and
`cli_refresh_finish` before rebuilding. Invoke the data provider
on the requested index and return its error when the turn fails.

Use `shared/bake_scope.lsrk` for `src/bake/mod.rs` in the evaluator
join. Replace the Rust `BakeScope` slot, derive and component property
calls with a `CliBakeQuery` and `cli_bake_dispatch`. On an argument
request use only the returned live prefix, preserving both depth
checks. For a derive request use the supplied executable and cache
only a successful result. Route slot and region operations through
the frame lookup functions. The VM's trap and code provider remain
external.

Use `shared/view_sites.lsrk` for `src/bake/tree.rs::emit_node`. Replace
the allocation and later `sites.insert` with `cli_view_site_add` at
entry. This call includes `cli_builder_alloc`. Discard the pending
table on projection failure. In `src/bake/mod.rs` read the published
site through `cli_view_site_get`.

Stage `shared/tree_builder.lsrk` and `shared/layout_frames.lsrk`.
Replace `TreeBuilder::new` and `alloc` in `src/bake/tree.rs` with
`cli_builder_begin` and `cli_builder_alloc`. Pass the view IDs from
successful attach operations to `cli_builder_root`. In
`src/bake/mod.rs::project` call `cli_builder_publish` with the kernel
result. A failed operation must preserve the prior tree, frames,
roots, sites and journal. The kernel still owns style application.

Import `shared/bake_frames.lsrk` in the tree and evaluator joins.
In `src/bake/tree.rs`, replace pushes and pops of the four frame
variants with `cli_bake_push` and `cli_bake_pop`. Write arm slot,
component code and component value entries with `cli_binding_set`
using separate map IDs. In `src/bake/mod.rs` use
`cli_bake_owner_slot` before the root slot lookup,
`cli_bake_component_arg` before derive evaluation, and
`cli_bake_cut` for the carrier region. When evaluating an argument,
exclude its own component by setting the live prefix to the
position returned by `cli_bake_component_arg`.

In `src/bake/mod.rs` import `shared/bake_eval.lsrk`. Replace reads and
writes of the four parallel resource vectors with
`cli_bake_resource_at` and `cli_bake_resource_put`. Pass the flags and
failure tuple to the existing `cli_bake_read`. Initialize derives in
plan order with `cli_bake_derive_add`. For `BakeEval::eval_derive` and
the derive path reached by `src/bake/tree.rs`, call
`cli_bake_derive_request` after the component check. Run the returned
steps only on status 4. On success call `cli_bake_derive_save`. Refresh
with `cli_bake_derive_reset`. Component-owned results remain local to
their invocation. The VM, typed value producer and resource callbacks
are still dependencies.

Stage `shared/layout_frames.lsrk` and import `CliLayoutFrame` directly
from `shared.lsrk`. In `src/bake/layout.rs::walk_fragments`, retain
the root offsets and call `cli_layout_child` on each edge after the
layout unit conversion. Replace `frames.insert` with
`cli_view_frame_set` for mapped nodes. In `src/bake/mod.rs` use
`cli_view_frame_clear` after a successful projection and
`cli_view_frame_get` for `BakedSession::frame`. Keep the old frames
if the style operation batch fails. These calls remove the frame
map from Rust. The layout solver and kernel providers in NEEDS.md
remain necessary.

## locations

For src/selection_sites.rs import `shared/line_starts.lsrk`.
Replace LineStarts::new and the source_range entry cache with
one index arena and a u32 offset arena per source generation.
Call `cli_lines_ensure` once per source. Reuse `cli_lines_find`
and `cli_line_byte` on both endpoints for token and declaration
ranges. Keep cli_source_range's diagnostic messages. Share this
cache with written_there for src/map.rs.

For src/map.rs import `shared/development.lsrk`. After
locations/map/table.lsrk validates and sorts the portable XST index,
replace the BTreeMap with `cli_development_begin` and
`cli_development_add` in index order. Store the path length field
offset, range offset and position offset on that byte lease. Save
the final row count and pass it to `cli_development_find` for get.
Retire the bytes only after the last location query.

For src/map.rs replace publication_declarations with
`cli_declarations_begin` in `shared/declarations.lsrk`. Pass the
design export list ID, including an empty present list. For stage 1
call admitted_source_plan with the supplied secondary flag and send
the result to `cli_declarations_admit`. At stage 2 call
typescript_exporting on turn.plan, then `cli_declarations_publish`.
Only stage 4 has text accessible through `cli_declarations_get`.

For src/map.rs replace SourceMap::new's command rewrites and snapshot
selection with `cli_map_commands` and `cli_map_create` in
`shared/source_map.lsrk`. Use `cli_map_find` with the sites and graph
lease for src/omitted_sites.rs, src/selection_sites.rs and
src/style_sites.rs. Replace Arc::make_mut at relocation with a fresh
source_table.lsrk table and `cli_map_relocate` after the move succeeds.
Retain the original table while any other map still refers to it.

In src/map.rs and src/selection_sites.rs import
`shared/compile_call.lsrk`. Replace the compiler callback selection with
`cli_compile_begin`, using 4 for supplied text with mapping and 5 for warned path requests.
Return each producer result via `cli_compile_resume` and finish with
`cli_compile_warnings` before exposing the result. See EXPORTS.md for
the pending operations. The producer bodies still belong to their groups.

For src/map.rs and src/selection_sites.rs create a fresh context with
`cli_context_empty` in shared/context.lsrk and use the plan's path IDs
in shared/source_graph.lsrk. Replace graph creation, manifest collection
and publication with `cli_graph_begin`, `cli_graph_manifests` and
`cli_graph_seal`. For both files and src/omitted_sites.rs and
src/style_sites.rs use `cli_source_find` and the table operations in
shared/source_table.lsrk for the originating source. Carry the diagnostic
batch above for the first three paths.

## paths

The paths driver also uses `shared/active_policy.lsrk` for credit
requests and charges and `shared/policy_config.lsrk` for canonical
directory validation and publication. The two entries record this
adoption for src/workspace_policy.rs (520 lines). The session writer
owns the remaining call sites in src/cx.rs and src/session.rs.
The workspace row is complete at rung 2. K chooses the diagnostic
input and owns the walk, including descriptor transfers and names in
the filesystem owner's fs_directory.lsrk. See paths/README.md for
the request and completion rules. Both targets passed 1,812 tests.
All 49 controls rejected bypasses or substitutions. Of 440 mutations,
429 were refused and 11 are documented. None timed out.

The paths driver now imports `shared/resolve_inputs.lsrk` for the
overlay membership branch of src/resolve.rs. It uses cli_resolve_open,
cli_resolve_borrow and cli_resolve_held in paths/overlay_lookup.lsrk.
The shared overlay and ResolveInputs entries mark this adoption on
the 872-line source. The session writer still owns its adoption in
src/cx.rs and src/session.rs.

The paths driver now uses the shared missing-file key callback in
src/resolve.rs (872 lines). All 1,801 cases and 41 rejection controls
passed on 3214567e. Rust still builds schema values on return.

For src/resolve.rs the schema owner publishes `schema_lease`,
`schema_lease_field` and `schema_lease_replace` under
`vendor/modules/schema/shared/module_schema.lsrk`. Stage it via the
owner’s oracle/order. Keep materialized declarations on this lease
through the lookup and release it after the last borrowed node.

For src/resolve.rs stage `shared/missing_key.lsrk` as missing.lsrk
with `session_keys.lsrk` from shared/oracle/stage_session.py. Replace
the prior standalone key traversal with `cli_missing` from this join.
The session group's cli_cx_key_step decides whether the leaf is
absent and joins its canonical parent. Retain the old paths module only
for the independent session comparison until its writer retires it.

For src/resolve.rs replace ResolveInputs construction and policy
borrowing with `cli_resolve_open` and `cli_resolve_borrow` in
`shared/resolve_inputs.lsrk`. In the relative branch call
`cli_resolve_probe` with the basename. Compute missing_file_key on a
true request and pass its key and canonical path to `cli_resolve_held`
before treating the relative source as present.

For src/workspace_policy.rs import `shared/policy_config.lsrk`.
Replace WorkspacePolicy::new's control flow with `cli_policy_begin`,
`cli_policy_canonical`, `cli_policy_directory` and `cli_policy_opened`.
Supply the host responses in the order requested by setup.stage.
Consume setup.index on success. Use `cli_policy_find` to resolve
a configuration on a leased canonical root.

For src/resolve.rs import `shared/overlays.lsrk`. Replace the
nonempty BTreeMap test with `cli_overlays_present` before computing
a missing-file key. Replace contains_key with `cli_overlays_contains`
on the same store. Return the key only on a hit.

For src/resolve.rs and src/workspace_policy.rs import
`shared/active_policy.lsrk`. Use `cli_policy_activate` for
ActivePolicy::from_policy. Pass the session's active index to
`cli_policy_request` before the existing paths/read.lsrk containment
walk. Feed the returned root and cap to the directory read.
Return its byte count to `cli_policy_charge` even for a successful
read that later fails UTF-8 conversion. Read the remaining budget
with `cli_policy_remaining`. The no-policy fallback remains distinct.

For src/resolve.rs use `cli_held_contract_text` from shared/context.lsrk
for a single overlay lookup or `cli_contract_text` for canonical and
raw keys. Keep the table in the same store as the session.

## forma_emit

For src/forma_import.rs import `shared/import_sources.lsrk` with
source_steps from shared/oracle/stage_sources.py. Replace read_source's
stack and output Vec with the two arenas. Call `cli_import_begin`
after metadata. Send entry kind, path and name to `cli_import_entry`
and lend the completed relative name and UTF-8 text via
`cli_import_supply`. Retain the current directory iterator across
file reads. Use cli_fe_sources to sort the completed pairs. Keep
the single-file basename and the directory slash normalization.

For src/forma_import_css.rs replace the whole-app predicate and
admission_with_overlay choice with `shared/css_admission.lsrk`.
Start `cli_css_admit` after folding succeeds. On op 0 request file
metadata and call `cli_css_file`. Use `cli_css_dispatch` on a fresh
session to choose admission(text, svgs, None) or compile_path_all
on the app with false. Return its diagnostics in order, then
`cli_css_finish` and retire the session with its design overlay.

For src/forma_import_css.rs create the session's op 34 request for a
staged overlay check. Use `cli_call_open` and `cli_call_resume` from
`shared/with_context.lsrk` for each attempt, including a refusal. Cache
and observation updates use the same arena leases until the call closes.

For src/forma_gen.rs use `cli_app_params_set` and
`cli_app_params_find` from `shared/app_params.lsrk` for params_of
publication and lookup. Keep the packages lease for the missing-design
fallback. The loader must still supply the checked app and folded values.

In src/forma_import_css.rs import
`shared/compile_call.lsrk`. Replace the compiler callback selection with
`cli_compile_begin`, using 4 after installing the overlay for each source check.
Return each producer result via `cli_compile_resume` and finish with
`cli_compile_warnings` before exposing the result. See EXPORTS.md for
the pending operations. The producer bodies still belong to their groups.

In src/forma_import_css.rs stage the design in shared/session_state.lsrk
with `cli_session_design`. Call `cli_session_enter` and `cli_session_leave`
around each compile attempt. Read the selected design with
`cli_design_text` from shared/context.lsrk and publish the refusal
through the diagnostic batch above.

## vocabulary

For tests/it/docs.rs, tests/it/vocab.rs and tests/it/vocab/entries.rs
import `shared/compile_call.lsrk`. Replace the Rust selection of
compile, compile_path_all, compile_path_source_all and
compile_path_all_warned with `cli_compile_begin` kinds 0, 3, 4 and 5.
Supply each requested producer's reply to `cli_compile_resume`. Pass
the lowerer's warning ranks to `cli_compile_warnings`. Read only the
published prefix of the errors. The actual producers and the runner
are still required. See EXPORTS.md for every stage.

Use the diagnostic batch above for the first or all compile errors in
tests/it/docs.rs, tests/it/vocab.rs and tests/it/vocab/entries.rs. Keep
the file and span of each error on the same lease as the compiled text.

## agent

The 849-line src/agent_manifest.rs now consumes both interfaces below.
The agent/commit.lsrk driver checks each full tool tuple before
committing the cursor. The public web tuple is produced in
agent/web_rows.lsrk. The group passed 377 native cases, 60 wasm32
cases and all 22 controls, including a skipped commit, a replaced
commit and a substituted tool. This closes the source row at rung 2.

For src/agent_manifest.rs import `shared/tool_entry.lsrk` and run
`cli_tool_extract` on each successful append before committing the
transport cursor. Replace Rust tool tuple selection in K consumers
with the resulting typed row. Retain the immutable six-word tree
while any of its schema, annotation or text offsets are in use.

For src/agent_manifest.rs import `shared/manifest_tools.lsrk`.
Use `cli_tools_begin`, `cli_tools_add` and `cli_tools_find` for the
manifest tools field. Wrap cli_append_tool with `cli_tools_stage`
and `cli_tools_commit`. Remove the Rust checkpoint and reset in
agent/oracle/adapter/build.rs. A -1 now requires only larger loans
and a retry. The original published row and byte counts remain intact.

## web

For web/src/binding-stops.rs, drawing_layout.rs, app_data_types.rs,
app_data.rs, list_hint.rs and admission.rs, use the Web file list
in [EXPORTS.md](EXPORTS.md). Use `shared/source_symbols.lsrk` for
`cli_source_location` on both span IDs from the locations group's
`cli_source_map_write`, `cli_source_map_node` or `cli_source_map_region`.
Use `cli_symbol_define`, `cli_symbol_checked`, `cli_symbol_refer` and
`cli_symbol_target` for definitions and authored fn references.
Keep the mapped plan and symbol spans on the same captured revision.
The web owner still has to connect its calls and replay those rows.

The contract-session entry in web/SEAMS.tsv and web/NEEDS.md lists six
source files and 2,281 lines. Use the consumer's measured count here.
The steering table truncated the description and gave zero. The web
and terminal entries in our index use the consumers' own line totals.
They are outside the 372 CLI rows.

## host/tui-stub

For supervisor.rs and bin/exact_tui_build.rs import
`shared/terminal_compile.lsrk` with the exact-plan owner files listed
in [EXPORTS.md](EXPORTS.md). Use `cli_terminal_begin` and
`cli_terminal_resume` for compile_path_terminal. Invoke
`cli_terminal_emit` once. Keep the typed plan for TypeScript emission
and lend the resulting range to the reload or VFS writer. Replace the
error map in compile_contract_diags with `cli_terminal_diagnostic`
for each failure. A zero line or column is absent. The build tool can
read the original error suffix in the same order. No terminal host
row has been credited here.

The two callers of compile_path_terminal account for 1,889 lines in
host/tui-stub/NEEDS.md. Keep the terminal entry path alive until the
last diagnostic has been consumed.

## Verification

On compiler 335a4d45 the joined diagnostic build passed four tests on
optimized native, ASan/UBSan and Pilot and all four on wasm32. The
mutator rejected 40 of 40 changes. Full commands and Lean counts are
in [shared/evidence.json](shared/evidence.json). The grants adoption
has a separate adapter and integration gate. The original CLI suite
already had 116 failures on this compiler.

The context join on 335a4d45 matched 13 observations from the pinned
Rust methods, including an alias whose target changed. All eight K
cases passed on the three native arms and on Wasm. All 40 context
mutations were refused. The capacity tests exercise both a rejected
initial write and an update that must leave the previous version live.

The source table matched nine values from the original Rust location
and digest methods. All 11 joined cases passed on native, sanitizers,
Pilot and Wasm on 335a4d45. The audit refused 39 of 40 changes. The
remaining stricter bound already follows from the required valid ID and
suffix length. The ledger records that implication.

The grants consumer completed `src/grants.rs` at rung 2, 402 lines.
The group check passed 1,685 native comparisons on all three arms,
204 joined wasm32 cases and ten negative controls. The application
comparison covered 1,138 filesystem cases and 2,246 warnings. Across
13 grants modules, 507 of 520 sampled changes were refused and 13 are
equivalent with explanations. Both changes to the new publication and
walk results failed the Rust comparison, as did skipping either call.

The four-group integration passed all 69 selected cases, including all
six grants tests, seven account cases and five MIDI cases. Stock passed
2,275 Contract tests and failed 116. The adapter passed 2,276 and
failed 115. Both ignored four and passed all 19 exact-agent-mcp tests.
Only stock failed the growth timing check. Both Cargo exits were 101.

On 335a4d45 the session build passed all 14 joined tests on the three
native arms and on wasm32. All 40 session-state mutations were refused.

The source graph joined on 335a4d45 with 17 tests on each target.
The 40 graph mutations were all refused. Tests cover an empty graph,
a partial load retaining an error, asset and manifest order, aliases
and all five allocation failures when publishing the range directory.

On 335a4d45 the frame join passed all 19 cases on native, sanitizers,
Pilot and Wasm. Eight f32 bit patterns matched the original fragment
walk and frame lookup on preconverted units. The sample rejected 23
of 24 mutations. The remaining out-of-range index still traps at
the checked read and does not change any admitted input.

Bake resource and derive storage joined on 335a4d45. All 21 native
and Wasm tests passed, with 40 of 40 evaluation mutations refused.

The `bake_frames.lsrk` join on 335a4d45 passed 24 cases on each target.
The audit rejected 40 of 40 changes with no timeouts.

The `tree_builder.lsrk` join on 335a4d45 passed 27 cases on each target.
The audit rejected 40 of 40 changes with no timeouts.

The `view_sites.lsrk` join on 335a4d45 passed 28 cases on each target.
The audit rejected 31 of 31 changes with no timeouts.

The `pure_scope.lsrk` join on 335a4d45 passed 29 cases on each target.
The audit rejected 40 of 40 changes with no timeouts.

The `compile_call.lsrk` join on 335a4d45 passed 33 cases on each target.
The audit rejected 40 of 40 changes with no timeouts.

The `retention.lsrk` join on 335a4d45 passed 35 cases on each target.
The audit rejected 40 of 40 changes with no timeouts.

The `source_map.lsrk` join on 335a4d45 passed 37 cases on each target.
The audit rejected 39 of 40 changes with no timeouts. See the shared ledger.

The `active_policy.lsrk` join on 335a4d45 passed 39 cases on each target.
The audit rejected 36 of 40 changes with no timeouts. See the shared ledger.

The `app_params.lsrk` join on 335a4d45 passed 41 cases on each target.
The audit rejected 38 of 40 changes with no timeouts. See the shared ledger.

The `lean_emitter.lsrk` join on 335a4d45 passed 44 cases on each target.
The audit rejected 40 of 40 changes with no timeouts.

The `pure_cache.lsrk` join on 335a4d45 passed 45 cases on each target.
The audit rejected 27 of 27 changes with no timeouts.

The `declarations.lsrk` join on 335a4d45 passed 47 cases on each target.
The audit rejected 40 of 40 changes with no timeouts.

The `bake_scope.lsrk` join on 335a4d45 passed 48 cases on each target.
The audit rejected 40 of 40 changes with no timeouts.

The `baked_session.lsrk` join on 335a4d45 passed 50 cases on each target.
The audit rejected 39 of 40 changes with no timeouts. See the shared ledger.

The `scenario.lsrk` join on 335a4d45 passed 52 cases on each target.
The audit rejected 39 of 40 changes with no timeouts. See the shared ledger.

The `scenario_scope.lsrk` join on 335a4d45 passed 53 cases on each target.
The audit rejected 40 of 40 changes with no timeouts.

The `development.lsrk` join on 335a4d45 passed 54 cases on each target.
The audit rejected 39 of 40 changes with no timeouts. See the shared ledger.

The `overlays.lsrk` join on 335a4d45 passed 56 cases on each target.
The audit rejected 40 of 40 changes with no timeouts.

The `contract_op.lsrk` join on 335a4d45 passed 58 cases on each target.
The audit rejected 39 of 40 changes with no timeouts. See the shared ledger.

The `lean_list.lsrk` join on 335a4d45 passed 61 cases on each target.
The audit rejected 40 of 40 changes with no timeouts.

The `provenance.lsrk` join on 335a4d45 passed 63 cases on each target.
The audit rejected 39 of 40 changes with no timeouts. See the shared ledger.

The `injectors.lsrk` join on 335a4d45 passed 65 cases on each target.
The audit rejected 40 of 40 changes with no timeouts.

The `providers.lsrk` join on 335a4d45 passed 66 cases on each target.
The audit rejected 33 of 33 changes with no timeouts.

The `at_rows.lsrk` join on 335a4d45 passed 68 cases on each target.
The audit rejected 39 of 40 changes with no timeouts. See the shared ledger.

The `policy_config.lsrk` join on 335a4d45 passed 69 cases on each target.
The audit rejected 40 of 40 changes with no timeouts.

The `param_lines.lsrk` join on 335a4d45 passed 71 cases on each target.
The audit rejected 39 of 40 changes with no timeouts. See the shared ledger.

The `with_context.lsrk` join on 335a4d45 passed 74 cases on each target.
The audit rejected 39 of 40 changes with no timeouts. See the shared ledger.

The `resolve_inputs.lsrk` join on 335a4d45 passed 76 cases on each target.
The audit rejected 40 of 40 changes with no timeouts.

The `missing_key.lsrk` join on 335a4d45 passed 78 cases on each target.
The audit rejected 40 of 40 changes with no timeouts.

The `manifest_tools.lsrk` join on 335a4d45 passed 81 cases on each target.
The audit rejected 40 of 40 changes with no timeouts.

The `tool_entry.lsrk` join on 335a4d45 passed 84 cases on each target.
The audit rejected 37 of 40 changes with no timeouts. See the shared ledger.

The `cache_tables.lsrk` join on 3214567e passed 86 cases on each target.
The audit rejected 40 of 40 changes with no timeouts.

The `ts_nodes.lsrk` join on 3214567e passed 88 cases on each target.
The audit rejected 39 of 40 changes with no timeouts. See the shared ledger.

The `bake_memo.lsrk` join on 3214567e passed 90 cases on each target.
The audit rejected 40 of 40 changes with no timeouts.

The `bake_catalog.lsrk` join on 3214567e passed 92 cases on each target.
The audit rejected 40 of 40 changes with no timeouts.

The `builder_ops.lsrk` join on 3214567e passed 94 cases on each target.
The audit rejected 40 of 40 changes with no timeouts.

The `history_read.lsrk` join on 3214567e passed 95 cases on each target.
The audit rejected 40 of 40 changes with no timeouts.

The `history_edits.lsrk` join on 3214567e passed 97 cases on each target.
The audit rejected 40 of 40 changes with no timeouts.

The `kept_rows.lsrk` join on 3214567e passed 100 cases on each target.
The audit rejected 40 of 40 changes with no timeouts.

The `css_admission.lsrk` join on 3214567e passed 103 cases on each target.
The audit rejected 40 of 40 changes with no timeouts.

The `artifacts.lsrk` join on 3214567e passed 105 cases on each target.
The audit rejected 40 of 40 changes with no timeouts.

The `publication_slots.lsrk` join on 3214567e passed 107 cases on each target.
The audit rejected 40 of 40 changes with no timeouts.

The `transaction.lsrk` join on 3214567e passed 109 cases on each target.
The audit rejected 40 of 40 changes with no timeouts.

The `import_sources.lsrk` join on 3214567e passed 111 cases on each target.
The audit rejected 40 of 40 changes with no timeouts.

The `source_symbols.lsrk` join on 3214567e passed 113 cases on each target.
The audit rejected 39 of 40 changes with no timeouts. See the shared ledger.

The `terminal_compile.lsrk` join on 3214567e passed 115 cases on each target.
The audit rejected 40 of 40 changes with no timeouts.

The `builder_index.lsrk` join on 3214567e passed 117 cases on each target.
The audit rejected 40 of 40 changes with no timeouts.

The `line_starts.lsrk` join on 3214567e passed 119 cases on each target.
The audit rejected 40 of 40 changes with no timeouts.

The `manifest_rows.lsrk` join on 3214567e passed 120 cases on each target.
The audit rejected 40 of 40 changes with no timeouts.

The `auth_build.lsrk` join on 3214567e passed 122 cases on each target.
The audit rejected 40 of 40 changes with no timeouts.

The `hatch_rows.lsrk` join on 3214567e passed 124 cases on each target.
The audit rejected 40 of 40 changes with no timeouts.

## Command group verification

The command check passed at 0ed751a7b4. The 16 implementation modules
passed 3,133 comparisons each on native and Wasm. Native runs compare
optimized code, sanitizer builds and Pilot. The audit refused 625 of
640 mutations. The remaining 15 have equivalence arguments in the
group ledger. No mutation timed out. The Lean builds recorded 18,577
approved and 9,559 residual checks across the module builds.

The observer invoked ten original cases and one additional probe.
Both targets matched 17 calls. The Wasm scanner matched 962 raw
tokens. One original TypeScript publication case returned early
because its native tool pack was absent. The probe replayed the five
fixture writes independently. This gives no evidence of a live
tool-pack run. The command adapter is still pending.

### Combined run on the 2eb275736a resolution

The first run reached the adapter suite when interrupted. Its stock
suite recorded 2,275 passing, 116 failing and 4 ignored, with all 19
dependent cases passing. The full driver restarted in scratch. The
previous lead evidence remains historical until the fresh report lands.
