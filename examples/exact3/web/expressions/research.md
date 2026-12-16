# Expression writer study

## Retained rows

Use seven alternating pairs of 500 rewrites of resource.js with Parsed and
resources enabled. Compare median elapsed nanoseconds with an extra Rust
control per pair. Include owned input creation, output allocation and
release on both sides. Require exact bytes first. The benchmark compiles
the unmodified Rust wire and replace_once bodies with preselected plan
facts and rustc -O, alongside the release K library. See oracle/baseline-first.json.
K takes about 16.6 ms versus 0.87 ms for Rust on the first run. The
combined process high water mark is 12,260 KiB on Linux. It includes
startup costs and cannot attribute allocations by implementation.
K validates UTF-8 before scanning every byte for the hook and has a
separate output reservation. These costs warrant profiling. Keep Rust.

The archive with shared frames and input traversal measured 11.896 ms
in K and 0.622 ms in Rust per 500 rewrites by median, a factor of 19.1.
The Rust control was 0.618 ms. Combined peak RSS was 12,296 KiB.
baseline.json contains all seven raw triples. The shared machine and
isolated helper make the comparison unsuitable as a whole-page estimate.

The expressions group borrows base snapshot 007 validation unchanged.
Until the events group has a compatible K hook, web_expressions_hook
implements the portion of events::replace_once this writer uses.
The initial standalone replay uses exact Rust bodies with fixed flags.
The Cargo harvest separately adds a private test module in scratch to
exercise the crate with real compiled plans.

## Print and scalar values

The Cargo test module reproduced the 70 initial vectors. The expanded run
covers all 124 dispositions, arity and page fields for every opcode,
one-pass substitution, script definitions, scalar conversion and option
refusal. 475 Rust vectors plus one ABI test passed on the three arms.
The linked adapter passed the 21 tests selected by module including the
ignored browser fixture generator and hourly comparisons. The original
lower_checked still controls these calls. These results do not establish
a replacement for finite analysis or expression interpretation.

The K join uses the unchanged num decimal and shortest digit implementations
for ECMAScript output and exact-plan's operators, reader and literal formatter.
Numeric records stay local. WebSpan comes from the lead's imported types.
To preserve plan_utf8's no_alloc contract we join base_scalar and
base_validate from snapshot 007 in the same translation unit.

## Reader and lexical scope

The K reader decodes plan bytes and keeps operand, local and branch
arenas. Printed entries are offsets into append-only scratch. Scratch
and the helper delta are unpublished until a single result remains.
The reader accepts packed value/index name pairs and per-instruction
payloads for strings, slot numbers, record widths, derive outputs and
resource shapes. These are provider facts. A pre-lowered derive body is
weak evidence for the caller and earns no coverage for its computation.
The lexical writer separately handles named and routed frames, shifts,
component slots and outer-read edges. The integrated web build still
uses Rust to traverse arms. The shared WebExprFrame and WebExprScope
rows now support K owner lookup and region queries.

The private test harvest covers primitive and function programs, then
compiles the original expression fixture and inspects its bindings.
Six initial reader mismatches exposed missing constant conversions and
parseNumber folding. Reusing stdlib decimal parsing and distinguishing
literal, local and projected entries fixed the sampled outputs. The
reader checks one result and normalizes three lexical refusals to -16.
This loses diagnostic detail. Full finite choices, lazy ordered
statements, multi-error collection, action transactions, component and
style contexts have no differential claim. The helper mask is sampled
separately in wasm. It has no full comparison against a census.

A second table drives the original refusal, option, string join and page
budget code over each opcode and each function, with fixed refusal input
from calls. The predicate for runtime access is extracted verbatim from
the active walk. The plan traversal belongs to active. Its K worklist had not landed
at this merge. The local walk in walk.lsrk deduplicates body indices
and follows resource argument and derive edges. In the test overlay
the active owner still supplies initial seeds, action and binding roots,
resource inputs and router exclusions. The K worklist follows reached
slot initializers. This is a temporary dependency implementation.
No ownership of the active.rs coverage row is claimed. The temporary
harness at oracle/quick.py can relink the pinned Cargo test dependencies
with the injected test modules when a longer Cargo test holds the shared
build directory. The default check regenerates with Cargo instead.

## Authored attributes and resources

The field writer validates literal keys, handles option omission, emits
native spreads and defers nonconstant checks to the same JS helper as
Rust. Callers supply successfully admitted paint rules. We have local
copies of the data-name predicates until projection exposes a compatible
entry point. JSON and inline script escaping reuse base 007 scalar
validation and escape routines. Constant folding decodes a string map,
sorts by UTF-8 key and replaces duplicate values. The sorted array can
move a quadratic number of entries. Malformed maps request live lowering.

