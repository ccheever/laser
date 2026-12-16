# Contract CLI assertion study

The earlier verification and independent audit sections form a
development log. The final verification section and [evidence](evidence.json)
record the current check.

## Route segments

The minimal public fixture uses the invalid list in
tests/it/static_data_pages.rs. The oracle links the contract rlib and
checks the diagnostic ID for each of those sources. The segment answer
comes from the original private validator, included verbatim at build
time in the oracle alone. The extra vectors cover byte-class boundaries,
UTF-8 refusal, precedence, URL dot forms and a deterministic LCG stream.
The segment cases run independently of the page publication tests.

The validator borrows bytes and returns a scalar status. Base snapshot
007 supplies base_validate. A preliminary separator scan with a deferred
control error preserves the diagnostic for a control followed by a slash.
Testing the decoded dot spelling directly avoids allocating a lowercase
string. A real failure still needs its index and provenance from the
outer pass. The native checker retains residual bounds checks, including
the index after an encoded dot. These remain checked at runtime.

[Raw pairs](baseline.json) cover 410,000 calls per sample including
validation. Checksums all equal 734000. Across five pairs,
Rust had a median of 15.26 ms (range 14.69–16.09 ms), peak RSS 9,216 KiB.
K had a median of 9.94 ms (range 9.02–16.72 ms), peak RSS 9,216 KiB.
RSS includes startup and fixture compilation. This measures only the segment
validator on a busy shared host. The first link attempt using
release/deps produced E0463 "can't find crate". Reading Cargo's JSON
artifact list fixed it. kmutate refused 40 of 40 faults on segment.lsrk.

## Pages

K owns the typed validator, credit, pattern substitution, canonicalization,
and a hash table of full folded URLs. The location sources are exact copies
from route/vendor/location. Both route/src/table.rs and route/src/location.rs
delegate these operations to location. Every path and query non-ASCII byte
is percent encoded by location/src/url.rs path_query. NFD, full case folding
and NFD again reduce to ASCII lowercasing on this domain. The pass checks
this invariant. A bucket hit requires full equality. Only successful
inserts advance the persistent cursor, so a failed growth or a short
collision report can retry over the same store. Attempts past the total
cap are represented by 16385, since no subsequent attempt can succeed.

The typed and segment oracles call the pinned private bodies. Path keys
use Rust substitution, encoding, canonicalization and ICU. The claim trace
and credit vectors use a harness model of the private loop. The original
tests exercise the actual loop with crossed routes, empty and closed
domains and literal collisions. The adapter now replaces the
entire Rust page module. K requests per-item calls and owns the ordered
outcome. Rust retains compilation, VM execution and trap details,
external table checking and BTreeMap conversion. The K implementation
is partial.

## Assertion values

Unchanged sources from engine/core-eval supply prefix value validation,
equality, UTF-8, debug escaping and byte writing. The join selects the
needed declarations from those files. Number rendering calls the mode 5
formatter from num on the original binary64 bits. K uses an explicit
stack to walk nested values, returns -1 on short stack or destination
and -2 on malformed values. The native adapter copies Rust values into
core-eval prefix order. The exact equality result, including incomparable
pairs, and finiteness of nested values are checked against Rust. The
public mismatch, NaN and condition messages come from contract::compile.
The generated replay tests exact and one-byte-short destinations.
Independent of this pass, the page-only adapted suite had exactly the
same 116 named failures as stock.

## Scenario actions

The K transaction maps each slot to an immutable old handle or a
staged replacement. The caller supplies payload cells and runs the
external evaluator. K checks declared writes and selects the snapshot
through action, validation, commit and rollback. The fixture in
assert_scenarios.rs constructs the original two-slot plan in the Rust
oracle. K replays its write-read-write sequence on three input triples.
The end-to-end Rust unit test runs the real bytecode over the adapted
scope. K also classifies route and clock references, checks refinement
values, scores lifted names and refuses the 65th action. The component
walk, substitution and wrapper synthesis remain in Rust. Replaying a
snapshot does not establish an independent end-to-end K compiler.

The first adapted suite with all three source modules in use matched
the stock failure list. Two seeded changes to the route substitution
guard made native execution stop advancing. Terminated the specific
stuck test children and added a CPU bound to new mutation runs. A
surviving NaN comparison warranted new differential vectors for every
value paired with infinity.

## Previews and dependencies

The preview writer uses base 007 JSON string quoting and decimal output.
The syntax adapter lends a header, option and node sequence. K checks
ranges, applies last-wins replacement, sorts keys by UTF-8 bytes and
selects components in walk order. Rust retains the syntax walk and
fallback expression debug text. It also decodes the JSON result into
the serde_json return type. The pinned preview fixture, empty document,
mixed options and repeated key are differential cases. The parser
rejects repeated options in source, so the duplicate case edits the
parsed fixture before calling both sides.

