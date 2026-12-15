# Static web sources

This group supplies the source and page script emitters for the web build.
The following table fixes the interface before implementation. Names in the
K column omit the prefix `web_sources_`. See coverage.csv for delivery status.

| Rust in sources.rs | K | State and result owner |
|---|---|---|
| can_reask, read_only | can_reask, read_only | K reads handler, region, gate and resource counts |
| Form, form | form | K maps type tags to shape and scalar or refusal |
| extended, has_record | extended, has_record | K walks frozen resource and mutation types |
| decode, selected | decode, selected | K builds validation expressions and pointer selection |
| helpers, REQUEST_HELPERS | helpers, request_helpers_js | K selects validator and request bytes |
| GATES_END, request_mount, wire | WEB_SOURCES_GATES_END, request_mount, emit | K owns hook matching, retry and failure edits in a private runtime draft |
| Carrier, carrier | carrier | K admits tags and owns the static secret refusal |
| graphql, carried, request | graphql, carried, request | K selects operations, expands templates and writes headers and sorted bodies |
| constant, delayed, state | constant, delayed, state | K checks initializer instructions and returns the first cause |
| initial, root_initializers | initial, root_initializers | K chooses and composes expressions, census retains refusals |
| gates, arguments | gates, arguments | K collects expression results in plan order |
| resource, value | resource, value | K checks delivery and writes a placeholder |
| keyed, family_member, keyed_row | keyed, family_member, keyed_row | K selects identity and projects a member, facts caches the decision |
| platform, platforms | platform, platforms | K classifies platform sources |
| omit_unread_viewport | omit_unread_viewport | K computes retention and reference edits, plan owner applies once |
| viewport_placeholder, viewport_field | viewport_placeholder, viewport_field | K checks row and field admission |
| paint_guard, platform_row, preserve_viewport_rows, viewport_admit | reexports from viewport_topology and viewport_rows | Sibling group owns these bodies |
| **Rust in sources_pages.rs** | | |
| order_gates | order_gates | K rewrites head and transaction in dependency order |
| page_helpers (test reexport) | page_helpers | K selects and writes page JS |
| row (paginated_row) | paginated_row | K assembles page request, projections and checked decoder |
| members, wire | members, pages_emit | K owns family and snapshot edits and page helper publication |

All calls are synchronous. Inputs are borrowed for one call. Strings use
UTF-8 bytes. The caller owns the destination and publishes only the returned
prefix. Capacity, malformed UTF-8 and invalid tags return -1, -2 and -3.
No partial output survives refusal. Emitted scripts run in the browser.
Plan, census, expression lowering, routes, resources and mutation inputs
belong to their respective groups. No shared type changes are planned.

Run `./check.sh` with the port environment and RUST_TREE set to the pinned
reference. Use `./check.sh bench` for paired carrier classification samples.
Measure identical rotating tags and compare checksums over each batch.
Record the median paired times and storage used, with no speed gate.
