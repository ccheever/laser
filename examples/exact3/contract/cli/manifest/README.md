# Contract manifest group

The target interface follows [the CLI plan](../PLAN.md). This table gives the target
surface, including re-exports. See [coverage.csv](coverage.csv) for what runs.
The manifest owns the selected bytes, decoded values, entry lists, strings
tables and ordered refusals. Each request borrows the captured bytes and
environment or filesystem replies. K chooses what to request and when to
publish. Host code owns OS handles and supplies disjoint initialized loans.
Discard temporary state on failure. A successful response lives through the
caller's last read of its backing. Only buffers and scalars cross the ABI.
The shared layouts are kinds 57 through 66 in [shared.lsrk](../shared.lsrk).

| Module | Rust surface | K counterpart | Owner |
|---|---|---|---|
| `manifest` | `auth::{ web_auth, AuthManifest, WebAuth, WEB_FIX, WEB_PATHS }` | `same as auth entries` | Defining module |
| `manifest` | `widgets::{ Configuration, Parameter, Widget }` | `same as widgets entries` | Defining module |
| `manifest` | `activities::Activity` | `same as activities entries` | Defining module |
| `manifest` | `watch::{ WatchEntry, WATCH_KIND }` | `same as watch entries` | Defining module |
| `manifest` | `Manifest { json, id, name, declared }` | `CliManifest` | Manifest |
| `manifest` | `EventStream { on_event, on_open, on_end, idle_ms }` | `CliEventStream` | Manifest |
| `manifest` | `CapturedManifest { bytes, generated }` | `CliCapturedManifest` | Manifest |
| `manifest` | `Manifest::rust_mode` | `cli_manifest_rust_mode` | Manifest |
| `manifest` | `Manifest::placement` | `cli_manifest_placement` | Manifest |
| `manifest` | `Manifest::read` | `cli_read_with_source_in` and `cli_inspect` | Manifest |
| `manifest` | `Manifest::read_diagnostics` | `cli_inspect` | Manifest |
| `manifest` | `Manifest::authored_diagnostics` | `cli_inspect` on authored bytes | Manifest |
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
| manifest | Inspected, inspect, inspect_captured | cli_inspect, cli_inspect_captured | Manifest |
| manifest | read_with_source, read_with_source_in | cli_manifest_next | Choose the next read, metadata check, digest comparison or publication for a live or captured document. The low byte is the operation. The upper bits give the path length. |
| cli_manifest_display, cli_manifest_io, cli_manifest_finish | Display raw Unix paths, format read errors and join ordered diagnostic fields. |
| cli_manifest_expressions | Translate schema escapes and return spans of the excluded expressions followed by the positive expression. |
| cli_manifest_directory | Stable order of raw names as original directory indices. |
| cli_manifest_tables | Read ordered pairs of display name and completion. Returns the next index, a table set or structured errors. |
| cli_read_with_source_in | Manifest |
| manifest | linked_locals, event_streams | cli_manifest_linked_locals, cli_manifest_event_streams | Manifest |
| schema | check | cli_manifest_schema | Manifest |
| auth | web_account, web_account_of | cli_web_account_of with plan and document projections | Manifest |
| auth | valid_secret, missing_imported_account, check_build | cli_valid_secret, cli_missing_imported_account, cli_auth_check_build | Manifest |
| strings | load, load_in, load_with_manifest | cli_strings_load_with_manifest with workspace replies | Manifest |

The declared-source cases call the compiler, linker and formatter. The
manifest group owns their replay harness. Driver and syntax own those
producers. A Rust-only run gives a baseline and earns no replay credit.

Run `./check.sh` after sourcing the lane environment or providing the
variables in PORTING.md. Use `./check.sh bench` for raw optimized timings.
Use `./check.sh --group` for the group comparisons without the two
workspace suites. The full command also makes a private workspace in
CARGO_TARGET_DIR/manifest-suite, initializes its Git index, runs the
stock tests, applies the adapter, runs the same tests and builds a
second test binary for the substitution controls. The original source
tree stays unchanged. Running only a subset rewrites evidence.json for
that subset. The check compares failed test names against stock and
checks the entire test list, the focused cases and the dependent. A new
failure, lost test or unexplained nonzero exit fails the check. Raw exits
and the two failure lists are recorded even on agreement.

The mutation locks cover the pin, source, test programs, vectors, shared
and vendored dependencies and result rows. The joined modules have
separate samples. Unchanged samples retain their original commands and
input hashes. Set CLI_FRESH_MUTATIONS=1 for the coordinated freeze sweep.
A changed input invalidates its sample. RECORD_MANIFEST=1 records new
results during development. Review every survivor before accepting it.