The guard writer verifies each hook after the preceding replacement,
including the nested gates call. The standalone Rust extraction tests
the original turn, template and replacement bodies. It injects slot
and recovery facts. The original plan walk is outside that comparison.
No network or browser installation is required. The 21 focused tests
include a recorded browser comparison and a generator. They do not run
a new Chrome recording.

## Join, comparisons and limitations

The group order includes verbatim dependencies for the lead's assembler.
The original stdlib number file contains target-sized indices for
unrelated routines. Those give LSR0105 on a multi-file graph. The parse
file in the same directory keeps just SIGN, INF and stdlib_parse_number
from the unchanged source. oracle/join.py checks the selection before
building. The isolated replay joins the same required definitions and
imports WebSpan from the shared file. The lead assembly also joins the
full text and JSON dependencies and the sanitize, facts, edits and lower groups.

The later merge supplied web_function_helper, web_lower_with,
web_call_can_refuse and web_lower_definitions. The reader, policy
writer and linked script provider now use them. web_events_wire emits
the helper before checking uniqueness. The standalone row API must
return the missing-hook diagnostic even with zero output space, so it
retains the earlier ordered hook check. The same checker formats guard
errors. No Rust implementation runs behind a K entry point.

## Shared expression state

The merged types file supplied WebExprFrame, WebExprScope, WebExprFact
and WebCollectedError unchanged. The standalone build imports these and
WebSpan. The K frame queries apply a visible prefix and an owner shift
without storing a borrowed slice in a record. The error writer checks
each program counter and pairs a message handle with the command
location. Lower confirmed the table and publication conventions. It
requires a single immutable generation per attempt, nested errors at
the referring instruction and no publication on a capacity retry.
The Rust emitter still creates errors during the general operation loop.

The original merge_entries compares binding names in preference to JS.
When they agree the result keeps its old fields except for projection
requirements. Otherwise K emits a conditional or an assignment into
each staged arm and returns offsets for the three results. Literal
printing now uses plan number syntax and base escaping, including NUL.
Dataset text has different semantics and rejects NUL. The scheduler
uses actual call refusal masks and explicit numeric and derive facts.
The final writer refuses an open branch before it can publish a refresh.
Neither replaces the body of an arbitrary effectful expression.

## Verification at the updated compiler pin

The original 21 cases were run including both ignored hourly cases.
The first adapter missed six expression cases entirely. The current
adapter adds frame selection, source and mask calls from lower, branch
merging, literal printing, ordering, final result admission, status
checks, plan walks and color ranges. Test calls are counted at the
generated Rust binding, including capacity retries. They demonstrate
that inputs cross this boundary. The whole Rust lowering algorithm
has not been replaced. The original test files remain byte-identical.

The Cargo control harness compiles separate unmodified Rust bodies as
the oracle, with a private test module and static K ABI library. In the
control build individual bindings can return immediately, leaving the
buffer untouched. Each seeded skip has to reach that return and fail an
assertion. This found an instrumentation namespace error in the first
probe and a stale binary during a later concurrent build. Probes now
come from the source installed in the actual reference copy.

The generated comparison uses a deterministic xorshift stream. Cases
cover nested brace candidates, signed and overflowing indices, NUL,
invalid UTF-8, escaped surrogate pairs, malformed maps, duplicate names,
every first byte in the plan reader, instruction chains, status tests,
PC-aligned fact rows and CSS value slices. The one-million-per-entry
counts overlap in the same loop. The generator targets implemented
subsets, especially parameter arithmetic in web_expr_read. Success
there does not cover arbitrary programs. The native text comparisons
preserve signed-zero input bits. NaNs produce the same output class.

A second generator composes resource runtime scripts from four hook
families with prefixes, omissions, duplicates and reordered occurrences.
The unmodified Rust turn guard receives the same injected recovery facts.
The comparison checks prepared JS and either patched runtime bytes or
the complete first-hook diagnostic. Both entry points receive one million
inputs. Of those, 152,335 runtimes succeeded and 847,665 were refused.

The three complete-file sweeps seeded every kmutate fault with seed
1212. Of 173, 171 were refused. One changed an initializer always
overwritten on the only path reading it. The other changed a fractional
precision argument that JavaScript formatting never reads. Remaining
implementation files receive five sampled faults each. A compilation
refusal also counts as a rejected mutant. The TSVs retain the outcomes
and rationale.

