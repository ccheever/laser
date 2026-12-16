# Module expansion

The group implements the three private modules at the CLI boundary. All
ten crate-visible items are listed below. The table defines the interface.
[Coverage](coverage.csv) records the current implementation.

| Rust item | K entry | Owner |
|---|---|---|
| modules::desugar | cli_desugar | Expansion owns staged syntax rows, generated shapes, calls, state reservations and ordered errors. |
| modules::records | cli_module_records | Expansion creates the platform rows and then the options row. |
| modules::same | cli_module_same | Borrowed comparison of two syntax types. |
| modules::written | cli_module_written | Expansion owns the formatted text in the byte loan. |
| modules::error | cli_module_error | Expansion owns a use-pass diagnostic with a borrowed span identity. |
| module_events::outer_event_names | cli_outer_event_names | Synchronous view over outer attributes in source order. |
| module_events::bind | cli_bind | Binding owns attribute removal, parameter inference and handler slots. |
| shape_schema::tool_inputs | cli_tool_inputs | Expansion owns the per-module unique input list and replacement substitute text. |
| shape_schema::schema | cli_shape_schema | Schema builder owns the active shape path, JSON and error text. |
| shape_schema::rewrite | cli_shape_rewrite | Expansion owns rewritten option values and ordered errors. |

## Calling the pass

Use [the CLI plan](../PLAN.md) and its single declaration of
`CliStoreRow`. The two exports `cli_desugar` and `cli_bind` take a
pair of file and scope list IDs as their root. `cli_module_query`
provides these additional operations.

| Op | Input | Result |
|---|---|---|
| 2 | component | outer attribute name IDs in order, including duplicates |
| 3 | type expression | written type text |
| 4 | module | generated shapes |
| 5 | pair of name and shape list | JSON text or refusal text |
| 6 | pair of name and shape list | typed schema rows or refusal text |

Op 6 represents strings as UTF-8 rows, arrays as lists, objects as
tuples of key/value pairs and unsigned array limits as boxed scalars.
The original inline assertion indexes an ordered view of the output rows.
The test adapter preserves each key and its position, rejects duplicates
or descending keys and compares pairs with the Rust reference in order.
Only the expected side uses a serde_json map.

The caller pins a typed syntax projection for the call. Use the syntax
declaration order, zero-based row IDs, absent ID `0xffffffff`, UTF-8 byte
strings, and initialized disjoint output loans. The adapter shows the
fields read from the file, declarations, scopes and expressions. Fields
outside this projection remain with the caller. It preserves original
expression and span identities. The importer checks arities, byte ranges,
UTF-8, edge ranges and selected scalar domains. It relies on the syntax
owner for correctly typed child IDs and finite syntax trees. Named shape
cycles are legal inputs to the schema walk. Missing event scope IDs
produce malformed status 3. Rust panics for that invalid projection.
During declaration write-back, malformed substitute text and JSON null
become objects. Indexing any other non-object as a declaration target
panics in Rust and gives status 3 in K.

K reserves eight header words, grows payloads from the front and a
five-word private directory from the back of the cell loan. IDs survive
list growth. K exports the four-word directory and the edges separately.
Read only reachable rows. Temporary JSON and obsolete list storage die
with the attempt. The caller releases all loans after copying results.

The four reply words are status, result ID, imported rows and remaining
rows. Status 0 returns the rewritten file or query result. Status 1
publishes ordered errors or the schema refusal. As in Rust, the original
file ID in the output also exposes edits made before ordinary errors.
Status 2 needs more storage. Retry with fresh loans from the original
input. Status 3 rejects a malformed projection. Neither publishes a root.
Discard the attempt on a trap, with charge unknown. This synchronous
pass has no pending IO or cancellation state.

## Building and checking

Run from this directory with the [port environment](../../../PORTING.md)
and `RUST_TREE` set to the Exact3 pin. The full check uses Cargo offline
and locked, Python 3, Node, kmutate and the pinned Laser and Lean tools.

* `./check.sh k` builds the release static library with Lean and runs
  the committed vectors under native optimization, ASan/UBSan and Pilot.
  It can run without the Rust tree.
* `./check.sh` also rebuilds the Rust oracle, requires byte-identical
  vectors, runs native fixtures, adapter bypass probes, Wasm, generated
  JSON, color and UTF-8 inputs, Unicode scalar comparisons and mutations.
  It compares stock and adapted suites, observes completed K calls in
  the test binding and measures wide substitutes against Rust. See the
  [audit response](AUDIT-RESPONSE.md) for fault and call coverage.
  It writes [evidence.json](evidence.json) and exits unsuccessfully if
  either suite fails. Logs remain in `$CARGO_TARGET_DIR/cli-modules`.
* `./check.sh harvest` emits the reference to `harvest.log` there for
  inspection. Both `./check.sh bench` and the full check write
  [paired samples](baseline.txt).

The harness checks the version 2 Laser test report against every test
name in the joined input. A missing or invalidated test fails the run.
A targeted mutation must finish the suite and fail a named test.

By default the full check runs kmutate on every implementation file.
For a compiler refresh with new tests only in selected areas, set
`CLI_MODULES_AUDIT_FROM` to a previous evidence commit and
`CLI_MODULES_RESAMPLE` to the comma-separated K filenames whose
vectors or tests changed. This optional mode requires git history.
It verifies the old vectors remain a prefix and resamples changed
sources too. Each retained record names the original commit and pin.

[Join order](sources.txt) places helpers before the API. The join selects
referenced declarations from the shared CLI schema and vendored K files,
normalizes indentation and drops dependency export annotations. No Rust
source participates in this join. The [adapter](oracle/adapter) replaces
the three modules in a scratch copy. It translates rows and restores
opaque syntax. The Rust compiler still parses, formats and checks types.
The oracle compares projected number bits including signed zero.
No operation returns a computed floating-point value. Numeric literals
in an ordinary Rust syntax file are finite.

The group implementation has 1,758 K lines. Scaffolding excluded from
coverage includes 2,633 oracle lines (Rust, K, Python and JavaScript)
and 866 adapter lines (828 Rust and 38 Python), counted with `wc -l`
without vectors, generated bindings, the shell entry point or shared
lead helpers. See the [study](research.md) and [report](REPORT.md).
