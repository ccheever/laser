# Static web modules

This group owns the ten paths in coverage.csv. The table fixes the intended interface.
Coverage and evidence distinguish implemented operations from planned ones.

| Rust item in web/src | K entry or table | State and release |
|---|---|---|
| modules::Modules, loaders, configs, grants, views | WebModules and web_modules_read | Module builder indexes extensions, asset paths, ordered grants, view and operation rows, then transfers the admitted tables to plan facts and census. |
| Modules::init, read | web_modules_init, web_modules_read, web_modules_walk_assets, web_modules_publish | Builder selects clipboard, reached slices and callbacks. The host executes file requests. |
| Modules::enabled, can_share_data, has_views | web_modules_enabled, web_modules_can_share_data, web_modules_has_views | Read the loader and activation facts of one attempt. |
| Modules::admits_view, view_tag, native_view_tag, view_row_field | web_modules_admits_view, web_modules_view_tag, web_modules_native_view_tag, web_modules_view_row_field | Borrow node bindings and tag map. Expressions supplies collected props. |
| Modules::has_operation, data_operations, is_local, has_command, resource | web_modules_has_operation, web_modules_data_operations, web_modules_is_local, web_modules_has_command, web_modules_resource | Read operation index, resource and send names. Caller takes ordered subset. |
| Modules::command, call, runtime | web_modules_command, web_modules_call, web_modules_runtime | Module emitter owns command selection, loader integrity and script bytes. |
| modules::local::bundle | web_modules_graph, web_modules_local_bundle, web_modules_local_files | K decodes the graph and addresses code with its API. Rust supplies the API JSON. Host owns child process, temporary directory and file handles. |
| local::resource_row, handler | web_modules_local_resource_row, web_modules_local_handler | Emitter borrows expression results and walks handler parameter types. |
| preview::Previews, managed, admit, document_head | web_preview_managed, web_preview_admit, web_preview_document_head, web_preview_files | Admission owns the ordered origin set and live flag. Successful document emission transfers the script asset once. |
| world::Worlds, read, init | WebWorlds, web_world_manifest, web_world_init, web_world_files | World builder owns selected names, delivery map, options and scale expressions until handoff. |
| Worlds::enabled, admits, has_live_scale, scale, contains, surface_name, on_route | web_world_enabled, web_world_admits, web_world_has_live_scale, web_world_scale, web_world_contains, web_world_surface_name, web_world_on_route | Borrow admitted tables and selected route arms. |
| world::active_surface_runtime, resource, resource_row | web_active_surface_runtime, web_world_resource, web_world_resource_row | Resource emitter owns positional defaults and decoder text. |
| world::CANVAS_STYLE, cold_canvas_html, children, runtime, wire | WEB_MODULES_CANVAS_STYLE, web_world_cold_canvas_html, web_world_children, web_world_runtime, web_world_wire | Read frozen facts and rendered scale. Each writer publishes a single prefix on success. |
| world::bundle::Delivery (url, messages), Selected (site, options, scale, delivery), select, publish | web_world_bundle_select, web_world_bundle_emit, web_world_bundle_files | Builder owns listed input and asset deltas, late marker and URL. Only listed files enter the digest. |
| world::message::send and world::send | web_world_declarations, web_world_send | Message emitter owns projection stack, path diagnostics and command output. |

All text boundaries use UTF-8. Span offsets are relative to an immutable store for one call.
Negative byte lengths publish nothing. The caller owns storage and releases failed scratch.
The group imports the lead's types unchanged. See PLAN.md for integration order and publication.

Run ./check.sh with LASER, LASER_LEAN_CHECK, K_PIN, EXACT3_PIN, RUST_TREE,
LASER_CACHE_DIR and CARGO_TARGET_DIR set. The oracle and adapter are scaffolding.

### Publication files