Three small tests under the lane's repro directory still fail on all
three K arms. They demonstrate the missing transaction owner for a
Refresh, evaluator handles for a folded text length and the admission
of an attribute whose scalar value depends on evaluator results. Shared record
imports fixed a representation issue. They cannot substitute for those
providers. Rust remains required for these three partial files.


## Paint rules from the edits provider

The combined build now has the edits provider for all 13 paint parts.
web_dataset_collect checks fields in source order, calls web_part_rule
for every ordinal and interns matching CSS by byte comparison. Earlier
rules remain visible on a later refusal. An invalid slider thumb width
reports the provider's exact error. The caller supplies the kernel
registry bit for dynamic shadow colors. The 92 Rust cases cover all 13
parts, duplicate rules, reserved keys, runtime and omitted fields, and
failures after a valid part. The oracle clears the plan set before
each example, runs the original lower function, then captures its JS
or diagnostic and the complete ordered BTreeSet. K replays those on
all three arms and Wasm. The corpus contains 95 rule strings. It
does not claim registry lookups for arbitrary dynamic color tokens.

A second path takes NativeProps bytecode. The shared reader emits the
terminal stack as triples into scratch. web_dataset_program admits those
through the same collector. The Rust reference assembles each of the
92 cases with plan::asm and calls lower_checked on the compiled plan.
The 184 fixed cases check diagnostics, JS and 190 CSS strings including
duplicates across cases. The native generator uses a single literal pair
with a fixed two-string program and a changing string table. One million
values go through the original lower, web_dataset_collect and
web_dataset_program. The comparison includes NUL, CSS escapes and
refusals and compares every emitted rule. This generator does not cover
arbitrary programs. Constant plan evaluation, full layout lowering and
snapshot publication remain open. The expression adapter does not link
the paint consumer into the original crate. The combined comparisons
call its bindings directly.

## Audit reruns

The full sweeps on the three complete files and the five samples on
each other implementation file covered 248 mutations. Final counts
were 242 refusals and six equivalent changes. The sampled mutations
exposed missing checks for the pending and failed mutation fields,
page failure flags, the first invalid literal tag, simple scheduling
of a string and valid walks with empty tables and empty resource inputs.
The corrected Wasm probes also check the three merger metadata words.
The unchanged isolated dataset-format compilation initially failed on
unused frame imports after the shared record change. Its dependency
selection now omits the frame import. The sweep restarted with that
file and the four affected samples were repeated after probe changes.
The final results cover all 18 implementation files.

The first harvest and full Cargo run used the standalone library from
before packed field delivery. The private joined control build used
the Cargo dependencies directly while the long tests were running.
All 27 binding skips caused a failed Rust comparison, including the
program and field collectors and the two error writers. The focused
relink of the final standalone library recorded the same 57,523 calls
for all 21 original cases. The adapter does not call the new packed
delivery path. Rung 3 remains unearned.

## Direct inclusion in authored_data

The authored_data integration target compiles dataset-format.rs by path
as a module of its own crate. The original adapter's crate-root lookup
therefore failed before it could call K. That build diagnostic is in
oracle/failures/authored_data-before.txt. The module now imports expr_k
itself, so both contexts link through the same runtime binding. The
original test and the Rust checkout are untouched.

The first full run at 91ed8193 reached the authored_data build failure.
Its 2,701 mechanism publication cases passed. I stopped that run after
the compiler update to repeat every stage with the corrected adapter.
The new check runs the publication matrix separately alongside batches
of up to four test targets. Cargo still uses two build jobs. The matrix
has one test thread. The mutation sweep has one worker.


## Compiler update 6

The new compiler built the same K. The original test harness now also
compiles the generated comparisons through Cargo against the complete
five-group library. It reproduced every committed corpus and all 17
million generated comparisons. The controls caught all 27 skipped
bindings. No local copy of a shared web record was needed. Owner
algorithms and the mapping from the compiled plan to value handles
are still missing. A new function parameter cannot capture or retain
the plan and the action draft. The K layer already keeps its local
state in value records, private arenas and indexed scratch.

## Completed integration run

The complete check at 335a4d45 returned 1. All 21 focused tests ran with
K, including both ignored hourly cases. The library reported 451 passes,
four failures and 117 ignored tests. All 86 integration targets ran once.
They reported 581 passes, 47 failures and 133 ignored tests. This count
includes ten successful mechanism tests and takes the last libtest
summary per target because two fixtures also start nested test runs.
The doc test passed. The routes dependent reported 85 passes, six
failures and 21 ignored tests. The focused run overlaps the library.