For why queries, the adapter extracts identifiers and view hits from
Rust syntax. K walks a reader graph to a fixed point, propagates
providers to injectors and maintains a sorted unique output. Eighteen
targets cover the pinned fixture and a synthetic graph with cycles,
fan-in, resources and multiple injectors. The original component reader
function is the oracle. The enclosing why queries still use Rust
for spans, caller searches and JSON assembly. Recovery order is in K.

## Scenario text and integration harness

snapshots.lsrk reads checked, length-prefixed slot names followed by
core-eval values. It zips before and after in authored order and renders
only changed slots, falling back to the full final snapshot if none
changed. The 30 Rust vectors include a missing tail, renamed columns,
Unicode, NaN, signed zero, non-comparable values, and empty state. A
short destination test tries every smaller capacity. A helper returning
a borrowed slice triggered LSR1002. Local tail and take bindings avoid a
second lifetime at the call boundary.

The first Wasm probe exercised segment validation. The expanded probe
runs all vector families including side effects on the page and slot
stores. The host writes little-endian descriptors in newly grown Wasm
memory. No test assumes the location of the compiler stack.

## Page diagnostic text

page_errors.lsrk writes the exact element and collision message. K now
writes the public pass and error ID too. The adapter attaches the span.
The element and collision differential uses 24 cases. Five call the
unmodified compiler on duplicate, literal and crossing-route collisions
and a typed mismatch. Other cases compare the private segment and type
reasons with the original Rust message templates. Redirect and encoding
failures exercise the pinned templates directly. This checks exact text
independently of whether a compiler input can reach the branch.

## Inputs and remaining gaps

The linked oracle is built from the unmodified workspace. For private
functions the harness also extracts exact definitions into the scratch
Rust consumer. It reads the assigned raw Rust fixtures and tests the
selected boundaries. It does not harvest every driver API call. A
credit and claim model, template-only messages, projected syntax events
and prepared values are weaker evidence than driving the corresponding
whole compiler passes. The adapted full suite retains the original
tests, and the stock comparison runs the same command without the
adapter. Neither a matching failure list nor a passing dependent
establishes rung 3 while bodies remain in Rust.

The shared record update did not remove the need for the join. The
private writer and the value helpers share their mutable context.
Only scalars and slices cross the ABI. Remaining integrations need
the upstream checked-file and plan producers described in NOTES.md.
No local duplicate schema or fallback implementation was installed.
No separate reviewer or performance panel ran in this lane.

## Initial verification

The full joined tests gave 831/831 passes in Native -O3, ASan/UBSan
and Pilot. The oracle checks 838 vectors. The twenty path operations
share one stateful test and twelve additional K tests cover refusal,
retry, handle checks and undersized loans. Node replayed all 838
vectors through the wasm32 ABI. Lean approved 883 of 1,392 sites on
the joined verification unit and 1,350 of 2,225 in the complete
release and Wasm builds. The remaining 509 and 875 respectively keep
their runtime checks. Many of the latter come from indexed loans in
the joined dependencies and cursor arithmetic. A successful build
does not establish that all accesses were statically certified.

Early audits admitted changes to corrupt chain handling, the distinction
between NaN and infinity, bad syntax ranges and propagation across
unrelated graph roles. Regression cases now cover short chains,
non-finite preview numbers, skipped node events, malformed reader
tails and a name used by different edge kinds. Mutation runs are
scoped by source and the associated vector families. The whole join
is tested separately. The audit uses 40 faults per source with seed 1.
The specific unchanged outcomes are in mutation-survivors.tsv.

## Initial results and limits

The linked Rust harvest matched all 838 committed vectors byte for
byte. All 21 manually selected changes were refused. The seeded audit
rejected 317 of 320 changes in the eight group implementations. One
scenario phase check and two snapshot bounds checks are equivalent
under earlier or later guards. See [the three cases](mutation-survivors.tsv).
The differential run, independent module audits and two suite runs
were collected separately under the same pins. Each staged module was
compared byte for byte with the checked-in implementation before
combining the initial observations. The latest evidence supersedes
these initial counts.

| Cargo run | Contract passed | Failed | Ignored | exact-agent-mcp passed | Failed |
|---|---:|---:|---:|---:|---:|
| Unmodified reference | 2275 | 116 | 4 | 19 | 0 |
| Scratch adapter | 2275 | 116 | 4 | 19 | 0 |

Both Cargo invocations exited with 101. All ten assigned integration
cases and the inline scenario action test passed in both. The failed
test names matched exactly. The five failing targets were it (108),
llp1248_wave1 (1), pages (1), ported (2) and vnext (4). The first
failure reported a Table refusal for regions.container. This is one
observed symptom. No common cause for all 116 failures was established.
The repository gate passed, including 22 caps tests and the issue and
reference checks. The group remains partial on rung 2.

## Compiler update 4 audit

The update 4 silent findings inventory for contract/cli lists three unchecked
invariants and 110 false alarms. No such invariant occurs in this
group's joined source. The duplicate scan is clean and the join has
no signed i64 slice, arena export, large Wasm frame or arithmetic on
unbound f32 literals. The active compiler rejects unresolved calls.
All nonliteral eq_at comparisons are guarded for length. Explicit
negative and positive windows exercise enum variants, lifted action
prefixes and the route slot. Snapshot 006 matches all six base files.
The oracle rebuilds the Unicode Debug ranges over every scalar using
the pinned Rust toolchain and compares the vendored K bytes.

