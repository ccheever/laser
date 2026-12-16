# Contract manifest group

The interface follows [the CLI plan](../PLAN.md). This table gives the target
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
| manifest | Inspected, inspect, inspect_captured | cli_inspect, cli_inspect_captured | Manifest |
| manifest | read_with_source, read_with_source_in | cli_read_with_source_in | Manifest |
| manifest | linked_locals, event_streams | cli_manifest_linked_locals, cli_manifest_event_streams | Manifest |
| schema | check | cli_manifest_schema | Manifest |
| auth | web_account, web_account_of | cli_web_account, cli_web_account_of | Manifest |
| auth | valid_secret, missing_imported_account, check_build | cli_valid_secret, cli_missing_imported_account, cli_auth_check_build | Manifest |
| strings | load, load_in, load_with_manifest | cli_strings_load, cli_strings_load_in, cli_strings_load_with_manifest | Manifest |

The declared-source cases call the compiler, linker and formatter. The
manifest group owns their replay harness. Driver and syntax own those
producers. A Rust-only run gives a baseline and earns no replay credit.

Run `./check.sh` after sourcing the lane environment or providing the
variables in PORTING.md. Use `./check.sh bench` for raw optimized timings.
The group check stages the lead's vendor tree in CARGO_TARGET_DIR and
uses its common group_runner. Oracle Rust currently spans 114 lines
including the benchmark. Generated FFI stays in scratch.