The [lead library and integration control](../oracle/failures/stock-exact-static-web.txt)
and [routes control](../oracle/failures/stock-exact-web-routes-check.txt)
contain every failing name except the authored_data browser fixture.
The [separate stock run](../timers/oracle/failures/stock-browser.txt)
matches that missing rolldown/parseAst diagnostic at authored_data.rs
line 663. Name matches alone cannot rule out a different cause. The
failed exits and output excerpts remain in evidence.json and
oracle/failures. The default check remains red. The repository gate
timed out at 60 seconds. Its four checks passed individually.

## Shared plan and active walk at 3214567e

The binding predicate now walks the lead's shared plan. Its roots must
include every matching binding in a visible node, including a repeated
property. Returning only the first binding from a lookup would skip
reads. Ancestor traversal checks each enclosing arm against its baked
ordinal. The K recovery walk also includes region subjects and keys,
derive bodies, handler bodies and their authored argument expressions.
An exact status text binding is excluded. K expands resource argument
ranges, gate and each expressions and both matching page spans. The
adapter receives gate and status flags and calls the K turn writers.
The shared walk returns reached ids in slot mode. The active owner
continues to choose the initial seeds for that separate consumer.

The group join needs the walk, its private web_active_index helper and
its plan declarations. Pulling in active's entire account runtime also
required commands and event hooks, so the group join selects the exact
helper declaration from active/auth.lsrk. The view queries come from
shared/plan_view.lsrk. No view type or walker is redeclared. The old
web_dataset_walk operates on a distinct, already expanded format and is
still checked against the reference. It no longer implements either
dataset walk in the adapter.

Returning an imported row count directly in a K loop bound failed
Lean cutpoint checks. Local bounds, a helper to expand resource spans
and a separate scan of the six-word instructions passed. Both release
targets reported 1,518 approvals and 670 residual checks in isolation,
6,997 approvals and 3,647 residual checks with the joined peers.
The full check ran 2,723 standalone and 3,257 joined Wasm calls. All 1,240
standalone tests passed on each arm. The joined test file ran 184 paint
tests and lower's test_ce_order. The check requires every generated
paint name and records the peer test separately.

The reference harvest reproduced the 1,227 fixed vectors. One million
cases per entry passed at 19 entries. This includes random plan root
code, color property probes and the original gate rewrite differential.
The plan generator concentrates on expression bytecode. Hand-built
plans cover the other modes and invalid table and scratch boundaries.
All 43 group exports and two provider calls failed their independent
skip control. The field and program counters increment after checking
JS or errors and every published CSS byte. The median 500-rewrite
batch took 6.31 ms in K and 0.28 ms in Rust. Combined peak RSS was
12,204 KiB on Linux. This timing measures retained rows, not plan walks.

The first library run saw data-word in the unused private harvest
module. The publisher test scans even unlinked Rust sources and
correctly reported an unreserved marker. The diagnostic is in
oracle/failures/harvest-marker.txt. The integration installer now
removes the two harvest modules before compiling the adapter.

The extracted Length("A") regression originally emitted runtime JS,
dropping two CSS rules for a computed slider width. The reader now
uses the stdlib owner's UTF-16 unit count for literal text and retains
the numeric value in its stack entry. The original lower_checked and
the joined program now agree on the JavaScript, rule count and both
CSS byte strings for ASCII, an accented character and supplementary
characters. The separate regression run confirms the two repaired
cases on all three arms. Refresh still requires a transaction context.
The general evaluator and layout interfaces remain open.

### Mutation reruns and extra Wasm checks

I retained the recorded results for 14 unchanged implementation files
at 335a4d45 and reran the five affected files at 3214567e. The three
complete files together account for 173 faults, of which 171 were
refused. The partial files account for 228 samples. Scope, page, the
expression reader and the new plan inputs have 42 samples each. The
remaining twelve have five each. The combined ledger records 392
refusals, nine equivalents and no timeouts. The manual hook change is
listed separately and excluded from the count.

The new scope and page checks caught all three audit mutations and
all 84 sampled changes. For the plan, the only survivor accepts a
zero-length handler expansion. The shared helper always writes the
body before any arguments, so its shortest success has one word.

Ten expression changes survived the first sample. The rerun rejected
eight more with checks for exact buffer use, unequal arm locals, an
untagged derive, helper and scalar bits, and packed output including
a folded value. The two remaining changes affect zero-length results
from writers that always emit a number or a disposition tag on success.
The mutation build includes a private copy and packing test in
oracle/reader_probe.lsrk. The joined program independently compares
the resulting paint output against Rust.

