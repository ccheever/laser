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
| compile_path_for_rust | cli_emit_driver, cli_emit_lease, cli_emit_batch | K selects overlays, orders sources and shapes, advances the compiler and publishes failures |
| rust | cli_rust | K default selection and writer |
| rust_json | cli_rust_json | K JSON selection and writer |
| rust_with_options | cli_rust_with_options | K reachable record set and source dispatch |
| module_rust | cli_module_rust | K extension groups and call bindings |
| typescript | cli_typescript | K default selection |
| typescript_exporting | cli_typescript_exporting | K named types, summaries, sources, tokens and tools |
| design_exports | cli_design_exports via cli_emit_resume | K requests path, file and Forma results and projects the export list |

K indexes normalized names in an ordered [trie](index.lsrk). It checks
record fields, then source name conflicts, then the return type before
the parameters of each source. Refusals precede any generated output.
TypeScript Node, Table and Noted use indexed type rows and
an ordered K work list. The symbols group also consumes inline, record,
parameter and key. See coverage.csv for test scope.

Run ./check.sh with the port environment and RUST_TREE set. Use
./check.sh bench for paired samples. The primary workload is emitting
the rust_shapes Post and Author plan. Compare elapsed time per complete
call in alternating pairs after warmup, keep both raw times and a Rust
repeat, and require the paired ratio interval entirely below one to claim a win.
Include ownership and boundary costs and retain shipping Rust on uncertainty.

For module bindings compare an Upload option record with enum and optional
enum fields, owner metadata and whole JSON keys. Use the same sampling
rule and include the projection, with no redecode on either side.

For TypeScript use the Post plan, including tape allocation, the complete
declaration output and the same alternating pairs. The snapshot comparison
uses the two unknown timers. Its section compares borrowing and copying
the diagnostic list on both sides. Its integrated baseline is the shipping
Rust call with no added copy.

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

The provider uses cli_emit_driver over cli_emit_resume. The six lead
modules are imported as unmodified siblings by [join.py](oracle/join.py).
K builds a source table, seals the graph and publishes ordered IDs.
The host lends the loader dictionaries, compiler, file and parsed
Forma objects for each requested operation. K checks the session, generation and sequence, handles refusal
and chooses the next request. See [the handoff](NOTES.md) for operation
numbers and completions. cli_emit_plan_step applies the option rule before
asking the Plan owner to revalidate. The adapter projects each PlanError
or CodeError into a tag and fields. K owns all diagnostic text. During
projection cli_emit_alias uses the vendored plan query for action code.

Plan summaries and the editor import CliTsType and CliTsNode from the
lead. K maps the Plan through cli_ts_plan_node. In the editor K assigns
pending child IDs, requests one raw type at a time and calls
cli_ts_checked_node. Both paths build the table with cli_ts_note and
read it with cli_ts_lookup. A missing later field keeps the preceding
names. The owner lends original labels, alias candidates and opaque IDs.
Only the owner keeps handles across calls. See [the protocol](NOTES.md).
cli_emit_parameter checks identifier spelling. cli_emit_utf8 checks
design bytes before the Forma call. cli_emit_exports verifies the
resulting spans. The adapter supplies no output templates or JSON parser.

## Verification

From this directory run the following with the pinned compiler, Lean
checker, K cache, K_PIN, KPORT, Cargo target, toolchain and RUST_TREE
in the port environment. Use the absolute path to the pinned Rust
checkout for RUST_TREE.

* `./check.sh build` builds Lean-checked native and Wasm libraries
  without the Rust tree. Join sources in [order](order).
* `./check.sh replay` checks the committed vectors, a native caller,
  Wasm, the driver and name sweeps and the Unicode table. It writes replay.json
  in the directory printed by `./check.sh work`. This directory is
  beside CARGO_TARGET_DIR and keyed by the absolute checkout path.
  Each checkout locks its order file while running so simultaneous
  invocations cannot overwrite the same evidence or scratch files.
* `./check.sh` also reharvests the oracle, runs both integration suites
  and checks the mutants. It writes [evidence.json](evidence.json)
  even on failure. The differential check rejects new failures, incomplete
  runs, a changed test inventory, missing assigned or dependent cases
  and failed runtime controls. A matching stock failure is recorded in
  both arms and keeps rung3_passed false.
  `./check.sh --group` omits the integration runs.
* `./check.sh bench` prints the samples and saves [bench.json](bench.json).

The harness uses the lead's scratch-copy helper and compiler wrapper.
It captures calls by aliasing the test crate in copies of the two direct
test modules. The library stays unchanged during harvest. Integration
uses the original test files. In scratch only, it substitutes the three
writer modules and routes unmapped compile_path_source_all through the
K driver. The underlying compile_path_output producer stays unchanged.
The scratch symbols provider lends Ty arguments instead of implementing
the Node callback. Its map, enum layout and alias builder stay unchanged.
The docs replay imports both fixture texts only when testing.

After both suites, [the driver probe](oracle/driver_cases.py) separately
builds the sibling driver using its own stage.py. It temporarily restores
the stock writers in scratch, routes the text and supplied-source entries
through the driver's compile adapter and runs four original tests. Each
must pass normally and fail with dispatch skipped or the stage replaced.
This covers the request sequence. Rust still computes diagnostics, lowers
the Plan and runs the reversal. See driver_probe in the evidence.
A second build after each suite compares private and public results,
observes completed calls through the generated bindings and rejects
matching stock text supplied with the call skipped and a changed answer
with all bindings present. The adapter's actual binding calls also
supply the list for one-at-a-time changes to successful FFI returns.

The [sampler](oracle/audit.py) tries ten changes per executable file
with seed 7. The fast stage runs the affected writer vectors or private
protocol in a native executable. The fallback runs the entire fixed
replay. Compilation and execution are separate. The executable has
a 30-second limit and [the log](mutation-results.tsv) marks each
execution limit separately.
Both stop at the first mismatch. The [directed faults](oracle/directed.py)
run alongside the single kmutate worker. The ordinary replay still runs
all three laser test arms. [Pins](mutation-pins.json) include the compiler,
the K sources, joined imports, generated replay, vectors, scripts and
result digests. A changed input invalidates the joined replay. An
identical checkout revalidates the recorded trials. EMIT_MUTATE_FILES
no longer selects which evidence to trust. See [audit response](AUDIT-RESPONSE.md).

The benchmark uses the adapter's emit function and separately times prevalidated
writers. See [research](research.md) for comparison limits.

The check uses 4,031 lines of harness under oracle, 1,077 in oracle/adapter
and six in check.sh. These counts include test code and exclude data,
generated bindings, vendored files and shared tools.
