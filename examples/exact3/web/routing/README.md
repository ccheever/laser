# Routing in static web

The table is the interface plan. [Coverage](coverage.csv) and [evidence](evidence.json)
track which operations have run. Each K name below has the web_ prefix.
The two production modules export nothing outside exact-static-web.

| Rust in routes.rs | K | Owner |
|---|---|---|
| input, enabled, stateful, expanded, joined, varies, activated, repeat_page_gates, wrap_direct_handlers, commit_blurs | routing_facts, routing_varies | Routing reduces immutable plan facts. Facts caches joined. |
| admit, lowered_inputs, entry_frame | routing_admit, routing_inputs, routing_frame | Routing returns the first refusal and ordered handler selection to census. |
| address, hint_routes | routing_address, routing_hints | Routing chooses lookup mode. Location owns resolution and routespec supplies declarations. |
| is_path_href, href, href_helper | routing_path, routing_href, routing_href_helper | Routing splits fragments and chooses normalization. Sanitize and fragments supply runtime bytes. |
| literal_documents, documents | routing_documents | Routing builds ordered samples, paths, manifest and shell set. Pages expands static rows. |
| pane_attr, prelude, prelude_encodes, encoder | routing_pane, routing_prelude, routing_encodes, routing_encoder | Routing owns attribute and encoder decisions, output supplies covering script. |
| path_parameter_names, url_row, emit_url_rows, url_prelude | routing_names, routing_url_row, routing_rows, routing_url | Routing owns first occurrence order and filtering. Codec owns JS and facts owns its cache. |
| script, call | routes_emit, routing_call | Routing builds the script and returns stack and page deltas. Mutation, regions and expressions supply sibling results. |
| select_template, session_template, session, development | routing_select, routing_template, routing_session, routing_dev | Routing owns alternatives, seam checks, pane and arrival code. History supplies scroll and retention. |
| visit_state, commit_call, visit_runtime | routing_visit, routing_commit, routing_runtime | Routing returns scalar history defaults. |
| codec, emit_guards, locations exports location_params, location_rows, CheckedLocations, LocationLookup, fragment_link | routespec and sibling exports per GROUPS.tsv | Reexports remain with their defining groups. |
| instances, kept_values_note, InstanceSlots, scope_key, split, requests | history and sibling exports, route_requests_emit | Module paths introduce no additional owner. |
| Rust in route_requests.rs | K | Owner |
| Launch {html, preconnect, sources}, initial_read, document | WebLaunch, routing_initial, routing_document | Routing admits rows, folds gates and owns a private launch until publication. Caller retains the accepted bytes and source set. |
| Transport {startup, development, keyed, mutations, app_mutations, modules}, decode_from_row | WebTransport, routing_decode | Immutable transport options from the caller. |
| attach_launch, startup_activation, wire_transport | routing_attach, routing_startup, route_requests_emit | Routing authors launch, adoption, carrier, cancellation and dispatch scripts. Control owns its hooks. |

Stage types.lsrk unchanged. Synchronous writers borrow UTF-8 and caller
scratch for one call. Publish only a nonnegative length. Discard failed
drafts, including on traps. Retry capacity failure with fresh storage.
No external handles survive a call. Shipping Rust stays in place.

Run ./check.sh with the lane environment and RUST_TREE pointing at the
disposable pin. Use ./check.sh bench for the template workload. Compare
alternating optimized pairs on the same route session and require the
entire paired interval below parity for a speed claim. Include a Rust
repeat as noise control. Integrated publication must independently pass.
First pass has 58 Rust harness lines and 119 Python driver lines. No adapter yet.
