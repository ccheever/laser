# Contract analysis experiment

The [independent audit response](AUDIT-RESPONSE.md) gives the
regression cases, mutation numbers and corrections to the original
claims. The revised scope is eight complete rows and three partial
rows. All eleven have run through the K integration. The coordinator assigns rung 4.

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

* **lib.rs** receives typed rows which K renders for the analysis document. Action types
  collapse to action and Unknown to empty text. K uses projected
  signatures and local expression rules for handler advice. It cannot
  reproduce contract-types inference and scope lookup in full. A
  question mark anywhere in type text conservatively indicates an
  incomplete type. Rust forwards the dependency's public reexports.
* **rereads.rs** receives the retained components expanded with the Rust
  syntax dependency. The adapter makes the conditional expand_file call
  and emits the retained bodies and names. K filters and analyzes them.
* **suggestions.rs** consumes its public Expanded argument. K selects
  owner rows, module kinds, bindings, numeric displays, frame outcomes
  and cycle witnesses. The remaining boundary is aggregate width. Rust
  can receive a property with a 2^32-byte name. Doc::open cannot
  encode the field. This is a local transport limit shared by all rows.

The analysis works on typed data, with parser, expansion and type
construction supplied by the Rust dependencies of the driver. The
integration copy builds no reference analysis modules apart from the
unmodified inline tests and record definitions. For private differential
probes, setup.py copies the original gates, arity, sends and later_read
code into the stock driver only. It builds a separate forwarding module
in the K integration. No reference library or test is edited in place.

## Checked wrapper export

[EXPORTS.md](EXPORTS.md) fixes the layout, call contract and failure
codes for the CLI. The K record is an envelope for an empty Rust
Analysis or diagnostics. It retains no pointer. The consumer keeps
the checked wrapper for lowering. K can compact diagnostic bytes in
place, matching the CLI's primary-message order while skipping related
notes. The consumer test imports the actual published pair. Its Wasm
checks include out-of-range lengths, truncated records, zero bytes,
retry, malformed input and width refusal.

The stock and integrated oracles compile the pinned CLI synthesis
routine in scratch. The harness typechecks each generated wrapper
with the contract-lower style callback. One succeeds, one has a stale
read and the third has multiple errors. Early drafts with invalid
handler calls were rejected before analysis by the type checker and
were replaced with well-typed fixtures. The integrated side checks
the analyzer bytes against the stock run. This does not run the CLI
application or modify its checkout.

The 1,586 prior vectors are unchanged. Seven field expressions add
fourteen comparisons across check and check_all. Before the fix case
1586 returned a generic type instead of number. The adapter now appends
all declared shapes and their field types. K pairs an identifier with
its component type and follows member names through the declarations
in order, including nested shapes. Vectors 1600–1602 cover wrapper
synthesis. Round 4 added field lookup on declared function results and
checked ternaries, plus view aliases. More complex receivers and local
expressions still need general inference.

## Dependencies and limits

The base fields, number, radix and text files match snapshot 007. The generated
escape ranges in data/escapes.lsrk come from the pinned Rust Unicode
tables. The full run compares the ranges and alphabetic predicates for
every scalar. No host libm operation is used by this port.

The vendored contract-types URL normalizer, syntax lexer helpers and
shared declarations are unmodified copies. The latest syntax lexer uses
is_signed directly. The join only removes imports and expands tabs. The
syntax walk group reports rung 3 for walk.rs at 513a16a27. Its
binds and walk files are vendored unchanged. They operate on Cs rows,
cells, edges and ranges. The integration build now links the walk
routines and converts handles into the preorder document. The published
K entry still accepts the finished document. The adapter join also removes
redundant vendor ABI export annotations from the projection modules.
The local walkers, payload metadata, control classification and partial
handler type rules bridge those gaps.

The contract-types event roster, payload and message files and their
algebra dependencies are copied unchanged into vendor/types. Run
`python3 -B oracle/roster.py` for the separate three-arm compatibility
test. It compares the entire roster and queries ct_ev_handler for
each entry. The test checks the copies against the upstream files
when present. The provider expects its own parameter rows and display
pool. The analyzer still receives the preorder tree. This probe gives
no integration credit for the public Rust forwards or the local rules.

A negated f64 handle points 20 bytes into the numeric row, at the
high byte of the length. Decimal f64 strings are shorter than 2^24
bytes, and real literal tags are nonzero. Negating twice recovers
the original row. Input and workspace can each reach 0xffffffff
elements. The adapter saturates growth there and limits output to
0xfffffffc bytes to reserve the three statuses. A larger aggregate
document, including a field of 2^32 bytes, still needs segmented
transport. Rust has no matching ABI cap. The boundary tests check
arithmetic without allocating multi-gigabyte buffers. Deep branching can require extensive guard cloning. Structural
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