## Joining and calling

Stage the lead's shared/shared.lsrk and shared/diagnostics.lsrk
alongside paths/exports.lsrk and paths/workspace_policy.lsrk. The
group runner checks the base snapshot. The dependency selector in
oracle/grdeps.py assembles the used definitions from the published
grants, Forma, spelling and plan sources. The messages entry in
[order](order) is that plan selection. Assemble the other modules in
file order, with imports first, into entries.lsrk. Build grant_text, publication, expression, directory,
the staged lower header reader and the base codec separately. See
oracle/extras.py for the lower selection and oracle/adapter/install.py
for the archive names. No Rust input is needed to compile these K sources.
oracle/schema_data.py independently checks the committed rule bytes
against the pinned browser schema.

The types in the interface table describe the CLI store join. The
standalone ABI uses synchronous UTF-8 and byte loans. The caller
retains source, platform, language and environment until return.
Pass a disjoint decoded-byte loan at least as large as the JSON
and a disjoint output loan. The parser keeps an arena of nodes with
parent, child and sibling indexes. References into the two byte
loans expire when the call returns. Only the returned output prefix
is published. A refusal to fit returns -1 and the caller can retry.
Malformed transport returns -2. Syntax failure of a query document
returns -10 minus the number of error bytes written. Inspection
converts syntax errors to manifest diagnostics.

| Entry | Inputs and result |
|---|---|
| cli_manifest_next | Choose the next read, metadata check, digest comparison or publication for a live or captured document. The low byte is the operation. The upper bits give the path length. |
| cli_manifest_display, cli_manifest_io, cli_manifest_finish | Display raw Unix paths, format read errors and join ordered diagnostic fields. |
| cli_manifest_expressions | Translate schema escapes and return spans of the excluded expressions followed by the positive expression. |
| cli_manifest_directory | Stable order of raw names as original directory indices. |
| cli_manifest_tables | Read ordered pairs of display name and completion. Returns the next index, a table set or structured errors. |
| cli_read_with_source_in | Steps 0 through 3 request the authored read, generated file check, receipt read and possible generated read. A positive result is the path length. Zero ends selection. |
| cli_manifest_generated_stale | Returns whether an existing generated document lacks a matching source digest. |
| cli_inspect | Status 0 means missing, 1 supplies bytes, 2 supplies a read refusal. Returns the JSON value, identity, display name, declaration bit and ordered diagnostics in one array. |
| cli_manifest_query | Returns canonical JSON for accepted values. A leading ! indicates a domain refusal. The web refusal also carries the fix selector byte. |
| cli_auth_manifest_secret_grant | Returns the length of the grant written, -1 for short storage, -2 for malformed UTF-8 or -3 for length overflow. |
| cli_compile_error_auth_required_construct | Returns a borrowed byte offset, -1 for no suffix, -2 for malformed input. |

| Query | Meaning |
|---|---|
| 1–3 | Widget, activity and watch declarations |
| 4–6 | Native auth, web auth and web refusal |
| 7–9 | Production mode, development mode and placement |
| 10–14 | Host, version, build number, painter and Windows window |
| 15–19 | Keys, channel, AppDrop origin, activation and store |
| 20–23 | Linked locals, combined diagnostics, captured document and stale check |
| 24–27 | Displayed strings results, configuration JSON, event streams and JSON round trip |
| 28–30 | Web, imported resource and build checks on compiler projections |
| 31–32 | Strings read requests with structured errors and the schema-only check |

Strings capture records are immutable between replies. The host
adds the directory listing, then answers only the requested filenames.
A null file entry awaits bytes. Text, hex for non-UTF-8 bytes and
read error objects are distinct completions. A successful response
carries the matched base locale and ordered tables. A refusal carries
the error ID, a path handle or fallback name, and a message. Equal
lossy names retain distinct paths. The current frame and all field
offsets must fit u32. See [BLOCKERS.md](BLOCKERS.md) for the limit.

## Scaffolding

The Rust oracle and benchmark, Python drivers and adapter are test
infrastructure. The adapter list in oracle/adapter/methods.py is shared
with the response-dependency checks. oracle/private.py extracts the
crate-private methods at the pin without editing their bodies. The
compiler captures in oracle/context.rs are stand-ins for upstream
results. The projection preserves line and file role, without claiming
that the K compiler resolved an actual source path.

The hand-written comparison scaffold includes 1,994 lines of Rust
and 860 lines of Python under oracle, excluding the adapter.
The adapter and its controls add 1,137 lines. Vectors, K tests, generated
bindings and vendored files are separate from these counts.
