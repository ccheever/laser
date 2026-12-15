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

## Delivered boundary

The three writers publish a count including one status byte, 0 for
success or 1 for an ordinary refusal. The remainder is the complete UTF-8
string. A negative count publishes nothing. The caller may retry with more
space. K retains no pointers, open handles, cursors or allocations between
calls. The caller owns backing space, the plan lease and the returned
String. TypeScript also borrows an initialized, mutable u32 tape, one
slot per byte of the largest substitute. The adapter supplies one slot
per input byte. The option word uses bit 0 for Plan, 1 for value, 2 for
sources and 3 for JSON.

The loan in [view.rs](oracle/adapter/view.rs) projects only the fields
the writers use. It keeps the original row IDs. The 104-byte header is
12 pairs of little-endian u32 byte offsets and row counts followed by the
pool offset and an exports-present bit. Tables hold strings, types, fields,
sources, parameter types, modules, fetches, resources, theme tokens,
actions, extra names and exports, in that order. The last two lists
index strings appended after the plan's strings. String and action
spans are relative to the trailing byte pool. See [view.lsrk](view.lsrk)
for column order and [common.lsrk](common.lsrk) for validation.

The module writer owns the whole binding algorithm. For the other two
files, K chooses request steps, sorts and deduplicates record names,
selects tokens, walks the type graph and emits the declarations. The
isolated Rust adapter obtains path, loader, module, compiler and Forma
results. It holds the intermediate objects, propagates dependency errors,
calls Plan revalidation and projects the resolved code bytes. A plan
failure arrives as the dependency's Debug text. K adds the diagnostic
prefix. These dependency operations are outside the K writer measurement.
The generic symbol-table helpers still run in Rust for editor requests.
See [the handoff](NOTES.md) for connecting the owning groups.

## Verification

From this directory run the following with the pinned compiler, Lean
checker, K cache, K_PIN, KPORT, Cargo target, toolchain and RUST_TREE
in the port environment. Use the absolute path to the pinned Rust
checkout for RUST_TREE.

* `./check.sh build` builds Lean-checked native and Wasm libraries
  without the Rust tree. Join sources in [order](order).
* `./check.sh replay` checks the committed vectors, a native caller,
  Wasm, the name sweep and the Unicode table. It writes replay.json
  under the emit scratch directory beside CARGO_TARGET_DIR.
* `./check.sh` also reharvests the oracle, runs both integration suites
  and checks the mutants. It writes [evidence.json](evidence.json)
  even on failure and exits nonzero for a failing suite.
  `./check.sh --group` omits the integration runs.
* `./check.sh bench` prints the samples and saves [bench.json](bench.json).

The harness uses the lead's scratch-copy helper and compiler wrapper.
It captures calls by aliasing the test crate in copies of the two direct
test modules. The library stays unchanged during harvest. Integration
uses the original test files and replaces writer bodies only in scratch.
The 1,086 lines of harness under oracle, 319 lines in oracle/adapter
and nine lines in check.sh are scaffolding. Those figures exclude data,
generated bindings, vendored files and the lead's tools.
