# Contract analysis experiment

The [independent audit response](AUDIT-RESPONSE.md) gives the
regression cases, mutation numbers and corrections to the original
claims. The revised scope is eight complete rows and three partial
rows. All eleven have run through the K integration. Rung 4 awaits a
new independent review.

## Runtime boundary

The caller lends a flat document, a zeroed word workspace and a byte
destination. The document retains both authored components and the
expanded root. Row offsets double as handles and indices for K-owned
work lists, linked sets and traversal frames. Zero is the absent row.
K emits ordered diagnostic bytes with span identities. The caller
constructs the Rust result records, including related notes.

K handles route priority, capabilities, view checks, action requirement
propagation, task cycles, resource clocks, shortcut analysis, property
read cones, footprints and suggested properties. Read-after-assign
uses explicit expression frames and guard lists. The derive memo stores
the use site, field and visible write set. Sends track branch histories
and invalidate guard facts on a write. The evaluator uses a 32-literal
bound, a separate list representation and the reference depth and step
budgets. Rows for states are paired with the owner sequence in K. Missing
owners truncate the state set, and arm-owned states do not enter it.

The following work remains outside the claimed K behavior.

* **lib.rs** receives Checked types as display strings. Action types
  collapse to action and Unknown to empty text. K uses projected
  signatures and local expression rules for handler advice. It cannot
  reproduce contract-types inference and scope lookup in full. A
  question mark anywhere in type text conservatively indicates an
  incomplete type. Rust forwards the dependency's public reexports.
* **rereads.rs** receives the retained components expanded with the Rust
  syntax dependency. The adapter makes the conditional expand_file call
  and emits the retained bodies and names. K filters and analyzes them.
* **suggestions.rs** receives the host module kind and handler projection
  and expanded syntax. The adapter still supplies scope and binding
  markers from scoped_operands and pattern.bindings. These dependency
  calls also prepare the other analyses. K computes slot membership,
  command lookup and frame results. Number literals enter as decimal
  strings from Rust f64 display. K implements abstract joins, widening,
  comparisons and the debug spelling used in refusals.

The analysis works on typed data, with parser, expansion and type
construction supplied by the Rust dependencies of the driver. The
integration copy builds no reference analysis modules apart from the
unmodified inline tests and record definitions. For private differential
probes, setup.py copies the original gates, arity, sends and later_read
code into the stock driver only. It builds a separate forwarding module
in the K integration. No reference library or test is edited in place.

## Dependencies and limits

The base fields, number and text files match snapshot 006. The generated
escape ranges in data/escapes.lsrk come from the pinned Rust Unicode
tables. The full run compares the ranges and alphabetic predicates for
every scalar. No host libm operation is used by this port.

The vendored contract-types URL normalizer, syntax lexer helpers and
shared declarations remain frozen copies. The join drops imports and
adapts one older signed argument label to is_signed in scratch. The
syntax walk group reports rung 3 for walk.rs at 513a16a27. Its
binds and walk files are vendored unchanged. They operate on Cs rows,
cells, edges and ranges. The caller here still supplies the analyzer
preorder document. The joined analyzer does not link the packed walk
routines. The adapter still projects the scoped syntax inputs.
The local walkers, payload metadata, control classification and partial
handler type rules bridge those gaps.

The signed-literal handle reserves the high bit, limiting input to
0x7fffffff bytes. The word and byte slice limits are 0xffffffff and
0xfffffffc. The adapter doubles its common loan up to 0xfffffffc and
panics if the next loan is unrepresentable. Rust has no matching ABI
cap. These are genuine differences even though no input this large was
run. Deep branching can require extensive guard cloning. Structural
validation checks layout and UTF-8. The remaining schema and type
invariants belong to the producer. The check compares a million generated chords and a million source
URLs, including malformed text and embedded NUL. Other entries accept typed AST or analysis
records. Arbitrary byte input is tested separately at the ABI boundary.

## Evidence and mutation procedure

Use the commands in README.md. The full run builds the offline locked
workspace, checks the committed vector stream and uses both targets.
The integrated comparison exercises all 24 operations. A scratch C
build counts runtime function entries. A separate scratch adapter
build makes one operation at a time return an empty result, after a
successful control. The test requires evidence that the skipped path
ran and that the result diverged or the driver failed. The two inline
tests and the contract-lower suite do not by themselves exercise every
public function. The independent vector replay supplies those calls.

For an individual file the unbatched command from this directory is

    kmutate view.lsrk --root . --run 'python3 -B oracle/replay.py'

The lane campaign used one invocation per implementation file, one job
per invocation and at most three concurrent mutation workers. Scratch
batches reduced compilation time. Each worker joined the K in its
own kmutate copy and hashed the full joined source. That digest selected
a precompiled Wasm variation with the edited body and a selector passed
through the call graph. Selector zero had to reproduce the committed
answers. Uncached edits took the normal individual build path. Every
comparison ran on the changed program. A cached result or a match on
line text never counted as rejection.

