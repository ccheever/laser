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

## Build and replay

Run `./check.sh` in this directory with LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR, CARGO_TARGET_DIR, K_PIN, EXACT3_PIN and RUST_TREE
set by the port environment. The lane environment supplies a default
Rust tree. Use the pinned Rust toolchain, offline Cargo cache, Python 3,
Node, kmutate and the native compiler tools. The adapter targets Unix.
The command writes [evidence.json](evidence.json) even on test failure.
The full Cargo and mutation logs are under `$CARGO_TARGET_DIR/proof`.
The script returns a failure if either unmodified suite fails.
`./check.sh bench` runs just the optimized paired workload.
`./check.sh --record --vectors` deliberately refreshes the vectors.
Ordinary checks require them to match the pinned reference.

The K-only build stages [sources.txt](sources.txt) using
[oracle/join.py](oracle/join.py) and imports two unchanged modules.
The projection also links the [K dependency queries](oracle/queries.py)
for command arguments, event handlers and runner-owned sources.
The checked writer takes a private view of a borrowed document. Its
first four bytes locate the root. Each row carries a one-byte tag,
a little-endian u32 count, then text bytes or u32 fields. A nonzero
child offset precedes the parent. Zero means absent. Strings have
explicit lengths. Floating-point values travel as low and high words.
Only the checker projection constructs these rows. This is an internal
interface for valid checked trees, without a general decoder for
untrusted documents. The separate cli_ty entry uses four words per
type and offset-length pairs for names.

K chooses jobs, stack growth, traversal, typed zeros, prop coercion,
shape closure and order, preorder tags, table selection, escaping,
diagnostic text and the first refusal. Arena storage lives for one
attempt. A short destination discards the prefix and the adapter
retries with more initialized bytes. A successful sharing result is a
sequence of name length, term length (both little-endian u32), name
and term bytes. Codes -10 through -19 identify Lean refusals. The
caller maps fault[0] to the original source span. K selects parent
paths on raw Unix bytes and uses lossy display only for I/O errors.

The request driver and checked writers form the entry points together.
[NOTES.md](NOTES.md) describes the join. Rust still supplies the
compiler and dependency queries, checker's typed projections, span
map, OS operations, backing storage and conversions to public
Rust results. The Rust harness and adapter are scaffolding.

The implementation has 1,192 lines across 13 K files, excluding
vendors and tests. The harness has 1,108 lines including check.sh,
the K refusal tests and the files directly in oracle with source
extensions. The adapter directory has 1,216 lines, including 1,102
lines of Rust and 114 of Python for building and running the suites.
These counts exclude data, logs and generated bindings. Only the K
implementation contributes to the port. See [research.md](research.md)
for measurements, failure cases and limits.
