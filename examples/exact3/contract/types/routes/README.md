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

The table lists intended interfaces. See coverage.csv for the ones
already active. Each request borrows immutable syntax and a private
output loan. K validates the argument type and emits parameter tags
or the first rejection. The driver supplies child inference and the
component source registry. The syntax walker supplies binding edges.
K follows these edges to find an unmasked component name in source
order after an unknown-name error. The adapter publishes only a
completed result and releases transient storage after the call.
