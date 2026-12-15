# Route checking

The group depends on the parent schema, algebra byte writers and
standard-name provider. Run ./check.sh from this directory to harvest
the original Rust outputs, compare the K builds and run the types and
analyzer tests. The build subcommand does not read Rust. The audit
subcommand seeds changes in independent K copies. The bench subcommand
runs paired optimized calls and measures allocation requests separately.

| Rust API | K provider | Result owner |
|---|---|---|
| is_external_pages_call | ct_routes_is_external_pages_call | scalar |
| pages_source | ct_routes_pages | caller's diagnostic or signature |
| table | ct_routes_table | caller's route descriptors |
| check_table | ct_routes_check_table | caller's diagnostic |
| needs_routes | ct_routes_needs_routes | scalar |
| expand_path and PathPart | ct_routes_expand_path and CtPathPart | result list with borrowed expressions |
| query_calls | ct_routes_query_calls | caller's ordered list of syntax indices |
| declare | ct_routes_declare and ct_routes_record | caller's Shapes and route table |
| check_route_guards | ct_routes_guard and ct_routes_link | component checker |
| value_call, not_the_router and location | ct_routes_dispatch | checker |
| require_table | ct_routes_needs_routes | checker |
| check_route_location | ct_routes_location | checker |
| check_open_window | ct_routes_window | checker |

Each request borrows immutable syntax and a private
output loan. K validates the argument type and emits parameter tags
or the first rejection. The driver supplies child inference and the
component source registry. The syntax walker supplies binding edges.
K follows these edges to find an unmasked component name in source
order after an unknown-name error. The adapter publishes only a
completed result and releases transient storage after the call.

For declarations K first selects provisional closed domains, then
the route library validates them. The second request checks the
root attributes, rows, inherited guards, redirects and reserved
shapes. Every row has a twelve-word workspace. On refusal K supplies
the site, flags and lengths of the already accepted declaration
prefix. Rust applies those writes in order even on error. The
successful branch also materializes route records and the optional
fallback row. The driver retains the syntax tree, file spelling
diagnostics, inferred types and the public Rust objects. All loans
are local to one call. Capacity failure discards the provisional
output and repeats the request with larger buffers.

The standalone build takes the transitive route declarations from
the parent's vendor/route directory, plus the syntax providers,
standard-name table, base, algebra and shared schema listed in
oracle/check.py. The Rust overlay keeps the original query test
module verbatim. The replay tests the three native arms and Node
Wasm. The seeded changes run through laser test for the initial
pages cases and Node Wasm for the additional behaviors.

## Scaffolding

These line counts exclude generated bindings and the parent runner.

| Source | Lines |
|---|---:|
| Rust oracle and generators | 1918 |
| Rust projections | 731 |
| Rust adapter | 792 |
| Rust benchmarks | 157 |
| Python | 324 |
| K private probes | 250 |
| Shell | 24 |
