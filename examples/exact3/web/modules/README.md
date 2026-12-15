# Static web modules

This group owns the ten paths in coverage.csv. The table fixes the intended interface.
Coverage and evidence distinguish implemented operations from planned ones.

| Rust item in web/src | K entry or table | State and release |
|---|---|---|
| modules::Modules, loaders, configs, grants, views | WebModules and web_modules_read | Module builder indexes extensions, asset paths, ordered grants, view and operation rows, then transfers the admitted tables to plan facts and census. |
| Modules::init, read | web_modules_init, web_modules_read | Builder selects clipboard, reached slices and callbacks. The host executes file requests. |
| Modules::enabled, can_share_data, has_views | web_modules_enabled, web_modules_can_share_data, web_modules_has_views | Read the loader and activation facts of one attempt. |
| Modules::admits_view, view_tag, native_view_tag, view_row_field | web_modules_admits_view, web_modules_view_tag, web_modules_native_view_tag, web_modules_view_row_field | Borrow node bindings and tag map. Expressions supplies collected props. |
| Modules::has_operation, data_operations, is_local, has_command, resource | web_modules_has_operation, web_modules_data_operations, web_modules_is_local, web_modules_has_command, web_modules_resource | Read operation index, resource and send names. Caller takes ordered subset. |
| Modules::command, call, runtime | web_modules_command, web_modules_call, web_modules_runtime | Module emitter owns command selection, loader integrity and script bytes. |
| modules::local::bundle | web_modules_local_bundle | Local builder owns provider admission, generated API and content address. Host owns child process, temporary directory and file handles. |
| local::resource_row, handler | web_modules_local_resource_row, web_modules_local_handler | Emitter borrows expression results and walks handler parameter types. |
| preview::Previews, managed, admit, document_head | web_preview_managed, web_preview_admit, web_preview_document_head | Admission owns the ordered origin set and live flag. Successful document emission transfers the script asset once. |
| world::Worlds, read, init | WebWorlds, web_world_read, web_world_init | World builder owns selected names, delivery map, options and scale expressions until handoff. |
| Worlds::enabled, admits, has_live_scale, scale, contains, surface_name, on_route | web_world_enabled, web_world_admits, web_world_has_live_scale, web_world_scale, web_world_contains, web_world_surface_name, web_world_on_route | Borrow admitted tables and selected route arms. |
| world::active_surface_runtime, resource, resource_row | web_active_surface_runtime, web_world_resource, web_world_resource_row | Resource emitter owns positional defaults and decoder text. |
| world::CANVAS_STYLE, cold_canvas_html, children, runtime, wire | WEB_MODULES_CANVAS_STYLE, web_world_cold_canvas_html, web_world_children, web_world_runtime, web_world_wire | Read frozen facts and rendered scale. Each writer publishes a single prefix on success. |
| world::bundle::Delivery (url, messages), Selected (site, options, scale, delivery), select, publish | web_world_bundle_select, web_world_bundle_emit | Builder owns listed input and asset deltas, late marker and URL. Only listed files enter the digest. |
| world::message::send and world::send | web_world_send | Message emitter owns projection stack, path diagnostics and command output. |

All text boundaries use UTF-8. Span offsets are relative to an immutable store for one call.
Negative byte lengths publish nothing. The caller owns storage and releases failed scratch.
The group imports the lead's types unchanged. See PLAN.md for integration order and publication.

Run ./check.sh with LASER, LASER_LEAN_CHECK, K_PIN, EXACT3_PIN, RUST_TREE,
LASER_CACHE_DIR and CARGO_TARGET_DIR set. The oracle and adapter are scaffolding.

### Inbound messages

`web_world_send` takes the original argument count and up to five byte
strings, followed by a compact serde JSON object mapping surface names to
their inbound topic declarations. The declarations are immutable bridge
values. Type rows use five u32s each, in order of kind, element or u32::MAX,
first field, field count and list maximum or zero. Kind uses the exact-plan
table order. Field type IDs and name end offsets have one entry per field.
The output, diagnostic and decoded literal scratch slices are disjoint.
A successful length selects command bytes. A result at most -10 selects
`-10-result` diagnostic bytes. -1 requests more space, -2 rejects text and
-3 rejects table layout. The projection stack dies with the call.

`oracle/harvest.rs` links exact-static-web and imports the private message
compiler verbatim. Its Plan contains the real exact-plan rows and a delivery
map. The harness also reads the original template selector, quote and URL
origin functions. No Rust source is needed for `./check.sh k`.

### Bridge and providers

`web_world_bridge` decodes bridge files in input order and writes a compact
inbound map. Name offsets are exclusive ends. `web_world_request` takes a
zeroed request and a borrowed directory handle. Index zero requests the
manifest. One-based file indices refer to the pinned declaration. Action
3 means perform the read. Action 0 reuses bridge.json. Action 5 refuses a
duplicate (detail zero) or bad relative name (detail index). The owner
assigns a fresh serial for each attempted read and retains the exact
request until `web_world_complete`. That call clears the serial only after
a matching completion or cancellation. Only the owner can retry or commit.
`web_world_bundle_emit` returns a URL and optional readiness marker pair
plus an ordered index table. The Rust adapter still owns the platform
directory, map transfer and diagnostic envelope.

`web_modules_grants` preserves grant order and duplicates. Its two flags
indicate clipboard.write and the presence of local loaders. The caller
provides schema capability names and expression bytes. The host performs
esbuild work and the Rust site still supplies graph and import metadata.
`web_modules_local_schema` emits an event parameter array. Surface rows
use the same type index and return a bounded-list demand bit after success.