A deterministic generator composes nested values, controls, invalid
UTF-8, numeric bits, route spellings, reader edges and preview syntax.
The initial million iterations matched, including 32,259 short writer
checks. Each of 23 early-return changes to the generated ABI bindings
caused the comparison to fail. The instrumentation is confined to the
oracle. Negative controls never edit production bindings or the tests.

## Whole route declaration protocol

The scratch copy now replaces route_pages.rs in its entirety. K
requests lowering, reserves literals and redirects, consumes evaluator
results once in declaration order, selects the matching row and enum,
charges lists, checks elements, and controls the single final table
check. A per-row slot stores an item lease plus one, including empty
lists. Zero means no closed domain. Only the successful publication
path exposes these slots for the table and BTreeMap representation.
Failed passes accumulate ordered errors with the original spans.
Growth retries a completion without calling the evaluator again.

The adapter executes the external lowerer, evaluator and table calls
and lends their payloads. It converts the returned handles into the
public Rust object shapes. That interface is still Rust. The first
smoke run with the complete file replaced passed all ten assigned
tests. The protocol tests compare the public messages and IDs,
capacity, missing declarations, rejections and the final row mapping.

## Assertion and query requests

assert_flow.lsrk now drives operand reads and handles evaluation
failures, budget trap classification, short output retries, rejection
order and terminal status. An index of exact-plan derive rows owns
cache hits and handle publication. The Rust shim supplies the payload
cells and executes evaluator requests. The query cursor chooses file
read or stdin, overlay order after canonicalization, and full graph
or per-unit recovery. It also decides whether the result is partial.
The private request tests cover read and root failures, both overlay
shapes, empty recovery, missing syntax trees, multi-item rejection
and cache reuse. Matching definitions and projecting their metadata
still need the Rust AST and type views. Rust constructs serde_json
values for provenance and converts the preview document to its public
return type. These operations remain outside the coverage claim.

## Scenario step execution

The K cursor selects each statement, charges only actions, visits
preconditions before arguments, and requests the right operand only
for a two-sided expectation. An array of eight words carries the next
request, bounds, cursor, turns, local counts, index and first error.
Binding names are written by the same K entry when constructing the
wrapper and looking up the evaluated derive. The host supplies typed
values, actions and post-action invariant checks. It builds error
records with K text and the span of the current statement.

The Rust oracle extracted the ProductPicker base, two scenarios and two
negative sources from llp1223_002.rs. The successful scenario compilation
emitted byte-identical plan bytes to the base. Both failing inputs gave
the expected ID and exact messages, including the fourth action's state
and first action's slot diff. Twelve diagnostic vectors use the pinned
Rust templates. The focused K replay passed 22 checks on all three
arms, including short output at every byte, empty lists, malformed
completions, failed requirements and action budget exhaustion.

## Audit method on the expanded implementation

The comparison uses rustc 1.100.1 and the compiler selected by the
lane environment. The reference and adapter invocations use identical
Cargo flags on one disposable tree. Only three source files differed
in the adapted copy. All 382 files in contract/cli/tests, four in
agent/mcp/tests and the scenario unit test section matched the reference
byte for byte. The integration result still depends on the stock suite.

Seed 9d7587d83e5176c1 drives one million rounds of the linked native
comparison. Rounds cover accepted and rejected routes, actual
value formatting and comparison, control requests, cache and snapshot
operations, preview and reader projections and public message bytes.
The stream includes Unicode scalars, invalid UTF-8, nested aggregates,
line breaks, controls, all 256 tag bytes and raw binary64 patterns.
Invalid wire tags have a separate protocol refusal check. Rust value
oracles use valid typed objects. On mismatch the failing assertion
reports its operands or the seed position. This samples the exported
queries at their input boundaries. It does not claim whole-language
parsing or one million full CLI compilations.

Numbers cross the ABI as bits, preserving the sign of zero. NaN checks
use the class and the original equality semantics regardless of payload.
The rendered bytes and the special IEEE-754 failure explanation must
match exactly. The new value and turn entry points return decisions
or text. None publishes a platform libm result.

The update 4 native run completed a million iterations with 32,259
deliberately short writes. Disabling each of 31 generated K bindings
in turn made that run's short control fail. Each negative control
requires its own early-return marker and a panic. The logs show that
the comparisons produced those panics. The
binding substitutions live only in negative.rs in scratch. The Cargo
adapter links the original generated library. Wasm replay matched 856
vectors, including the twelve new scenario messages, and the module
was 90,135 bytes. Joined verification approved 1,294 of 1,852 sites.
The 558 residuals include 375 missing certificates, 171 nonlinear or
wrapping expressions and 12 untracked fields. Release native and Wasm
each approved 1,761 of 2,685 and retained 924 runtime checks. Some new
residuals are cursor increments and adding an offset to a result tag.
The active bounds and comparison checks remain in the code.

