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

The final archive, including the landed lower definitions, measured
15.091 ms in K and 0.792 ms in Rust per 500 rewrites by median, a factor
of 19.0. The Rust control was 0.796 ms. Combined peak RSS was 12,132 KiB.
baseline.json contains all seven raw triples. The shared machine and
isolated helper make the comparison unsuitable as a whole-page estimate.

The expressions group borrows base snapshot 006 validation unchanged.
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
base_validate from snapshot 006 in the same translation unit.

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
uses Rust to traverse arms and associate owners with frames.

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
the active walk. The walk itself belongs to another group. The temporary
harness at oracle/quick.py can relink the pinned Cargo test dependencies
with the injected test modules when a longer Cargo test holds the shared
build directory. The default check regenerates with Cargo instead.

## Authored attributes and resources

The field writer validates literal keys, handles option omission, emits
native spreads and defers nonconstant checks to the same JS helper as
Rust. Callers supply successfully admitted paint rules. We have local
copies of the data-name predicates until projection exposes a compatible
entry point. JSON and inline script escaping reuse base 006 scalar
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
full text and JSON dependencies and the facts and lower groups.

The later merge supplied web_function_helper, web_lower_with,
web_call_can_refuse and web_lower_definitions. The reader, policy
writer and linked script provider now use them. web_events_wire emits
the helper before checking uniqueness. The standalone row API must
return the missing-hook diagnostic even with zero output space, so it
retains the earlier ordered hook check. The same checker formats guard
errors. No Rust implementation runs behind a K entry point.

The stack group writer uses key entries and bytecode locations to recover
the half-open value ranges. It emits live and native groups from packed
triples. The scope and page tables now cover handler argument nesting,
finite guards, stepped calls, both simple status-text cases and the failure
option match. Six compiled handlers exercise zero, single and multiple
authored parameters. The page status guard also refuses a changed branch
offset in wasm. An ABI test checks that a range call clears the scalar bit.

Evidence covers 1,127 Rust vectors and two private tests. The 254 reader
cases do not exhaust arbitrary bytecode. The three complete source rows
are small writers. The three partial rows have differential evidence
only for the behavior listed here. The two replayed test files remain at
rung 1 because the full Rust test bodies ran on the native adapter only.
The expression fixture file has 18 tests. Twelve called the K binding in
the trace. The unclosed refresh, eager derive identity, lexical concat,
helper reachability, slot initializer and HTML transfer tests ran on Rust.

kmutate used seed 1212, all 68 available faults in number_rows and five
per other implementation file. This is a sample. Each unchanged control
must pass. The node probe checks exact bytes, short capacities, malformed
inputs and selected metadata on release wasm. Refusal can include a build
failure. The two equivalent changes have explanations in the survivor
table. Earlier survivors motivated negative UTF-8 tests, opcode coverage,
outer-read checks, helper and scalar metadata checks and branch offsets.

The integrated suite replaces the small writers, disposition table,
primitive, conditional, page and substitution functions and dataset
definitions. The printed script obtains helper definitions from K.
It uses the original lower_checked and plan plumbing. The broader
integration attempt predates that last dependency update. Its first
command was interrupted under disk pressure. Batching bounded the
number of test executables. The stale run was stopped during the
mechanism matrix to relink after the lower merge. No whole-crate pass
is claimed. The lead's stock failure logs contain all 18 failing test
names from the completed library, dependent and first two web batches.
Matching names alone cannot establish equivalent behavior.

## Final verification

The linked run after lower landed used the new native archive and the
original Rust tests. The separately traced adapter observed 47,289
entries from 14 named tests. The count includes retries with larger
destination buffers. The release facts, lower and expressions join
builds on native64 and wasm32. Its 393,331-byte wasm module passes the
same 2,282 calls as the standalone 154,751-byte module. The difference
includes other groups' exports and their full dependency closure.

The repository gate exceeded the time limit twice. The second run's
four separate commands passed all seven budget categories, 22 budget
tests, issue format and 1,978 references with zero unchecked. See
oracle/check-parts.txt and the timeout transcripts under oracle/failures.
