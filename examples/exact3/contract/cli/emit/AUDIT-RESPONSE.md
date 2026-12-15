# Contract CLI emitter audit response

The first audit refuted the Rust writer at rung 2 on a valid Plan.
I reproduced both differences, changed the writer, and extended the
check. Independent confirmation belongs to the coordinator.

## F1 and F2 — which error wins and where it ends

[Stock inputs](oracle/harvest.rs) came first in 4492f85c1. Starting from
a one-component app, the fixture adds anonymous records 2 and 3 and
a source returning 2 with parameter 3, then a source returning 2 without
parameters. The old binary picked type 3 on the first four calls.
On the next four it appended a comma, the String result type and the
rest of the generated line to the refusal. Both failures reproduced
with flags 6, 7, 14 and 15.

[Rust emission](rust.lsrk) now checks record fields in declaration
order, then collisions in the app source names, then each source result
before its parameters. It unwraps list and option constructors, stops on
the first error and writes the prelude only on success. A positive
refusal status still permits writing the diagnostic itself. The expected
public error in all eight cases is exactly
`type 2 is a record with no shape name`.

The committed vectors include competing results and parameters, nested
types, an anonymous parameter alone, an excluded source and successful
controls. Each replay checks the full return with exact capacity and a
one-byte shortage. The [generator](oracle/writers.rs) also uses anonymous
records and reports the number of matching refusals. The [directed
trials](oracle/directed.py) drop the nameless-record check and result
check individually and remove the app filter (M7, K2).

## F3, F4 and F7 — missing distinctions

* Reserved ContractJson, dispatch_source, Sources and ContractValue
  appear with the corresponding feature both enabled and disabled.
  The directed trials alter the reserved spellings (M1 and M2).
* The same Plan contains two Dup records and distinct public, numeric
  and internal names. TypeScript must omit the duplicate export and
  retain eligible neighbours (K4).
* A real action sends after a numeric literal. The [protocol
  tests](oracle/protocol.lsrk) also put an invalid opcode in the high
  half of an eight-byte operand, truncate at every earlier byte and
  exercise failed insertion and an invalid name ID (K5).
* A filtered and unfiltered theme includes param, param., param.X,
  repeated names, repeated roles and a function token. The whole
  declaration catches a strict length check and lost de-duplication
  (K6 and K7).
* Additional trials cover escape letters, Unicode hex digits,
  apostrophes and comma placement (M3–M6, K8). A direct reach test
  passes the first ID beyond the table (K1).

## F5 — shape count

The [ordered byte trie](index.lsrk) records the first row at each
terminal. Each sibling list has at most 256 entries. A nonrecursive
walk visits terminals before descendants and saves later siblings on
an arena stack. The cost is bounded by the bytes of the normalized
keys visited plus the walk and emitted text. The former sorted array
recomputed both identifiers for every comparison and shifted the tail
on insertion. The old shift mutation (M8) is gone. Its replacements
disturb sibling ordering and duplicate detection. Tests also cover
a prefix, a duplicate, reverse insertion, long identifiers and
deliberately exhausted arenas.

[Scale measurements](oracle/scale.rs) build reverse-ordered rows outside
the timer. Every measured call compares the complete output with the
shipping Rust result. A separate untimed case combines a 100,000-byte
name, 400 ordinary fields and 300 nested list constructors.

## F6 — mutation evidence

The [sampler](oracle/audit.py) now asks kmutate for ten faults per
executable file with seed 7. It stages the committed vectors, private
tests and field spellings, joins the mutated copy and runs the same K
test functions in a fresh Wasm instance. A trap, wrong status or failing
test fails the command. The unmodified copy must pass first. The larger
test stack accommodates the literal output arrays. The ordinary replay
and directed trials also run optimized native, ASan/UBSan and Pilot.
The two data-only files supply the checked Unicode table and declaration
literals. Sampling does not prove exhaustion of possible faults.

## Boundaries and ownership

The adapter packs Plan columns and lends output and JSON workspace.
K owns the writer state, request order, matching, sorting, diagnostics
and JSON interpretation. Rust still supplies the external operations
listed in [coverage](coverage.csv). There is no JSON derive in the
adapter. The [live check](oracle/live.py) clears completed-call traces
and requires that supplying the correct result with the K call skipped
fails every comparison. All comparisons are on bytes, integer results
or text. No floating-point result crosses this boundary.

The ABI uses u32 slice lengths. Packing now checks cumulative sizes
and offsets. The last doubling saturates at the largest representable
slice. Rust key generation streams individual quoted scalars and
TypeScript compares the first unequal JSON scalar or closing quote.
Neither reserves six times the combined input size. Tests cover the
growth arithmetic near 2^32 without claiming multi-gigabyte allocation
coverage. The binding cannot transport an input or answer larger than
one u32 slice. Exhaustion of host memory remains a limit.
