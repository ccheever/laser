# Contract CLI emitter audit response

The first audit refuted the Rust writer at rung 2 on a valid Plan.
I reproduced both differences, changed the writer, and extended the
check. The second audit confirmed the corrections and all three source rows at rung 2.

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
test stack accommodates the literal output arrays. The ordinary replay and directed trials at that revision also ran
optimized native, ASan/UBSan and Pilot.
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


## Round two

The reviewer found missing checks and no incorrect writer result.
Commit f02d458832 adds 52 [whole answers](oracle/vectors.jsonl.gz)
to the previous 90. Each comes from [stock Rust](oracle/harvest.rs).
The unchanged K writers must reproduce them before mutation.
[Directed trials](directed-results.json) record the first failing test
in the selected replay. Indices below are local to the fast stage.

### G1 — call-record roots

The call_record_roots fixture gives Opt one field. With only Missing
in the call set, Opt is a root. Adding Opt suppresses its declaration
and leaves exactly the two header lines with flags 0 (A6). Referencing
Opt from Outer restores it even when filtered (A5). The same fixtures
exercise the default and JSON writers. N1 dropped the root filter
and failed test_cli_emit_34. The [million-plan sweep](oracle/writers.rs)
now varies both the set and the indirect reference. It lends the same
names to Rust and K.

### G2 — competing reserved names

The reserved_order fixture inserts names in reverse order and varies
flags through disabled, single and competing checks. ContractValue
wins over ContractJson at 10, 11, 14 and 15 (A3). Sources wins over
dispatch_source and ContractJson at 14 (A4). Without Sources,
dispatch_source wins. The test compares the entire refusal. Moving
ContractJson ahead of the other checks (N5) failed test_cli_emit_63.
The generated sweep adds both two-name and three-name conflicts.

A nested option of a list of a nameless result also guards the
return walk. Ignoring lists (N3) used to require the generated sweep
to detect. It now fails test_cli_emit_17 in the fixed Rust replay.

### G3 — TypeScript export boundary and T3 — operand width

The export_boundary fixture puts each of _, __, __x and _x beside an
anonymous row. Both declaration entries keep the single underscore
and _x and omit the other two. Requiring more than two bytes before
filtering __ (T1, A10) failed test_cli_emit_10.

The call_before_send fixture assembles a list and a standard library
Length call followed by Send. It checks the opcode is 33, revalidates
the Plan and requires the afterCall source in MutationSource. A control
uses a number before Send. Treating the one-byte enum as four bytes
(T3) missed the send and failed test_cli_emit_5. The generated sweep
also includes the call followed by a send with a changing source name.

### G4 — mutation provenance and integration

The expanded replay invalidated the old samples. The new [input
manifest](mutation-pins.json) includes the active compiler, every
implementation and data file, shared and vendored K, test and vector
sources, replay scripts, the generated replay and both result hashes.
The [check](oracle/mutations.py) verifies them before reuse. The
sampler repeats the same ten seed-7 trials on each implementation
with kmutate --fast. Its fallback runs the entire fixed test list
on the mutated copy. One other worker runs directed trials. A trial
must start from a passing control and stops at the first mismatch.
The check rejects an unexplained survivor or a kmutate timeout.

When the first pass removed the JSON error exit, the mutated process
was still running after four minutes. I stopped that pass. Its partial
results do not enter the table. The replacement [runner](oracle/trial.py)
separates compilation from execution. A test executable that runs past
30 seconds fails the test. The sampler records the exact changed line
and stage in the execution_limit column. The same bound applies to the
unchanged control. A compiler timeout is a separate failure.

The [suite comparison](oracle/integration.py) checks the inventory,
harness totals, exit status, failure names with multiplicity, assigned
and dependent results. Common failures remain visible and block rung 3.
A regression control changed one failing name without changing the
failure count. It produced an adapter-only failure. The supplementary
[call probes](oracle/live.py) check skipped calls and replacements,
then change one successful binding return at a time before consumption.
The target list comes from the adapter's own calls. The editor buffer
now clamps its last growth at the binding limit too.

### Shared scratch paths

The work directory is keyed by the checkout path. Runs in one checkout
hold an exclusive lock while they publish evidence. During the full
check a second source copy built with the same Cargo target and no
Rust tree. The scratch paths differed and the joined program, generated
Rust bindings and Wasm were byte-identical. Use `./check.sh work` to
locate the active checkout's artifacts.

## Verified mutation results

All 160 samples used 3214567e. None relies on the earlier 335a4d45
results. The fast stage refused 129. Of the 31 remaining, the full
fixed replay refused 28, including the 30-second execution limit on
substitute.lsrk line 19. That change removes the exit on malformed
JSON. There was no kmutate timeout. The [three equivalents](mutation-survivors.tsv)
subtract zero, compare the end sentinel once more, or test the
impossible empty encoding of a successful JSON value. All 62 directed
changes failed tests, including the four accepted in the second audit.

The [TSV](mutation-results.tsv) puts the optional execution limit before
the source column. Every parsed field matched the individual sampler
files after reordering. A second checkout reused the results. In that
copy, changing the compiler pin or one of the implementation, base,
test, harvest, trial, vector and two result files invalidated the record.

## Remaining test owners

The new sibling driver in merge 78bbf7a87a selects stages from a
completion log. [The focused integration](oracle/driver_cases.py)
runs the original TypeScript refusal cases and the unknown-handler
case through it. It restores stock writers for this pass. With the
K call skipped, every case fails. With the first stage replaced after
the K call, every case also fails. The driver determines which passes
run and when to stop. The parser, analysis, error construction,
lowering and the runner still supply the actual results in Rust.
The 190-line test row is partial at rung 1. The two subprocess cases
in the other partial file still need the command group.

## First paired run and retry

The [first logs](oracle/round2-first.txt.gz) contain the following
failures. The adapter suite passed 2,294 cases and failed 117. Stock
passed 2,295 and failed 116. The single additional failure exceeded
the five-second subprocess threshold. Running that test alone with
unchanged code and threshold passed in 1.29 seconds. The new binding
trace needed crate-qualified helper names because generated functions
are inside ffi. I corrected the qualifiers and reran the live check.
It rejected all 20 changed binding returns.

    action parameter inference did not terminate: some(a{i})
    error[E0425]: cannot find function `poison` in this scope
    error[E0425]: cannot find function `arm` in this scope

The checks retain the original failure alongside the replacement
run in [the report](REPORT.md).

The [paired rerun](oracle/suite-output.txt.gz) matched the 116 stock
failures by name. The action inference case passed in both suites.
All 21 assigned and 19 dependent tests passed on each build. The
runtime probe matched 4,040 answers, rejected each skipped call and
each changed answer, and rejected changes to all 20 binding returns.
The differential check distinguishes these results from rung 3,
which still requires passing suites.
