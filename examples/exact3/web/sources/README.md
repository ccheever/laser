# Static web sources

This group supplies the source and page script emitters for the web build.
The interface below follows the two source owners. Names in the
K column omit the prefix `web_sources_`. See coverage.csv for delivery status.

| Rust in sources.rs | K | State and result owner |
|---|---|---|
| can_reask, read_only | can_reask, read_only | K reads handler, region, gate and resource counts |
| Form, form | form | K maps type tags to shape and scalar or refusal |
| extended, has_record | extended, has_record | K walks frozen resource and mutation types |
| decode, selected | decode, selected | K builds validation expressions and pointer selection |
| helpers, REQUEST_HELPERS | helpers, WEB_SOURCES_REQUEST_HELPERS | K selects validator and request bytes |
| GATES_END, request_mount, wire | WEB_SOURCES_GATES_END, request_mount, emit, routed, spent, graphql, log, finish | K owns hook matching, retry and failure edits in a private runtime draft |
| Carrier, carrier | carrier | K admits tags and owns the static secret refusal |
| graphql, carried, request | graphql, carried, request | K selects operations, expands templates and writes headers and sorted bodies |
| constant, delayed, state | constant, delayed, state | K checks initializer instructions and returns the first cause |
| initial, root_initializers | init_action, root_initializers | K chooses the action and writes assignments. The bridge calls census and list admission |
| gates, arguments | gates, arguments | K collects expression results in plan order |
| resource, value | resource, value | K checks delivery and writes a placeholder |
| keyed, family_member, keyed_row | keyed, family_member, keyed_row | K selects identity and projects a member, facts caches the decision |
| platform, platforms | platform, platforms | K classifies platform sources |
| omit_unread_viewport | omit_unread_viewport, reference, rewrite | K computes retention and reference edits, plan owner applies once |
| viewport_placeholder, viewport_field | viewport_placeholder, viewport_field | K checks row and field admission |
| paint_guard, platform_row, preserve_viewport_rows, viewport_admit | reexports from viewport_topology and viewport_rows | Sibling group owns these bodies |
| **Rust in sources_pages.rs** | | |
| order_gates | order_gates | K rewrites head and transaction in dependency order |
| page_helpers (test reexport) | page_helpers | K selects and writes page JS |
| row (paginated_row) | element, fetch, projection_checks, paginated_row | K assembles page request, projections and checked decoder |
| members, wire | members, pages_emit | K owns family and snapshot edits and page helper publication |

All calls are synchronous. Inputs are borrowed for one call. Strings use
UTF-8 bytes. The caller owns the destination and publishes only the returned
prefix. Capacity, malformed UTF-8 and invalid tags return -1, -2 and -3.
No partial output survives refusal. Emitted scripts run in the browser.
Plan, census, expression lowering, routes, resources and mutation inputs
belong to their respective groups. No shared type changes are planned.

## Integration boundary

Join expressions, routing, resources and sources in dependency order.
Within sources use lexical order beside the shared types and vendored
base modules. The isolated build stages only the resource declarations it
calls, their sanitizer and the existing lazy Rust query driver. Each plan
table belongs to one call. Type rows are
five u32 words consisting of kind, element or u32::MAX, field start, field
count and list maximum or zero. A vector of field types and a byte store
indexed by cumulative ends supply field data. The first offset is zero.
Page checks use four words for resource, field, bounded flag and maximum.
The plan reader consumes the original code pool and the plan port's
own four-word type rows. The two layouts are deliberately separate.

The adapter replaces both source modules in a scratch mirror at compile
time. It retains declarations, constants for siblings, reexports and the
original Rust tests. It calls K at runtime, including the plan reader and
projector from vendor/plan. The resource owner selects transaction facts
and slots in K. The three Rust integration binaries are compiled from
their stock paths. A per-process witness checks that each Cargo suite
reaches a K writer or the viewport mapper.

The adapter still borrows Rust plans, assembles temporary columns, walks
the slot and value tables, prepares argument and expression facts, orders
calls across owners, translates results into Rust enums and applies accepted
plan updates. The engine supplies dependency order, analysis supplies the
placeholder and siblings supply transaction facts, slot reachability,
expression lowering, diagnostics, authentication and guards. The bridge
also resizes private buffers on -1 and converts accepted bytes to String.
Those costs and decisions limit the ownership claim. Keep shipping Rust.

There are 1,473 lines of top-level K. Excluded scaffolding consists of
1,099 lines of Rust and 15 of Python under oracle/adapter, plus 290 Rust,
490 Python, 41 JavaScript and 139 K lines elsewhere under oracle.
Generated bindings, data and vendor snapshots are excluded.

## Reproduction

Source the port environment and set RUST_TREE to the reference checkout.
Run `./check.sh` for native and Wasm verification, oracle regeneration
and comparison, three-arm replay, explicit mutations and Cargo integration.
The script writes [evidence](evidence.json). It needs the existing pinned
compiler and Lean checker, the reference toolchain, Cargo cache, Node,
Bun, Playwright and Chromium. CHROME can name a local browser. Without
node_modules the harness can expose cached Playwright to Bun via NODE_PATH.
All build products go below CARGO_TARGET_DIR.

Use `./check.sh replay` for committed K cases only and `./check.sh mutations`
for the separate [seed-19 sample](oracle/seed19.tsv) of the implementation
units. The two constant files have no seedable sites. Run them
sequentially. Use `./check.sh bench` to reproduce the optimized paired
carrier and page-helper batches in [baseline.json](baseline.json).
See [research](research.md) for limitations.

The [coverage ledger](coverage.csv) assigns rung 3 to the backed portions
of two partial source files and seven replayed test files. The test ledger
counts includes once. The integrated run covers 85 assigned web tests,
the painted browser target and the full SDUI server package. The wider
routes and painted package failures and the sibling join are recorded
in [research](research.md). No other web group is claimed.
