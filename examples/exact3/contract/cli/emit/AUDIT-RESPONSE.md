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

At a584276d1 the sampler asked kmutate for ten faults per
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

## Verification on Update 6

The native and Wasm builds used 335a4d4504eec71fe52b2eec6c4cfcbad0c7b039.
The complete build with RUST_TREE unset succeeded. All seven base files
matched snapshot 006. The compiler reported 1568 approved sites and 839
residual checks. I found one coverage row for each of the six assigned
paths across 651 tracked coverage files.

The full check started with 196 tests. Of the 150 seeded changes, 22
passed then. I strengthened the tests and repeated the replay and both
mutation commands in a second scratch directory. The joined source,
native library, generated bindings, Wasm and pinned JSONL were identical
in both runs. See [evidence](evidence.json) for the first results and the
rerun with the expanded tests.

* All 205 K tests passed in each arm, with zero fuel exhaustion. All
  133 answers matched on both native and Wasm. The Rust harvest ran 22
  tests and reproduced 90 vectors, including 30 new audit cases. The
  other 43 answers exercise typed diagnostics.
* The million-plan comparison matched all 6,000,000 calls. There were
  182,920 nameless-record refusals among 426,830 option refusals.
  A separate million name pairs agreed.
* All 40 directed trials failed at least one test. The [final
  sample](mutation-results.tsv) rejected 147 of 150. The other three
  are [equivalent changes](mutation-survivors.tsv). Changing the name
  word offset to subtract zero is an identity. Comparing one scalar
  past the end breaks on the sentinel. A successful serialized JSON
  value always occupies at least one byte.
* Two of the 147 rejections reached the 15-second Wasm execution limit.
  One removed the successful exit from growing normalization storage.
  The other removed the error exit from a JSON member scan. I stopped
  that stalled trial manually in the first run. The timed rerun records
  both edits separately under `audit.execution_timeouts`. The unmodified
  copies all completed within the limit.

Additional tests distinguish fetch-owned names from app names, zero-length
spans at EOF, empty graph records, diagnostics with invalid boolean or
branch tags, an editor with no result space and short destinations during
token generation. They check the private success flag as well as public
error text. The real Upload projection verifies that dictionary options
apply only to the named extension. A summary probe discovers a lower-ID
record through a higher-ID parent before publishing either body.

The [raw timings](bench.json) and [comparison](research.md) show a
median K writer time of 11.58 ms on 4000 shapes and 94.89 ms integrated.
The paired median ratios were 2.83 and 9.84 respectively. Rebuilding
the index after a short output buffer still costs time. Preserve shipping
Rust. No performance parity or independent confirmation is claimed.

The full command exited 1 for the two suites and initial mutation
findings. Commit fea6ec8c6 preserves its first report and TSV. The
subsequent replays resolved those mutation findings. Stock and adapted
Rust each passed 2295 tests and failed the same 116. All 21 assigned
and 19 dependent cases passed. The two live runs each compared 3032
answers or batches. All 3032 skipped-call controls were rejected.
Coverage stays at rung 2 or below. The two remaining test-file gaps
are described in [blockers](BLOCKERS.md).

## Shared driver follow-up

The retained trials above cover the unchanged writers on 335a4d45.
The [current sampler](oracle/audit.py) runs laser test on the joined
implementation with the same three builds as replay. The Wasm runtime
checks remain a separate part of replay. See [mutation pins](mutation-pins.json)
for each implementation file and its digest.