The second control enumerates actual adapter declarations, including
Display, is_isolated, both warning names and the private driver entries.
A guard attributes nested calls to the outermost entry. Cargo shares
the body of the driver and links one executable per entry. The
reference process also emits properties with just the public component,
functions and property declarations. This smaller document has its
own span table. Its bytes are checked separately through the adapter.

For each executable the clean result must match Rust. Changing the
bytes just returned by K must break that comparison. In a separate
mode the program makes the same K call, discards its result and
substitutes this run's stock bytes by operation and entire input.
Both clean and poisoned executions must then match Rust, which fails
the dependency requirement. A missing probe, missing reference key
or unexpected success of the dependency check fails the run. The
stock table and hooks exist only in the scratch control build.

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

### Round 5 on 3214567e

The [first ledger](oracle/round5-sweep.tsv) covers advice, format,
limits, url and values at 92e1b1e694. All 1,775 Rust vectors and
142 private tests were available to each replay. The initial pass had
136 private tests and 12 survivors. Six tests now cover typed advice,
number and Boolean handles, list allocation failure, literal equality,
and the first available vector and list handles. I reran the entire
sample. Of 200 edits, 145 changed public answers, 34 failed private
tests, 11 trapped, six failed to compile (inclusive range syntax),
one broke a capacity check, one timed out and two were equivalent.
The scientific formatting loop and extra table iteration are explained
in [mutation-survivors.tsv](mutation-survivors.tsv).

The [action ledger](oracle/round5-actions.tsv) covers actions at
ee8c8a0280. With 1,782 vectors, two edits passed. Forcing the first
cycle branch lost earlier unresolved paths. Substituting AND for OR in
the chain printer wrote an empty-member marker into diagnostic text.
Two additional footprint cases with recursive calls reject them at
1782 and 1783 respectively. The replay with 1,784 vectors refused all
40 edits. Thirty-four changed the answer, three failed private tests,
one broke a capacity check and two timed out.

All three timeouts reached the 12-second inner deadline. I traced
the active case and ran it alone in fresh instances. Controls passed,
and the changed programs exceeded one second on vectors 471 (values),
995 and 1122 (actions). These results count as timeouts only.

Each ledger row records the digest used to select the compiled variant
in that run. [The fingerprint](oracle/fingerprint.py) covers the joined
K, generated private tests, committed vectors, replay scripts, every
vendor file and the full compiler pin. The two unmodified digests are
`84c184bbcdf5cce8bb3452bc476640f1ae61fed1d9f3953bf461a91f3dd994f0`
and `1a0c07177e72a164f4706e3d9745c49b241732c9448d3b85db564d8f746baf7e`.
No recorded verdict is reused. Individual replay builds its own copy.
The remaining files retain the historical campaigns and pins below.

The two new K helpers read signed row handles and value elements.
The first verification of composite advice and full-width handles
had 3,302 approvals but 1,264 residuals, above the old 1,255 limit.
Sharing the vector element lookup reduced repeated index checks.
The final native64 and wasm32 reports each show 3,313 of 4,551
approved and 1,238 residual. The gate now enforces those bounds.

The first stock-substitution probe tried to look up component property
inputs in the expanded-file stream. The key was absent. The driver now
also compares a separate component-only stream. A first retry still
used the default arguments for the control executables. Passing
`--entry-docs` to the reference and both adapter modes fixed it.
I stopped earlier runs when the driver or inputs changed. The final
verification uses new clean directories.

### Round 4 on 3214567e

[The ledger](oracle/round4-sweep.tsv) covers advice, entry, frame,
members and windows, the five K implementation files edited after
the wrapper export. The unchanged files keep their earlier campaigns.
I ran kmutate on each file with the digest-selected Wasm replay described
above. The five 40-edit samples gave 199 distinct sources. Two edits
on members line 33 both changed the same while condition to false.
There were 172 vector mismatches, 13 private failures, one capacity
failure, ten timeouts and four survivors. The runner imposed a 12-second
limit inside each replay. For every timeout I located the active vector
and reran it alone with fresh control and edited instances. Each control
passed and each mutant exceeded one second on that vector.

The first batch used 1,695 vectors and 135 private checks.
Four equal-size locality cases and a literal versus function test
bring the final replay to 1,699 and 136. Two survivors now fail. The
remaining initial type value and bare list boundary are equivalent as
explained in [mutation-survivors.tsv](mutation-survivors.tsv).

