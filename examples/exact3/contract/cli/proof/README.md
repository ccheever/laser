# Lean emitter

This group owns the projection from checked Contract trees to Lean terms.
The driver owns admission and source resolution. The syntax, type and
lowering passes own their documents. The emitter borrows those documents
synchronously. These are the intended boundaries, with implementation
status in [coverage.csv](coverage.csv).

| Rust entry | K entry | Owner during the call |
|---|---|---|
| lean::string | cli_string | Literal writer validates UTF-8, chooses escapes and publishes a prefix |
| lean::ty | cli_ty | Type writer traverses checked type constructors |
| lean::emit_checked | cli_emit_checked | Checked emitter selects typed expansion, tracks format use and reachable shapes |
| lean::lean | cli_lean | Source pass requests admission, parsing, normalization and checking |
| lean::lean_plain | cli_lean_plain | Source pass selects the plain expansion |
| lean::lean_path | cli_lean_path | Path pass requests source, imports and locale tables |
| lean::lean_path_plain | cli_lean_path_plain | Path pass selects the plain expansion |
| lean::components::lean_components | cli_lean_components | Component emitter numbers regions within each declaration |
| lean::components::lean_components_path | cli_lean_components_path | Path pass supplies merged declarations and tables |
| lean::sharing::shared_expressions | cli_shared_expressions | Sharing pass emits ordered thunk names and terms |

The last three functions are also reexported by lean. Pure writers take
borrowed rows or text and a disjoint mutable destination. Only a successful
i64 byte count publishes output. Negative results mean short capacity
(-1), malformed input (-2) or overflow (-3). The caller releases the loans.
A trap discards the attempt. See the [group protocol](../PLAN.md) and
[port criteria](../../../PORTING.md).

The eight shared_derives tests use compile and the runner. None calls
the Lean backend. A successful emitter comparison on the same sources
cannot establish runner replay.

The baseline workload is quoting mixed control, ASCII and multibyte
literals. Compare equal output bytes before collecting alternating
optimized paired samples and report memory separately.
