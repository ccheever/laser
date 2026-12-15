# Contract code emitters

This group owns the three printers. The plan, syntax and filesystem
producers keep their leases. Each call lends immutable plan rows and a
disjoint initialized byte destination. K owns traversal order, scratch
allocation, generated identifiers, escaping, diagnostics and publication.
Discard the loan on a trap. A short destination (-1) permits a new call.
Malformed input is -2 and overflow -3. An ordinary language refusal is a
text result with its own discriminator. No call retains a reference.

| Rust item | K interface | State owner |
|---|---|---|
| ValueCrate (DataSeam, Plan) | CliValueCrate, tags 0 and 1 | shared schema, caller selects |
| RustOptions (value_crate, emit_value, emit_sources, emit_json) | CliRustOptions | shared schema, caller lends |
| RustOptions::default | cli_rust_options_default | K value |
| compile_path_for_rust | cli_compile_path_for_rust | driver owns compilation, emitter collects module shape names |
| rust | cli_rust | K default selection and writer |
| rust_json | cli_rust_json | K JSON selection and writer |
| rust_with_options | cli_rust_with_options | K reachable record set and source dispatch |
| module_rust | cli_module_rust | K extension groups and call bindings |
| typescript | cli_typescript | K default selection |
| typescript_exporting | cli_typescript_exporting | K named types, summaries, sources, tokens and tools |
| design_exports | cli_design_exports | paths and Forma supply file and parse results, K selects exports |

The crate-private Rust naming, collision and reach helpers belong with
the printers. TypeScript Node, Table and Noted use indexed type rows and
an ordered K work list. The symbols group also consumes inline, record,
parameter and key. The interface above is the target. See coverage.csv
for delivered scope.

Run ./check.sh with the port environment and RUST_TREE set. Use
./check.sh bench for paired samples. The primary workload is emitting
the rust_shapes Post and Author plan. Compare elapsed time per complete
call in alternating pairs after warmup, keep both raw times and a Rust
repeat, and require the paired interval entirely below zero to claim a win.
Include ownership and boundary costs and retain shipping Rust on uncertainty.

For module bindings compare an Upload option record with enum and optional
enum fields, owner metadata and whole JSON keys. Use the same sampling
rule and include the projection, with no redecode on either side.

For TypeScript use the Post plan, including tape allocation, the complete
declaration output and the same alternating pairs.