The probe scan and exact mixed-block counts are in
[repro](repro/README.md). The group coverage file has one entry for
each assigned Rust path. A search across the port found no duplicate
coverage rows. The four isolated probes deliberately fail name
resolution. No unbound calls occur in the production join.

## Update 4 integration comparison

Both offline unmodified suites exited 101. Stock and adapted each
passed 2,275 Contract tests and all 19 exact-agent-mcp tests, with
116 failures and four ignored in Contract. All ten static data cases,
the inline transaction test and the ProductPicker case passed in both.
Every failing test name and panic location matched. Comparing the
first message line after each panic found one difference, the elapsed
duration in forma_rows_check's worst-case write budget. Both runs
failed that budget. This comparison does not imply identical full logs.

The adapter build also reports an unused Code import and an unused
icu_casemap dependency. The Rust workspace manifest is unchanged.
K folds already canonical, percent-encoded ASCII URLs. The Rust
oracle still exercises the ICU reference. The first stock refusal
was for regions.container. Other tests included distinct failures,
such as an unrepresented border radius style alternative. These are
observed symptoms and remain outside the three editable source modules.
The stock failure prevents an integrated pass.

## Update 4 replay and mutation counts

The Rust harvest reproduced 856 committed rows. The final joined
replay passed 865/865 on optimized native, ASan/UBSan and Pilot.
Stateful path vectors share a replay, and extra private tests exercise
request ordering, invalid state and retry. Wasm passed all 856 rows.
All 32 targeted edits failed a K test, including removal of two page
guards. The initial malformed completion fixture returned too early
because its item count was zero. One live item and two route rows let
the UTF-8 and exhausted-cursor mutations reach their own branches.

The independent kmutate runs used seed 1 and 40 edits for each of
11 implementation files. They refused 437/440 with zero timeouts.
The three survivors are [equivalent](mutation-survivors.tsv). Each new
implementation refused all 40. The evidence combines the differential,
source-specific audits, final replay and suites. The initial eight
audits used the vector families current when they ran. Subsequent
page, flow and turn audits exercised the new families. The recorded
commands operated on the same implementation bytes and pins. The
default check rebuilds and runs all phases on the final corpus and
keeps both Cargo failures visible.

## Independent audit follow-up

The compiler selected by the environment had advanced to update 5.
The generator retains its original seed to make the stream reproducible.
The [audit response](AUDIT-RESPONSE.md) explains the independent
reviewer's hash collision, the runtime controls and the repository
gate. The additional fixtures increase the corpus by 61 rows.

* Six path claims enter both `/p/ek` and `/p/e0`, then repeat both
  through folded aliases and across route owners. Every 31st generated
  iteration also tests a six-claim chain. A prefix search through
  0–255 and 36 suffixes finds 76 pairs in matching buckets.
* Forty-nine rows cover matching and reference collection. A match can
  be a bare name, an unqualified or qualified member, an API or a
  qualified endpoint. The original CLI matched an unqualified API by
  its API name. Matching only the leaf would answer the wrong query.
  K compares the owner and dot in place. For reference collection K
  checks event bounds and UTF-8 before sorting offsets by identifier
  bytes and copying each distinct name once. The oracle includes the
  original private collector and compares the resulting names and order.
  Rust walks syntax and passes tagged events. It still finds callers
  and builds the JSON result.
* Six synthetic field selections cover absent, pure, external, repeated and
  multi-row fields. The lowerer's selector keeps only the first
  `pages` attribute of a row and drops that row when the field is
  external. A Rust set tracks the first `pages` field per row in these
  vectors. The adapted Cargo tests compare real checked-file cases. The selected
  ordinals determine whether to request compiled code and which source
  loans to use. The lowerer's public Rust API still accepts the entire
  checked file, so it repeats selection while compiling the plan.
  The vendored K slices come from `contract/lower/foundation/bytes.lsrk`
  and `contract/lower/expressions/asserts.lsrk`.

No compiler limit prevented these changes. The remaining production
interfaces are described in [the probes](repro/README.md). The group
requires no modification of the shared K schema. No coverage row takes
credit for Rust serde, evaluator execution or an unvisited driver test.


## Runtime observations on update 5

All 21 bindings reached in the full adapted suite were also observed
in passing tests. The initial six focused tests reached 20. The seventh
case, the static data workspace policy and provenance test, reaches the
derive cache. All seven passed in isolation and each binding omission
made a passing test fail. The check now rejects any observed binding
without a focused omission. The other 13 exports are tested through
the differential driver. Some run inside K without crossing a second
Rust FFI boundary. No direct Cargo call is claimed for them.

The only changed first line among the 116 panic reports was the
elapsed time for the worst-case write budget. Both exceeded the budget,
with 12.142509 ms on stock and 10.144601 ms on the adapted run.
The adapted build reported an unused icu_casemap dependency.