The December 15 recheck used the same per-file command and grouping.
The public replay came first. Where it passed, the batch invoked the
private K tests with the same selector and probed the capacity cases.
An uncached source used oracle/replay.py. The campaign began with
1,567 comparisons and 125 private probes. The final follow-up used
1,586 comparisons and 130 probes. The first 1,567 comparisons are
byte-identical in both streams.

[Per-file counts](oracle/sweep.tsv) total 1,439 sampled edits. There
were 1,150 byte differences, 172 private failures, nine capacity failures,
42 traps, 16 compiler refusals, 28 timeouts and 22 survivors. Each of
the 28 reached the six-second replay limit. I retried all of them.
On 26 I identified a vector, supplied it alone to a fresh instance and
observed a successful control and a 650 ms timeout on the edited code.
The other two passed the vector stream and exceeded three seconds
in the private probes alone. See [timeout cases](oracle/timeouts.tsv).
These are observed timeouts. No return value is inferred.

[Survivor replays](oracle/recheck.tsv) show the eight new refusals and
14 equivalence arguments. Each new test calls its K routine or compares
stock bytes. See [mutation-survivors.tsv](mutation-survivors.tsv) for the
arguments. The five other entries in that file concern earlier edits.
The controller's initial discovery copies only identified the edits.
The results count the subsequent kmutate invocations with execution.
A scratch summary command used a doubled directory prefix after each
worker finished. I read the result files directly and verified the
36 file counts against the discovery sets.

### Earlier campaign

The first sweep used 997 committed vectors and accepted 349 edits out
of 1,439. After finding the element-name offset bug I repeated view
with 1,492 vectors. Its survivor count fell from eight to one. The
round 1 per-file totals were 1,097 refused and 342 accepted before the
separate follow-ups. I subsequently replayed 1,501 distinct compilable
edits, including historical edits, in four batches with passing
controls against the then-current 1,534 vectors. The round 1 results and the
historical receipts are linked in AUDIT-RESPONSE.md. The ledgers cover
the accepted edits. They distinguish byte differences, capacity
failures, behavior of a private routine, traps and timeouts. A timeout
is a failed replay, with no assertion about the bytes it would return.
The stock comparison is the evidence for public behavior. Hand-built
loans probe internal state, boundaries and order. They cannot establish
that every simulated state arises from an authored Contract.

## Failed runs and corrections

* Before def37000f, Wasm differed from stock Rust on 21 of 1,567
  comparisons. The first was MISMATCH 1534 15. These cases cover
  NUL-bearing fields, empty strings and locality quoting. Both the
  initial and extended regression runs passed after the fix.
* A scratch archive with number.lsrk from 005 failed the new vendor
  check with AssertionError for number.lsrk. In a repository checkout,
  the check additionally requires the latest published snapshot and
  compares the bytes of all three files directly.

* An earlier prefilter failed the original later_read assertion. Encoding
  the initial written-name set fixed the result. A small destination
  caused 135/137 to pass in a first integration experiment. A stale
  Wasm workspace later caused trap 3 on seed 19. Replays clear the
  borrowed region and preserve the capacity path.
* The first audit regressions produced 109 differing comparisons and a
  NUL-triggered out-of-bounds panic. The control, payload, type hint,
  debug escaping, span and transport fixes are in 33ffc968a. The later
  custom tag reproduction differed on both operations for two names.
* The first clean 1,534-vector run reported 1,610/1,611 passed.
  Shortcut case 207 returned 0xffffffff at 1,092 bytes while comparing
  a duplicate warning. It passed with a 2,192-byte loan. Native replay
  now provides space for the unpublished diagnostic. bounds.js still
  checks exact and short loans and verifies all successful results.
* A hand-built invalid URL test expected no write. The URL owner
  publishes an explanation for malformed URLs, so a full loan needs
  a retry. The separate invalid UTF-8 case produces a tag with zero
  message bytes. A send-reason fixture originally omitted the state
  required to enter the assignment walk. Both fixture mistakes were
  corrected and rerun.
* The old mutation campaign counted restated source expressions as
  evidence. I withdrew those results. The current ledgers replace the
  421 affected follow-ups.

## Page-clock baseline

[Raw paired samples](oracle/page-clock.txt) come from check.sh bench.
Nine pairs alternate the launch order in separate processes. Each
process performs 5,000 optimized check_all calls with prepared Checked
input or the corresponding 1,288-byte document. Output allocation and
K workspace allocation are timed. Input preparation and conversion
back to Rust records are outside the timer.

| Median per process | Rust | K |
|---|---:|---:|
| Elapsed ns | 5,632,708 | 5,514,375 |
| Peak RSS in bytes | 4,620,288 | 4,259,840 |

RSS includes startup and preparation. These are shared-host samples
for a single fixture. They cannot establish end-to-end performance.