The scale driver builds reverse-order allowlists. Each checked frame
must return all keys and the visit count. Locality must identify the
only matching component. The separate tracing build counts ca_before
and ca_same calls around each operation. Frame has a bound of twice
the bit length of the write count per allowed key. Locality has a
bound of two comparisons per slot on these equal sets. The ordinary
stock and integrated logs record elapsed microseconds separately for
both operations. Timing varies with other jobs on the machine.

### Wrapper and declared field changes on 335a4d45

[The new sweep](oracle/wrapper-sweep.tsv) covers only changed and new
implementation files. The prior 36-file sweep used 91ed8193. The
member and advice batch ran 1,603 comparisons and 130 private probes.
Of 70 edits, 62 were refused initially. I replayed the eight survivors
with five more probes. Seven now fail and the remaining loop boundary
has the same return value on either branch. The new provider uses an
individual rebuild for each edit with this command.

    kmutate shared/analysis.lsrk --root . --run 'python3 -B oracle/replay_wrapper.py'

The unchanged provider passed. All 40 sampled edits were refused.
The generator for the permanent fault suite now excludes trailing
module constants when cloning functions. It checks that mutations
leave those constants unchanged. An additional required fault replaces
the field lookup key with the shape name.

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
  compares the bytes of all four current files directly.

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

[Raw paired samples](oracle/page-clock.txt) are the earlier 91ed8193
baseline from check.sh bench. Round 4 measures frame and locality
separately in the full run.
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

## Input projections on 3214567e

A clean sparse clone of 31a620780c passed before editing. Both targets
verified 3,313 sites with 1,238 residuals. Rust supplied 1,784 answers
and the analyzer and lower suites passed 2 and 205 tests respectively
(3 ignored). The separate generated runs matched 1,000,000 chords and
1,000,000 URLs. The first projection commit preserves this baseline in
evidence.json.

The integration build joins projection.lsrk with the existing copies of
contract-types algebra, contract-syntax type display and base 007.
Rust marshals Ty in preorder and TypeExpr in postorder. K owns checked
slot erasure, type text, boolean and f64 Display and a growing span index
using CsSpan. The Rust vector of original spans exists to restore the
opaque source expression identity on an answer. The key omits that
identity, just like Span::eq. The reference driver alone uses HashMap
and Rust Display. No input or answer in oracle/vectors changed.

The fixed projection suite compares 60 stock answers (including both
zeros, both infinities, NaNs and a subnormal by raw f64 bits) and checks
short loans. The Wasm replay exercises 518 keys including collisions and
growth. A second native suite includes the exact span table boundary.
The adapter control corrupts results below the Rust caller, then requires
a changed answer or a changed document at ca_run for each of six cases.

    kmutate projection.lsrk --root . --max 40 --jobs 2 --timeout 65 --fast 'python3 -B oracle/projections.py' --run 'python3 -B oracle/projection_native.py'

Each command sources the lane environment and sets TMPDIR to scratch.
39 fast refusals, one equivalent survivor, no timeouts. At line 9,
base_display returns -1 or a positive byte count. Even zero and NaN
have a nonempty representation, so changing size<0 to size<=0 has
no effect. The ledger and input hashes are in oracle/projection-*.
These tests are independent of the original analysis module and vectors.
The earlier campaigns keep their original pins.

## Scoped operands

scope.lsrk consumes shallow CsRow packets. The Rust adapter maps references
to handles. K selects child order and binding names with cs_walk_next,
cs_walk_arm and cs_binds_at. Standalone statement and view patterns use
the same arm operation. Rust's scoped_operands and bindings remain only
in the reference driver. 30 independent comparisons cover all 24 expression
tags, three standalone patterns, template skips, empty and long lists and
all three forms of optional outcome gate. Wasm exercises every shorter
output loan as well. The integrated driver matched all 1,784 answers.

    kmutate scope.lsrk --root . --max 40 --jobs 2 --timeout 65 --fast 'python3 -B oracle/scopes.py' --run 'python3 -B oracle/scopes.py native'

The sweep rejected 39 faults at the fast stage. The sole survivor changes
reverse at line 29. cs_scoped_operands always creates mode 3, whereas
cs_walk_next reads reverse only in mode 0. No timeouts. See oracle/scope-*
for the verdicts and locked inputs. Retained component action expansion
still requires the full syntax expander.

## Suggestion frames and retained expansion

The public suggestion entry already takes Expanded. It now uses
Doc::supplied, which never requests a second expansion when the retained
set is nonempty. Rust supplies syntax rows and decodes the result tags.
The adapter directory has no HashMap, sort, Display conversion, call to
scoped_operands or call to MatchPattern::bindings. The original syntax
expander remains on the retained reread path.

