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
| lean::list (private) | cli_list_begin, cli_list_request, cli_list_supply from ../shared/lean_list.lsrk | The walk in walk.lsrk holds one CliLeanList turn per open expression, statement or node list. The turn writes the brackets and separators into the walk's CliLeanEmitter output and drops a failed list. |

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
set in the environment. RUST_TREE names the pinned Exact3 checkout. Use the pinned Rust toolchain, offline Cargo cache, Python 3,
Node, kmutate and the native compiler tools. The adapter targets Unix.
The command writes [evidence.json](evidence.json) even on test failure.
The full Cargo and mutation logs are under `$CARGO_TARGET_DIR/proof`.
The script returns a failure if either unmodified suite fails.
`./check.sh bench` runs just the optimized paired workload.
`./check.sh --record --vectors` deliberately refreshes the vectors.
Ordinary checks require them to match the pinned reference.

The K-only build stages [sources.txt](sources.txt) using
[oracle/join.py](oracle/join.py) and imports the shared CLI schema, base text, the paths module and [store.lsrk](store.lsrk).
The projection also links the [K dependency queries](oracle/queries.py)
for command arguments, events, runner-owned sources, record calls and CLDR formatting.
The checked writer takes a private view of a borrowed document. Its
first four bytes locate the root. Each row carries a one-byte tag,
a little-endian u32 count, then text bytes or u32 fields. A nonzero
child offset precedes the parent. Zero means absent. Strings have
explicit lengths. Floating-point values travel as low and high words.
[cli_proof_render](render.lsrk) receives postorder argument words and a
text loan. A header gives the tag in its high word and the count in
its low word. Field high words distinguish scalars (0) from earlier
one-based traversal IDs (1). Tag 255 associates the last ID with four
source coordinates. K checks the arity, resolves references, lays out
the private bytes and builds the offset-ordered CliProofSite arena.
Only the K store constructs the packed rows. This is an internal
interface for valid checked trees, without a general decoder for
untrusted documents. The separate cli_ty entry uses four words per
type and offset-length pairs for names.

K chooses jobs, stack growth, traversal, typed zeros, prop coercion,
shape closure and order, preorder tags, table selection, escaping,
diagnostic text and the first refusal. Arena storage lives for one
attempt. A short destination discards the prefix and the adapter
retries with more initialized bytes. A successful sharing result is a
sequence of name length, term length (both little-endian u32), name
and term bytes. In mode 38 the typed caller may extend the six-word
diagnostic loan by one count and three words per thunk. K publishes
name start, expression start and end for each pair. Codes -10 through -19 identify Lean refusals. The
typed writer maps a fault to its coordinates and message before
releasing the store. Its six result words carry the positive diagnostic
number (zero on success), line, column, end column, source and offset.
Operation 39 returns the private packet for differential replay. K selects parent
paths on raw Unix bytes and uses lossy display only for I/O errors.

The request driver and checked writers form the entry points together.
[NOTES.md](NOTES.md) describes the join. Rust still supplies the
compiler and dependency queries, checker's typed projections,
OS operations, backing storage and conversions to public
Rust results. The Rust harness and adapter are scaffolding.

The full check compares all ten public functions with stock Rust and
instruments the successful native returns in scratch. A fresh process
bypasses each public entry. The corresponding missing-call assertion
must fail. A second control calls K and returns the stock answer. The
probe changes a payload byte at the native return and requires exactly
that change in the typed result. The generated byte and type probes run separately from the
source corpus. See [research.md](research.md) for measurements and limits.

## Size

The 16 implementation files at this directory's top level contain
1,461 K lines. The harness comprises check.sh and the source files
directly in oracle, totaling 1,505 lines. The adapter directory has
1,125 Rust and 210 Python lines, including the suite runner and ABI
instrumentation. The 27 vendored K files contain 5,288 lines. Counts
exclude recorded data, reproducers, generated bindings and logs. Only
the implementation counts toward this port.
