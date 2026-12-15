# Routing in static web

The table is the interface plan. Both source rows remain partial. [Coverage](coverage.csv) and [evidence](evidence.json)
track which operations have run. Each K name below has the web_ prefix.
The two production modules export nothing outside exact-static-web.

| Rust in routes.rs | K | Owner |
|---|---|---|
| input, enabled, stateful, expanded, joined, varies, activated, repeat_page_gates, wrap_direct_handlers, commit_blurs | routing_facts, routing_varies | Routing reduces immutable plan facts. Facts caches joined. |
| admit, lowered_inputs, entry_frame | routing_admit, routing_inputs, routing_frame | Routing returns the first refusal and ordered handler selection to census. |
| address, hint_routes | routing_address, routing_hints | Routing chooses lookup mode. Location owns resolution and routespec supplies declarations. |
| is_path_href, href, href_helper | routing_path, routing_href, routing_href_helper | Routing splits fragments and chooses normalization. Sanitize and fragments supply runtime bytes. |
| literal_documents, documents | routing_publication, routing_manifest | Routing builds ordered samples, paths, manifest and shell set. Pages expands static rows. |
| pane_attr, prelude, prelude_encodes, encoder | routing_pane, routing_prelude, routing_encodes, routing_encoder | Routing owns attribute and encoder decisions, output supplies covering script. |
| path_parameter_names, url_row, emit_url_rows, url_prelude | routing_names, routing_url_row, routing_rows, routing_url | Routing owns first occurrence order and filtering. Codec owns JS and facts owns its cache. |
| script, call | routes_emit, routing_call | Routing builds the script and returns stack and page deltas. Mutation, regions and expressions supply sibling results. |
| select_template, session_template, session, development | routing_select, routing_template, routing_session, routing_dev | Routing owns alternatives, seam checks, pane and arrival code. History supplies scroll and retention. |
| visit_state, commit_call, visit_runtime | routing_visit, routing_commit, routing_runtime | Routing returns scalar history defaults. |
| codec, emit_guards, locations exports location_params, location_rows, CheckedLocations, LocationLookup, fragment_link | routespec and sibling exports per GROUPS.tsv | Reexports remain with their defining groups. |
| instances, kept_values_note, InstanceSlots, scope_key, split, requests | history and sibling exports, route_requests_emit | Module paths introduce no additional owner. |

| Rust in route_requests.rs | K | Owner |
|---|---|---|
| Launch {html, preconnect, sources}, initial_read, document | WebLaunch, routing_initial, routing_document | Routing admits rows, folds gates and owns a private launch until publication. Caller retains the accepted bytes and source set. |
| Transport {startup, development, keyed, mutations, app_mutations, modules}, decode_from_row | WebTransport, routing_decode | Immutable transport options from the caller. |
| attach_launch, startup_activation, wire_transport | routing_attach, routing_startup, route_requests_emit | Routing authors launch, adoption, carrier, cancellation and dispatch scripts. Control owns its hooks. |

Stage types.lsrk unchanged. Synchronous writers borrow UTF-8 and caller
scratch for one call. Publish only a nonnegative length. Discard failed
drafts, including on traps. Retry capacity failure with fresh storage.
No external handles survive a call. Shipping Rust stays in place.

## What runs today

* K selects session and navigation alternatives, detects seam errors, builds
  the runtime, handles path terms and href decisions, reduces admission and
  handler facts, and writes document paths and manifest rows. It owns the
  parameter hash table. The routes_emit entry finishes the session script.
  It does not yet own the whole page script.
* K folds gates, holds assumptions while evaluating branches, prints JS,
  filters request rows, orders preconnects and source indices, and writes
  the launch, adoption and transport programs. The bridge feeds K dense
  words and byte spans. WebLaunch fields are table handles. The adapter
  consumes private lengths and indices before publication.
* Rust still walks the plan, bytecode and owner tables, folds sibling facts
  into masks, constructs diagnostics, serializes terms and supplies history,
  control, codec, expression, fetch and location operations. Rust retains
  URL rows and cache, route hints, record keys, frame discovery, page and
  census updates, ordered outer document lists, duplicate detection, static
  pages and manifest assembly. The adapter and generated scratch replacements
  are too substantial for an integrated replacement claim.

## Linked providers

The full comparison uses Rust for sibling calls. A second [joined
probe](providers.json) replaces the scroll session with the landed
history writer and the stateless page wrapper with the expressions
writer. It borrows their exact sources, including the history input
projection. Both run inside the original publication fixtures. The
scope is those two operations. Kept history, helper definitions, plan
lookup, canonical location, mutation and page selection still need
providers. The full and joined runs share the same K routing sources.

## Reproduction

Source the lane environment. RUST_TREE may point to another clean copy at
the same pin. Keep CARGO_TARGET_DIR and LASER_CACHE_DIR in scratch. Run
`./check.sh` here to build, harvest and compare both Rust oracles, replay
the vectors, seed faults, link the scratch tree, run the two package suites
and compare publication with the stock crate. Then run the joined
history and expression probe. The command records
`evidence.json` and `providers.json` and exits nonzero on integration failure. The debug Cargo
profile, explicit ignored publication walk and fresh workspace copy are
expensive. Do not share the same scratch target across concurrent runs.

| Command | Scope |
|---|---|
| `./check.sh replay` | Compare committed vectors and private tests on the three Laser arms |
| `./check.sh mutations` | Seed two changes per file with kmutate and run Wasm comparisons |
| `./check.sh vectors` | Rebuild both targets and check the oracles and mutations, writing vectors.json in scratch |
| `./check.sh siblings` | Join the history scroll and expression script exports and run the eight publication cases |
| `./check.sh publication-cost` | Immediately after siblings, compare the saved fixture executable with stock under the same test profile |
| `./check.sh bench` | Record 15 optimized pairs and Rust repeats on the tabs choice in route-session.js |

Only the disposable copy links K. The test sources stay unchanged. The
source-contract test still inspects Rust. Node redirects one hardcoded
temporary directory prefix to TMPDIR. The macOS integration run denies
network access, including loopback. See [failure output](oracle/failures).
The raw benchmark includes call, allocation and UTF-8 costs. Keep Rust
until paired primary and integrated results establish parity.

The implementation has 1,866 K lines. Scaffolding is separate. There are
575 Rust adapter lines and 1,124 lines of oracle, private tests and drivers
under oracle, excluding input vectors and diagnostics.