The join imports WebFile from the lead's shared/file_map.lsrk. The Rust
boundary uses shared/adapter/file_map.rs to convert maps to and from
length-prefixed records. K loads the records into a sorted index and a byte
arena, applies replacements and writes the result in key order. Both arenas
die at return. Only paths must be UTF-8. File bodies are arbitrary bytes.

The module publisher takes a provider or walker path, or one of three
fixed asset kinds. The local publisher hashes the generated code and
uses the same address in the loader and map. The preview publisher
returns zero when the live script is unnecessary, preserving earlier
entries. A complete bundle returns its input map, asset map and URL.
A failed read emits only the successfully read prefix. The world builder
applies those deltas before returning the read error. A late missing file
produces a readiness marker containing null until all assets are available.

The differential driver in oracle/publication_probe.rs compares each
operation with Rust on the same seeded stream. The stream exercises
overwrites, empty and binary bodies, late misses, failed reads, cached
bridge bytes, preview state and truncated records. Separate controls
skip one K call or replace its answer with zero.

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
directory and diagnostic envelope.

`web_modules_grants` preserves grant order and duplicates. Its two flags
indicate clipboard.write and the presence of local loaders. The caller
provides schema capability names and expression bytes. The host performs
esbuild work. K decodes input keys, output count and export names in
the raw metafile. The adapter submits canonical input paths for confinement
and uses Oxc's import record. K delays export errors until after the paths.

The asset walker takes a serial, epoch, path handle and retained stack
height. Operation 1 lends directory entries in host order. K heap-sorts
nonhidden handles so that DFS visits the smallest byte name first.
Operation 2 checks the resolved path against the canonical provider root
and selects directory listing or file read. Operation 3 returns file
bytes to web_modules_publish. Operation zero ends the walk. A stale reply
preserves the request. Cancellation clears the epoch. The host owns
canonical path objects and supplies UTF-8 names. Lossy conversion can
collide for distinct non-UTF-8 file names. Do not adopt this path.

`web_modules_local_schema` emits an event parameter array. Surface rows
use the same type index and return a bounded-list demand bit after success.

## Scope of the table

The table describes the intended handoff. The checked K bodies implement
the named synchronous operations. WebModules and WebWorlds are frozen
descriptors. The plan and census still hold the enclosing maps in Rust
during integration. A test passing through one writer says nothing about
another stage in that publication. See coverage.csv for each boundary.

- The Contract workspace, package resolution, filesystem calls,
  schema load, process invocation, Oxc import analysis, API object and
  lower-level expression collection remain in Rust. K chooses the package
  files, grant subset, export decisions, pin, call text and script bytes.
- Preview takes Url::parse, the host and the ASCII origin from the grants
  port of the WHATWG parser and UTS 46 (mapping, NFC, ContextJ, bidi and
  Punycode). Nine unchanged grants files are joined, in the grants order,
  into vendor/grants/web_modules_grants.lsrk, and the check verifies the join.
  preview.lsrk keeps url_origin's own policy: credentials, scheme, the
  loopback rule and the DNS label check. The grants data tables come from
  the pinned ICU4X 2.4.0 and idna_adapter 1.2.2 through the grants check.
- The origin answer is compared on the 13 probes in oracle/origins.tsv, the
  harvested vectors and two generated streams of one million URLs each, one
  of them composed from UTS 46 atoms (mapped, ignored, deviation and
  disallowed scalars, marks, joiners, bidi letters and digits, full stops,
  percent escapes, random scalars and Punycode labels).
- K projects messages directly from immutable name, type and bridge tables.
  The K bridge reader canonicalizes inbound declarations. The adapter
  retains those bytes. K quotes and combines the surface names with the
  declarations, parses argument literals and writes either JavaScript or
  an error. The typed visitor reruns on malformed input to recover the error text and location.
- K assembles world selection, option order, delivery digest, markers,
  canvas, surface rows and runtime scripts. Rust supplies plan constants,
  route and expression facts, confined directory operations, map transfer
  and final diagnostic envelopes. A wire microbenchmark is the only
  performance result.