## Assigned integration cases on update 6

Each named test in `static_data_pages.rs` now runs in its own adapted
process with a fresh post-FFI record. Six cases reach the group. Four
cannot qualify as replayed through this adapter. The JSON-pointer and
path-validation tests stop before this group's passes, the syntax test
calls the CST parser and formatter directly, and the editor test uses
other providers. The case names and actual binding sets are in the
suite report. The test file remains untouched at rung 0.

## Storage changes on update 6

The pre-change rerun used the newly pinned compiler for native and
Wasm builds, the generated stream, Rust-free replay, targeted mutations,
both unmodified Cargo runs, controls and repository gate. Stock passed
2,275 Contract tests and failed 116. The initial adapted run passed
2,274 and failed 117. The additional failure was
`four_times_the_uses_compile_in_about_four_times_as_long`, with 250
uses taking 1.630339452 s and 1,000 taking 7.707352353 s. This
observation predates the new K storage. The full baseline is in the
update 6 baseline commit. Both runs passed the 19 dependent tests.

The new shared record has two u32 fields for a byte interval. Tests
exercise a short byte buffer before and after the boundary, absent
values, corrupt spans, nested values, duplicate writes, reading the
old slot within a turn and rejecting an uncommitted draft. The
original private `PureScenario::act` runs on a generated numeric state
in every round. The stored results are compared through the prefix
encoding. Both range bounds, the input and the preview number cycle
through signed zeros, infinities, a NaN and signed subnormal values
as well as arbitrary bit patterns. The assertion comparison uses the
reference's NaN rules. Copying an existing value preserves its actual
bytes.

The provider and injector indexes use a heap sort on declaration IDs
with a tie break by original ordinal. Two binary searches recover the
range for one key. The differential uses a Rust BTreeMap with vectors
of matching declarations. Equal keys, empty names, missing keys,
interior NUL and non-ASCII names occur in the fixed comparison. The
unmodified multifile test also checks the actual named provider of
a component injection.

The page list pass indexes top-level strings in already validated
values. It can revisit the stored bytes on publication without keeping
an array of Rust Values. Tests distinguish a zero-length string from
a non-string, reject invalid prefixes, and check 4,096 and 4,097
elements. The generated differential compares the indexed names with
`Value::as_str`. The external route table and VM still use Rust.

The shared row declaration can be imported directly. A local fixed
array of the same record does not support a writable slice, as the
[small probe](repro/rows/local.lsrk) demonstrates. Pilot tests exercise
the scalar row logic, and native Rust and Node exercise the mutable
array ABI. The payload mutation command tests both paths. The original
12 module sweeps retain the compiler pin in their entries. The three
new implementations each received a fresh sweep. The first payload
sweep motivated canonicalizing missing spans and eliminating a
redundant conditional write. The second sweep covers the final code.

A focused regression caught a short loan when a transaction left two
slots without initializers. K originally shared a single Unit byte for
both rows and needed two bytes to compact them. The host now lends the
used byte count plus one byte per slot. The generated driver also
checks the first snapshot with zero, one and two Unit slots and a
seven-slot mixture containing negative zero. The original two-slot
case failed at the host assertion on the snapshot return. The revised
loan passed all four cases and 10,000 generated rounds before the
full rerun.

## Verification on update 6

The final default check on 335a4d45 ran in one invocation. Rust 1.100.1
at the pinned Exact3 revision fa6a2bcc reproduced all 1,046 vectors.
The three-arm comparison agreed on 1,058/1,058 and Wasm on 1,046/1,046.
The standalone K run also passed. Lean approved 1,437 of 2,080 sites
during verification and 1,904 of 2,913 in each release target.
The million generated rounds included 32,259 short writes. All 43
binding skips and 45 targeted changes failed as expected. The three
new sweeps caught 118/120 faults on 335a4d45 and the twelve unchanged
sweeps retained 477/480 on 91ed8193. The [five equivalent changes](mutation-survivors.tsv)
had no effect at their guards. None timed out. The repository checks
passed all 22 caps cases, issue formatting and reference validation.

The adapted Cargo run recorded 30 distinct bindings after successful
K calls. Fifteen passing isolated cases reproduced all 30, and each
of 30 individual omissions failed its selected case. The other 13
exports have differential controls only. The scratch trees contained
all 382 CLI test files and four dependent test files byte-identical to
the pin. The inline transaction test, ProductPicker, all ten assigned
cases and all 19 dependent cases passed in both runs.

The full check exited 1. Both Cargo runs exited 101 with 2,275 Contract
passes, 116 failures and four ignored. The failure names and panic
locations matched. The first observed failure was a table refusal
for `regions.container` in alert_parts.rs at line 38. Only the first
panic line for the forma_rows_check write budget differed, measuring
10.814286 ms in stock and 11.001035 ms in the adapter. The growth test
that failed before the storage changes passed on both final runs.
The adapter still warned about unused icu_casemap. No common cause
for the 116 failures was established.

## Shared CLI integration