A two-action cycle exposed a result difference. With go calling next
and next calling go, asking about go, next, then go produced the
witnesses go, next, go. Rust caches the failure and reports go three
times. The first new case printed MISMATCH 0 22 on the pre-change Wasm
binary. Each active K action now retains the failure in word 4 for the
request. Word 18 marks a completed subtree only within one write set.
The printer still distinguishes an unknown send, command and action.
Four cycle vectors and eight additional witnesses run through both
Rust binaries, native three-arm tests and Wasm.

The fixed anchor is 1,796 analyzer comparisons plus 145 private tests.
On both architectures 3,336 of 4,570 sites are Lean-certified. The first
cache edit exceeded the existing residual bound with 1,249 remaining
checks. I stopped its incomplete mutation run. The final version checks
the witness header before dividing the remaining space by four and
states the workspace minimum in K. It has 1,234 residuals. The same
3,313 minimum and 1,238 maximum are still enforced.

The initial sweep launcher had a shell variable expansion error and
exited 127 before seeding any faults. The stock projection harness
initially shadowed String with Ty::String (E0573). Qualifying the Rust
return type resolved that error. Neither attempt contributes a count.

### Action sweep

Prepare a scratch directory named by CA_ACTION_BATCH and export it.
The preparation command uses the installed kmutate edit list at seed 1.
Each copy selects its own cloned K caller chain by SHA-256 of the whole
joined source. The unchanged copy selects the original entry. Without
the variable the script compiles the copy directly. As with the other
sweeps, each shell sources the lane environment and uses scratch for
TMPDIR.

    python3 -B oracle/action_fast.py prepare
    kmutate actions.lsrk --root . --max 40 --jobs 2 --timeout 90 --fast 'python3 -B oracle/action_fast.py' --run 'python3 -B oracle/replay.py'

The raw ledger records 29 fast failures, three further failures and
eight survivors. Three fast subprocesses exceeded the 12-second JS
limit within kmutate. Seeds 4 and 27 disable cycle detection. Replaying
the 183-case subset with the smaller loans from bounds.js passed the
control and rejected both at index 98 on operation 17. Seed 26 changed
the module scan and timed out at index 131. Isolating vector 1778 in
the original stream produced MISMATCH 0 22 with that edit. No timeout
is needed as evidence.

| Surviving edit in actions.lsrk | New comparison that rejected it |
| --- | --- |
| 7, strict remaining capacity | test_clock_witness_capacity |
| 32, ignore missing slot | witnesses.vec index 7 |
| 33, treat mutation as state | witnesses.vec index 2 |
| 68, always ignore suggestion cache | test_action_failure_scope |
| 68, use suggestion cache in footprints | test_action_failure_scope |
| 73, skip frame capacity | test_action_frame_boundary |
| 123, skip cached callee failure | witnesses.vec index 6 |
| 168, follow missing scheduled target | witnesses.vec index 2 |

Four cloned native functions each failed exactly the named test across
all three arms. The control functions passed. The other four were rerun
against the original Wasm mutations with the new Rust stream. These
tests run on the unmodified implementation in check.sh. The original
sweep verdicts stay in oracle/actions-sweep.tsv. The corresponding
manifest covers the joined dependencies, original inputs, added tests,
compiler pin and ledger. The three latest campaigns cover 120 edits,
118 rejected after follow-up and two equivalent. Unchanged modules
retain their previously reported campaigns.

### Reproducing the open rows

Run `python3 -B repro/check.py`. The occurrence and branch examples
call unmodified peers and observe an absent computed result and a
refused retained If respectively. The width example checks the local
single-loan arithmetic without allocating 4 GiB. All three passed on
the three native test paths. A passing reproduction confirms a limit.
The nine additional vendored modules are used only for those probes.

### Integrated comparison

The full run passed 2 contract-analyze tests and 205 contract-lower
tests, with 3 ignored. It matched 1,796 answers and checked 5,271
loan variations. The seeded generator made 1,000,000 calls through
check_suggestions. The stock answers included 244,032 Keep, 133,106
Widen and 622,862 Drop results. The 5,000-case development run had
1,228, 675 and 3,097 respectively. Both sizes matched. The generator
uses raw bits for numeric cases and seeds positive and negative zero,
both infinities, NaNs and subnormal inputs. The result is an enum with
names and text, so the comparison checks the full text of each outcome.

The other generators matched a million chords and a million URLs.
The trace reached all 224 core K functions. The independent projection
tests check formatting, span IDs and operand order outside that core.
The three rows remain partial for the reasons in NEEDS.md. The width
reproduction precludes a promotion even though the Rust suggestion
adapter now only prepares arguments and restores typed results.