For web_world_options the name and value tables have one end offset per
argument. Kinds 0 to 4 denote dynamic, finite number, bool, raw string and
unrepresentable. A negative result at or below −5 identifies the first
invalid argument by −5 minus the result. The scale result is a one-based
argument or zero. web_world_init takes two adjacent sorted name lists,
plain first, with one positive site handle per delivery. It emits triples
of name index, optional delivery handle and optional site handle. Publish
only the returned number of triples. On an error discard the entire prefix.

## Reproduction

Run from this directory with the environment described above. The lane
environment supplies RUST_TREE by default through check.sh. Outside a
lane supply both pins and all tool and scratch variables explicitly.
The build needs the matching base snapshot 007, the shared types and
sanitize. The pinned Rust checkout is only needed for oracle work.

| Command | Work |
|---|---|
| ./check.sh k | Build and run the checked-in replay on native, sanitizer, Pilot and Wasm. Verify native and wasm32 release artifacts with Lean. |
| ./check.sh isolated | Reharvest and compare Rust answers, run the K checks and directed edits, and verify the committed exhaustive mutation record (oracle/sweep.py verify). Write evidence.json. |
| ./check.sh | Run isolated checks, generated comparisons, the origin probe, stock controls and the full linked web and routes suites. Fail on any difference, on a linked failure set that differs from stock by test name, or on a stale or unexplained mutation record. |
| python3 -B oracle/sweep.py run FILE... | Seed every kmutate fault of FILE into a copy and run the replay suite on wasm32. Record each row with the suite it ran under. Hours per file. |
| python3 -B oracle/sweep.py recheck FILE... | Rerun the survivors of FILE under the current suite. |
| ./check.sh message-bench | Compare successful and refused sends against the private Rust source with release dependencies. Write message-baseline.csv and oracle/message-bench.json. |
| ./check.sh bench | Run the optimized enabled pagehide wiring workload and write raw pairs to baseline.csv. Compare packed and end-to-end file replacement in publication-baseline.csv. |

The default check replays message vectors through oracle/adapter/message.rs
and requires failure with either native binding skipped. The results are
in oracle/skip-message.json. The harness projects immutable lowered rows.
It uses JSON only to read the oracle fixtures and to reconstruct input
bytes held by the delivery owner.

For a separate stock comparison, run python3 -B oracle/stock_cases.py
with RUST_TREE set. This uses the prior full-linked-failures.txt as the
list of cases and records the results and the exact command in
oracle/stock-cases.json. A failing stock test keeps its failing exit.

After the full check, run python3 -B oracle/matrix.py with TMPDIR set
to $CARGO_TARGET_DIR/web_modules, RUST_TREE set and both Cargo debug
profile settings at zero to repeat the isolated matrix controls.
This compares the same matrix test on the stock copy and the linked
executable, with MODULES_TRACE unset and set. Only the linked code
uses the trace variable.

The default check also writes integration.json. For each observed ABI
entry with a runnable passing Rust test, the driver reruns that executable
normally and with an early error in that one binding. Check the skip
report for refused, surviving and unpaired entries. A missing or unpaired
trace gives no integration credit. The check never substitutes a Rust
fallback for K.

Run python3 -B oracle/lead_join.py with TMPDIR pointing at scratch to
verify the group and its sanitize peer with the lead's assembly. Both
targets must certify, build and export every public module function.

Run python3 -B oracle/repro.py to exercise the reduced boundaries separately
with the lane environment and RUST_TREE set. It exits nonzero for open
differences. The original octet-loop compiler reduction has its own command
in BLOCKERS.md. These probes are excluded from the production join.

Scaffolding has 1,240 handwritten Rust lines in oracle/adapter and 3,468
lines across check.sh and the top-level Python, Rust, Wasm and K sources
in oracle. Generated bindings, replay source, logs and vectors are excluded.
The 2,736 production K lines include the scripts and scalar tables.