The lead published the seven requested operations across the shared
schema, diagnostics, scenario, scenario_scope, pure_scope, pure_cache,
context and source_table. The check stages the originals from the
checkout for imports. The six vendored base files match snapshot 007.
The integration branch advanced to compiler 3214567e. The current
measurements use this pin, including the segment results above.

The first consumer was the scenario evaluator. The shared arenas now
own allowed writes, cached derive lookup, binding by name and publication
after the last successful derive. They dispatch all six scope operations
while Rust supplies the evaluator, code and type checks. The action
uses one byte bank for all K-selected handles. An abort retains the
previous values. The shared cell includes a bool, which the compiler
rejects in an exported numeric slice. Restoring arenas from numeric
state on each callback is linear in the plan rows. This works around
the boundary at the cost of extra allocations. The cut test caught
a checked overflow from adding the slot count to the absent region ID.
The corrected implementation computes a new handle only for an
in-range store. A 64-bit program counter survives the dispatch.

The next consumer was vnext. Each pure constant scope receives its own
memo arena and byte bank. Cache misses request code and failed nested
evaluations cannot publish. Overlay publication retains the two aliases,
uses the canonical result first, and preserves the same loan through
partial recovery. The source table selects the unit, maps the primary
file even if already present, and fills only absent related paths.
The adapter still converts selected aliases to CompileCx for the
existing Rust loader. The first adapter build returned PathBuf for a
boxed primary path and failed E0308. The adapter now converts that
path at the ABI boundary.

The route consumer uses the same constant scope and memo. All three
consumers publish through cli_diagnostic_push and cli_diagnostic_write
in fresh suffixes of an ordered header buffer. Route messages keep the
ID and text produced by K on one lease. Prior lowering errors and the
external table error stay at their original return sites. The host
converts the completed headers to public errors.

The generated stream includes the original private scope, overlay
lookup and source resolution methods harvested from the Rust pin.
These run on the first 128 rounds and then every 256th round, along
with the two-slot scenario replay through the new dispatch. The
existing value, page and action comparisons run every round.
Focused Cargo tests detected changed IDs after successful K returns
for all three consumers. The tests compared the new strings directly.
The failure sites were llp1223_002.rs lines 53 and 741 and the invalid
segment case in static_data_pages.rs.

## Verification of the shared operations on update 7

Every Laser test invocation in the group names one file. The driver
requires the successful process exit and the three-arm result. Mutant
runs need an actual failed test marker, so a missing entry or build
error cannot count as a targeted catch. The local numeric array probe
that reported LSR0107 on 335a4d45 now passes 1/1. Its version 2 report
has one complete entry and zero entry errors. LSR1003 still applies to
the Boolean allowed field of CliScenarioCell. The adapter therefore
still needs the numeric state loan.

The first new sweep caught 34/40. Five survivors exposed missing
coverage of reads before recomputation, invalid store handles, a memo
with no entries, missing paths, and allocation failure for the span
table. I replayed each edit after adding the boundary tests. Only the
overwritten temporary flag still survived. A second sample caught
36/40 and identified the absent name, derive allocation and overlay
allocation cases. The new private functions accept bounded scratch
arenas for these tests. Their public callers keep the automatic growth
policy. The three non-equivalent edits all failed on direct replay.

The final sample refused 39/40 mutations with no timeouts. Line 77
initializes a temporary row that both branches overwrite completely
before reading it. Changing that initializer's allowed flag has no
effect. The twelve unchanged implementations on 91ed8193 and three
on 335a4d45 kept their recorded sweeps. Together the 16 modules
refused 634/640 changes. See [the survivor ledger](mutation-survivors.tsv).

## Earlier shared CLI results on 3214567e

This run preceded the provenance and component table changes.
The standalone K run had identical verification, build, replay and
Wasm entries. Lean approved 1,518/2,224 sites during verification and
2,034/3,138 for each release target. The separate shared test Wasm
build approved 338/449. Rust 1.100.1 regenerated 1,046 identical
vectors from Exact3 fa6a2bcc. The three arms agreed on 1,071/1,071.
Wasm matched 1,046/1,046 vectors and all 13 shared-operation tests.

The million generated rounds included 32,259 short writes. All 48
binding skips, five changed shared answers and 51 targeted mutations
failed as intended. Fifteen passing isolated processes reached all
29 bindings observed in the full adapted suite. Omitting each failed
the selected test. The remaining 19 exports have differential controls
only. Six of ten assigned cases reached this group. All three original
tests of altered diagnostic IDs failed with the changed string.
The repository gate passed 22 caps cases, issue formatting and
reference checks.

The full check exited 1. Only stock and adapted Cargo failed. Both
exited 101 with 2,275 Contract passes, 116 failures and four ignored.
The 116 names and panic locations matched. The first observed failure
was a regions.container refusal in alert_parts.rs at line 38. Only
the first panic message for the worst-case write budget differed,
measuring 12.192914 ms and 11.847256 ms respectively. The growth test
passed in both runs. Both passed the ten assigned cases, the inline
transaction, ProductPicker and all 19 dependent tests. The 382 CLI
test files and four dependent test files matched the pinned tree
byte for byte. The adapted build warned about unused icu_casemap.
The private reference methods stmts_assign and derive were unused.

