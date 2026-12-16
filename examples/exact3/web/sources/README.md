# Static web sources

This group supplies the source and page script emitters for the web build.
The interface below follows the two source owners. Names in the
K column omit the prefix `web_sources_`. See coverage.csv for delivery status.

| Rust in sources.rs | K | State and result owner |
|---|---|---|
| can_reask, read_only | count, can_reask, read_only | K reads handler, region, gate and resource counts |
| Form, form | form | K maps type tags to shape and scalar or refusal |
| extended, has_record | extended, records, has_record | K walks frozen resource and mutation types |
| decode, selected | decode, selected | K builds validation expressions and pointer selection |
| helpers, REQUEST_HELPERS | helpers, WEB_SOURCES_REQUEST_HELPERS | K selects validator and request bytes |
| GATES_END, request_mount, wire | WEB_SOURCES_GATES_END, request_mount, wire_step, emit, routed, spent, graphql, log, finish | K owns hook matching, retry and failure edits in a private runtime draft |
| Carrier, carrier | carrier | K admits tags and owns the static secret refusal |
| graphql, carried, request | graphql, carried, request | K selects operations, expands templates and writes headers and sorted bodies |
| constant, delayed, state | constant, delayed, state | K checks initializer instructions and returns the first cause |
| initial, root_initializers | init_action, root_initializers | K chooses the action and writes assignments. The bridge calls census and list admission |
| gates, arguments | gates, arguments | K collects expression results in plan order |
| resource, value | resource, placeholder, value | K checks delivery and writes a placeholder |
| keyed, family_member, keyed_row | keyed, family_member, member_step, keyed_row | K selects identity and projects a member, facts caches the decision |
| platform, platforms | platform, platforms | K classifies platform sources |
| omit_unread_viewport | omit_unread_viewport, reference, positions, rewrite | K computes retention and reference edits, plan owner applies once |
| viewport_placeholder, viewport_field | viewport_placeholder, viewport_field | K checks row and field admission |
| paint_guard, platform_row, preserve_viewport_rows, viewport_admit | reexports from viewport_topology and viewport_rows | Sibling group owns these bodies |
| **Rust in sources_pages.rs** | | |
| order_gates | order_gates, cp_orders | K rewrites head and transaction in dependency order |
| page_helpers (test reexport) | page_helpers | K selects and writes page JS |
| row (paginated_row) | page_step, element, fetch, projection_checks, paginated_row | K assembles page request, projections and checked decoder |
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

The adapter replaces both source modules in a scratch mirror. It retains
the declarations, constants used by siblings, reexports and original
Rust tests. The three Rust integration binaries use their stock paths.
The ABI records successful calls by process and function. The same
witness gate must reject a run with all the stock Rust bodies restored.
The limits test runs against both implementations. It checks the secret
carrier, cycle, invalid initializer and three invalid reference panics.
All public source functions must run. The direct differential driver
also calls expand and has_record, which the ordinary publisher reaches
through the template and type traversal code.

K schedules wire edits and keyed and paginated rows using completion
tags. The bridge forwards requests for expressions, authentication,
mutation guards and census effects to their existing web owners. K
computes the gate order with cp_orders, reads instruction and projection
rows with plan_code_decode and plan_code_project, and materializes
placeholder bytes with pa_placeholder. The private dependency library
uses unchanged vendor definitions with ABI visibility selected at join
time. The resource group supplies transaction and slot decisions.

The Rust side borrows the enclosing plan, packs transient columns and
tagged payloads, grows scratch buffers on -1 and translates results to
the calling Rust types. The owner of the plan applies K's accepted map.
The adapter remains a cost of this experiment. See [the research
note](research.md) for line counts and limitations.

## Reproduction

Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR and a dedicated scratch
CARGO_TARGET_DIR. Source the port environment for K_PIN, EXACT3_PIN
and RUSTUP_TOOLCHAIN. Set RUST_TREE to the pinned reference checkout
for the full comparison and bench. Use absolute environment paths so
the subprocesses can change working directories. For a Rust-free build
run `(unset RUST_TREE && ./check.sh k)`. This builds and verifies both
libraries, runs the committed replay on three arms, runs the Wasm cases
and rejects the explicit faults.

Run `./check.sh` for native and Wasm verification, oracle regeneration
and comparison, three-arm replay, explicit mutations, generated comparisons
and Cargo integration. The generated program compiles pinned functions
against test rows and the exact Cargo-selected plan and JSON libraries.
It prints the first failing input and the check records each stream count.
The script writes `$CARGO_TARGET_DIR/websources/evidence.json`. The
[committed snapshot](evidence.json) is copied separately after success.
The full check cleans only the test products of exact-static-web in the
scratch target before harvesting. Cargo can otherwise reuse the previous
wrapper's output when the checkout moves. It needs the existing pinned
compiler and Lean checker, the reference toolchain, Cargo cache, Node,
Bun, Playwright and Chromium. CHROME can name a local browser. Without
node_modules the harness can expose cached Playwright to Bun via NODE_PATH.
All build products go below CARGO_TARGET_DIR. The K-only run uses
websources-k and the benchmark writes websources-bench/baseline.json.

Use `./check.sh replay` for committed K cases only and `./check.sh mutations`
for the separate [seed-19 sample](oracle/seed19.tsv) of the implementation
units. The two constant files have no seedable sites. Run them
sequentially. Use `./check.sh bench` to reproduce the optimized paired
carrier and page-helper batches in [baseline.json](baseline.json).
See [research](research.md) for limitations.

The [coverage ledger](coverage.csv) covers the two source files and seven
replayed test files. The test ledger counts includes once. The integrated
run covers the assigned web tests, the painted browser target and the full
SDUI server package. The wider routes and painted package failures and the
sibling join are recorded in [research](research.md). No other web group
is claimed.