The supplementary ./check.sh wasm run used both full-check binaries
with the extended tests. It passed 2,739 standalone and 3,277 joined
calls. The artifact and probe hashes are in oracle/wasm-replay.json.

### Joined dependencies after aa4e82d684

The full run started with the integration branch at 03cc742837. While
Cargo worked through the integration targets, the merge of aa4e82d684
added lower/witness_map.lsrk and lower/witness_review.lsrk to lower's
order. These are outside the standalone adapter's sources. I reran
./check.sh combined in a separate target directory on the merged tree.
The resulting combined.json is saved unchanged in
[oracle/combined-aa4e82d684.json](oracle/combined-aa4e82d684.json).
Both targets now report 7,021 approvals and 3,678 residual checks.
Both release builds passed, as did the 185 tests on all three arms and
3,277 Wasm calls on the new 742,656-byte module.

### Full integration at 3214567e

The full ./check.sh exited 1. All 21 focused tests reached K, with
57,246 calls including retries. The trace includes 62 calls to
web_dataset_plan, two to web_dataset_has_colors, twelve to
web_dataset_turn and three to web_dataset_guard_runtime. The publisher
marker test passed after removal of the private harvest modules.

| Selection | Passed | Failed | Ignored |
| --- | ---: | ---: | ---: |
| Library | 451 | 4 | 117 |
| All 86 integration targets | 581 | 47 | 133 |
| Documentation | 1 | 0 | 0 |
| exact-web-routes-check | 85 | 6 | 21 |

The focused tests overlap the library. All ten mechanism tests passed.
The failure names match the lead's stock logs except for the browser
parse test. The unmodified Rust control in
../timers/oracle/failures/stock-browser.txt has the same diagnostic at
authored_data.rs line 663 for the absent rolldown/parseAst module. This
comparison cannot establish the cause of every failure. The adapter
still depends on Rust for general lowering. No rung 3 credit.

The repository gate exceeded 60 seconds. All four component runs
passed independently, including 22 cap tests and 2,371 references
across 337 documents. [The check log](oracle/check-parts.txt) and
[the generated evidence](evidence.json) retain the failing exits.

## Second audit on the integrated tree at 31a620780c

The compiler is 3214567e. The first peer validation stopped at the
missing NumAction definition in vendor/num/records.lsrk. After copying
the owner's file, the check compared all six base files and sixteen
other dependencies, including the extracted number parser. The Linux
build now includes the window writer and ordinary map spans. Each
target had 1,565 approved sites and 683 residual checks standalone.
The joined results rose to 7,068 and 3,691. The fixed replay passed
1,267 tests on each arm. The joined paint replay passed 184 cases and
one peer test. The Wasm artifacts passed 3,009 and 3,547 calls.

The reference now provides 1,253 vectors. The 26 additions exercise
script insertion and its panic boundary, shifting lexical frames,
invalid policy identifiers and status reads. The original case for
the final legal stdlib id comes from the existing policy enumeration.
On the 21 insertion and outer-read tests, the unchanged code passed,
the N4 mutant failed one and the N8 mutant failed six on all three
arms. These tests would previously have required Wasm to detect the
changes.

The generated Rust run compared one million inputs for each of twenty
entries. All one million scripts used the nonempty definitions from a
plan requiring Parsed. The eight-by-three matrix counts the generated
leaf and the extra wrappers. Wire tags are counted separately after
unwrapping one Some. For example, two wrappers on a number give tag 7.
The number payload is a random bit pattern including both NaN signs.
The exact returned string is the reference. The turn comparison had
152,335 successes and 847,665 refusals. All 47 independent bypasses
were detected. All 21 focused cases reached K with 58,434 calls,
including 762 outer reads and 426 policy queries. Ordinary map spans
and stepped calls have separate reference probes. These two bindings
had no hits in the 21-test trace.

The K window writer never accepts an incomplete hook at the end of a
nonfinal slice. The adapter presents its remaining bytes again at the
start of the next window. K counts matches across windows. A second
hit or a missing final match discards the accumulated bytes. The script
writer chooses prefix, provider order and suffix with a field cursor.
The host splits only at UTF-8 boundaries. In a separate native run,
2,308 comparisons passed across 35-, 48-, 63- and 128-byte windows.
The default controls also cross the 1 MiB production window. I did
not allocate a single 4 GiB string.

The paired 500-rewrite benchmark recorded medians of 18.36 ms for K
and 0.95 ms for Rust with 12,164 KiB combined Linux peak RSS. This
measurement includes active builds on the shared machine.