## Provenance and cross-component references

[provenance_pass.lsrk](provenance_pass.lsrk) uses the source table
and provenance functions on app-root and path loans. The adapter passes
OS bytes on this Linux host. The generated oracle includes the pinned
file_for and attach_span bodies, including Rust Path::strip_prefix and
lossy conversion. It compares all four JSON fields, including file
absence, matching the root itself, nonmatching siblings, interior
separators, malformed UTF-8 and source IDs outside the table. The
root in these comparisons is absolute. The shared path implementation
uses POSIX separators.

Component names arrive as strings. K sorts spellings, assigns each
the ordinal of its first match and constructs separate provider and
injector buckets. The adapter supplies the projection, component
boundaries and query spelling. Each query reconstructs its arena in
linear space and time after interning. Retaining those tables across
calls needs a longer lived K syntax owner. The pinned Rust map loop
runs over generated syntax trees. It checks component order and repeats
for both lists and for the injector walk used in blast propagation.
The unmodified multifile Rust test observed both bindings. Replacing
the file after the call broke its parts.contract assertion. Removing
all providers after the call broke its App assertion.

The first 40 seeded mutants left five survivors. New guards cover a
zero-length path, an empty injection bucket and a cyclic chain that
must leave the destination untouched. The repeat refused 38/40 with
zero timeouts. Both remaining edits substitute one insertion path
for the other. The provider path checks every ID before calling the
same binding primitive in the same order. No partial table escapes a
failure. The ledger records both changes. All five targeted edits to
the new implementation failed their K tests. The standalone K replay
passed 1,074 tests, 1,046 Wasm vectors and 16 shared Wasm tests.
The linked Rust run matched one million generated rounds with 32,259
short writes. The two added bindings each failed the skip, replacement
and original-test omission controls as expected.

## Route ownership and slug checks

The lead marked both entries adopted in SEAMS.tsv. The K page pass
already claims the folded URL through cli_page_claim. The Rust table
checker borrows the strings indexed by cli_page_list and selected by
cli_page_lease. Only successful checks reach Rust map conversion.
No route K implementation changed during this review.

The linked generator rejects three changed results independently.
Replacing the first owner with the second in a collision reports 8
where the original map retains 7. A zero range suppresses a string
item. Flipping the lease selects a different value. In the adapted
suite the original crossing-routes test failed at line 494 after
substitution of the current owner. The message must name both routes.
Repeating the first range in a two-slug list produced the duplicate
intro diagnostic at line 564 in the closed-domain test. Both cases
passed before the substitutions. The checks require those specific
failures and reject an out-of-bounds panic.

## Verification before the second audit

The [full check](evidence.json) on 3214567e and base 007 exited 1.
The only failed steps were stock and adapted Cargo. Rust 1.100.1
regenerated all 1,046 committed vectors from Exact3 fa6a2bcc. The
standalone K results matched the full run for verification, builds,
three-arm replay and both Wasm checks. Lean approved 1,542/2,259
sites during verification, 2,132/3,296 on each release target and
565/790 for the separate shared test Wasm module. Residual guards
remain active.

The full check agreed on 1,074 three-arm tests, 1,046 Wasm vectors,
16 shared Wasm tests and 1,000,000 generated rounds with 32,259 short
writes. All 50 binding skips, 10 answer replacements and 56 targeted
mutations failed as intended. The per-file sweeps rejected 672/680.
The [ledger](mutation-survivors.tsv) explains eight equivalent edits.
Only provenance_pass.lsrk needed a new sweep. The other 16 retained
their input hashes and original compiler pins.

Fifteen isolated cases observed all 31 bindings reached by the adapted
suite. Each omission failed its selected case. Seven additional runs
rejected three changed diagnostic IDs and four changed query and
route answers. The repository gate passed 22 caps tests, issue format
and reference checks.

Stock and adapted Cargo both exited 101 with 2,275 Contract passes,
116 failures and four ignored. All failure names and panic locations
matched. The first message lines differed only in the measured time
for the worst-case write budget, 13.333936 ms and 12.855879 ms.
Both runs passed all ten assigned cases, the inline transaction,
ProductPicker and all 19 dependent tests. Six assigned cases reached
K. The 382 CLI and four dependent test files matched the pinned
tree byte for byte. The adapted build warned about unused icu_casemap.
The two source rows remain partial at rung 2 for the dependencies in
[the integration notes](NOTES.md).

## Second audit

The original component lookup allocated an output covering every
declaration and rebuilt its arenas for each key. The current build
sorts the names, interns by the first matching ordinal, groups the
declaration IDs in K, and publishes two immutable arrays. The cost
is O(N log N) comparisons and O(N) space to build. Each later lookup
uses two binary searches plus O(k) conversion for k results. The
adapter never allocates for the rest of the table during a lookup.

