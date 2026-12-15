# Contract CLI integration notes

[SEAMS.tsv](SEAMS.tsv) tracks CLI-owned boundaries. [NEEDS.md](NEEDS.md)
lists the providers outside this crate. The projection group's
`tests/it/tests_decl.rs` awaits only a syntax provider. The 26 partial
rows at the initial inventory span 17,387 assigned lines. The assignment
counts the final empty segment in each file. A row is counted once per
relevant seam, so adding the seam totals would double count work.

`published` means a tested implementation is available. `adopted` means
a consumer uses it under comparison. Waiting paths and sizes preserve
the initial scope for the coordinator. Current row status comes from
the group ledgers. Every path below is relative to contract/cli.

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

Replace the `refused` closure in `src/reach.rs` and the equivalent
`oracle/adapter/reach.rs` allocation with a one-row batch. Pass the
app phase, K-selected ID and message, default span, manifest path and
empty related list. For `src/publication.rs` replace `output_error` at
each failed completion with the K-selected output path and error text.
Keep the first failure while continuing the rollback requests. Typed
journal failures and auth and hatch providers remain open.

## proof

In `src/lean.rs` replace `refuse` with a one-row batch holding the
lean phase and lean-unexpanded ID, failing span, absent file and empty
related list. For `app_root` and `read` use the original path and the
use phase. Preserve the first-error selection when resolving checked
input. The emitter still needs checked terms and its record cache.

## forma_edit

In `src/forma_contract.rs::plan` consume the session's diagnostic batch
in order. Resolve each row's ID and message before applying the unread
and parameter hint predicates. Keep the span and file from that same
row. Replay the refusal path in `tests/it/forma_rows_bound.rs` after the
session and lowering providers are joined. The public history comparison
is `cli_history_compare` to avoid the agent comparator name.

## emit

Supply the ordered diagnostic batch of `compile_path_source_all` before
the writer call in `tests/it/typescript.rs`. Use the first refusal's
ID and message for the unknown-handler case. The documentation-only
case and compiler driver still need separate evidence.

## profiles

Replace the Rust warning push in `oracle/adapter/run.rs` with the
diagnostic constructor and append the lowering warnings in their
original order. Keep warning and fatal lists separate when calling
`compile_path_all_warned` for `tests/it/control_roles.rs`. Replay all
12 inputs once the design-row producer is available.

## Verification

On compiler 335a4d45 the joined diagnostic build passed four tests on
optimized native, ASan/UBSan and Pilot and all four on wasm32. The
mutator rejected 40 of 40 changes. Full commands and Lean counts are
in [shared/evidence.json](shared/evidence.json). The grants adoption
has a separate adapter and integration gate. The original CLI suite
already had 116 failures on this compiler.