The [growth check](oracle/provenance_cases.rs) uses 97 spellings,
one provider and one injector per component. It executes both
directions for every component and compares every name in order.
The Rust comparison builds both original maps and converts their
lists to borrowed names as the adapter does. Each row is a single
sample on a shared host.

| Components | Queries | Returned names | K builds | Rust ms | K with conversion ms |
|---:|---:|---:|---:|---:|---:|
| 1,000 | 2,000 | 20,658 | 2 | 1.18 | 3.82 |
| 4,000 | 8,000 | 329,930 | 2 | 30.03 | 51.04 |
| 16,000 | 32,000 | 5,278,358 | 2 | 259.69 | 329.25 |

The output count itself grows quadratically with a fixed key space.
The regression check asserts two builds and equal answers at each
size. Wall time alone would be sensitive to load and result length.

### Paths and query boundaries

Both reported relative-root examples failed all three K test arms
before the fix. Further checks found that an empty prefix matches even
an absolute path and strips only its trailing separators and current
directory components. The new label helper preserves the leading dot
on a nonempty relative path and handles the empty prefix explicitly.
The shared operation still resolves ordinary paths and emits lossy
UTF-8. One million generated inputs use relative and absolute roots,
empty parts, non-UTF-8 bytes, dots and repeated separators, compared
with Rust Path. Cargo itself supplies canonical roots.

The 21 additional Rust vectors include bare and qualified names,
wrong separators and credit addition near the u32 boundary. The
four new K tests cover paths, malformed intermediate boundaries and
failure propagation. Each faulty implementation from the review has
an explicit control. The [audit response](AUDIT-RESPONSE.md) lists
the cases. See [the retained runs](oracle/retained.json) for the
compiler and input hash of each sweep.

### Verification after the second audit

The K-only run with RUST_TREE unset passed on 3214567e. Lean approved
1,551 of 2,274 sites during verification, 2,141 of 3,311 in each of
the native and Wasm release builds and 609 of 838 in the separate
shared test Wasm build. Native optimized, ASan/UBSan and Pilot agreed
on 1,099 of 1,099 tests. Wasm matched 1,067 vectors and passed all
20 additional shared operation checks. The Rust oracle regenerated
the same vectors from Exact3 fa6a2bcc with rustc 1.100.1.

An initial run stopped while hashing the lowerer selection test. It
followed an import from the original module outside the fragment
used by the join. The checker now follows the rendered test's imports
and hashes every vendored file in full. The 38 recorded refusals
before the interruption were reused only after checking their hashes,
compiler and failed test names.

The million-round generator used seed 9d7587d83e5176c1 and included
32,259 short writes. It detected each of 50 early binding returns
and ten changed answers in separate negative runs. Every one of
the 64 targeted edits failed a named assertion. The 17 sweeps
refused 673 of 680 changes with zero timeouts. The seven equivalent
edits have [individual explanations](mutation-survivors.tsv).

I checked the mutation hashes again in a separate clean directory.
The targeted runner had staged the six base files as flat imports.
The sweep runner also staged the same bytes under vendor/base.
After checking all six pairs against the originals I aligned the
two layouts. Each [targeted entry](oracle/targeted.json) keeps
the original hash for the run and the new one including the extra
copies. The compiler, commands, tests and input bytes are unchanged.
Both the original and expanded keys were verified in isolated stages.

I also extracted the committed K, shared files, oracle and base
snapshots into a new directory, without a Rust tree. Running the
K phase with LANE_ROOT and RUST_TREE unset in an empty target
produced byte-identical K evidence. That stage verified all 64
targeted keys with the new layout.

The full check exited zero, with raw Cargo exits of 101. Stock and
adapted Contract each passed 2,275 tests, failed 116 and ignored
four. Every failure name and panic location matched. Only the
write-budget measurement changed in the first panic lines, from
10.509308 ms to 11.260966 ms. The first stock panic was the
regions.container table refusal in alert_parts.rs at line 38.
All ten assigned cases, the inline transaction, ProductPicker and
all 19 exact-agent-mcp cases passed on both. All 382 CLI and four
dependent test files matched the Rust pin. The oracle emitted two
unused helper warnings and the adapted build warned about the
unused icu_casemap dependency.

Fifteen passing tests in isolation covered all 31 bindings observed
by the full suite. Each of the 31 omitted bindings caused its
selected test to fail. The same test with the stock executable
passed while failing the required K return check in all 31 cases.
Three changed diagnostic IDs, two changed query answers and two
changed route answers were rejected. Six of ten assigned cases
reached K. The repository gate passed 22 of 22 caps tests, issue
formatting and reference checks in 23.89 seconds.

The [provider probes](repro/README.md) now check the lead's plan
and lowering operations. The two wrapper and preset tests, one
route selection test and one value test passed independently.
The combined imports conflict on PlanArg or PlanLabel. No probe
claims the missing typed compiler, source graph or VM. The
[coverage ledger](coverage.csv) keeps all three source rows partial.
