# Sheet and motion observations

## Number rendering

The first comparison extracts the unchanged private fmt_css_num source
and the arguments of its three assertions. K strips either signed zero
before testing whether a conversion through f32 is exact. It calls the
unchanged number module from base 006. All 41 outputs and short buffers
agreed on all three test arms. The two deliberate faults change the zero
digit and reverse the width decision. The comparison isolates a function
and gives no evidence about plan traversal or publication. The reference
build uses the pinned toolchain. No new language feature is needed here.

[Baseline](baseline.json) has nine alternating pairs, each arm emitting
127,300 bytes in 4,100 calls. The K wrapper allocates 350 bytes per call,
then checks UTF-8. Rust allocates its own String. The shared process
peaked at 2,244,608 bytes. There is no separate peak for either arm.
The observed range for Rust alone spans 1.53 to 238 ms. K took 6.20 to
351 ms. This does not establish parity.

## Declaration normalization

K validates both strings and builds a stable sequence in a local arena.
The last value in each complete group is retained separately. An authored
shorthand shares the group's position but stays after the collapsed
longhands. K scans quotes, escapes, nested parentheses and Unicode trim
boundaries. The closed name index is committed data from the styles
group's Print rows. A reversed sequence exercises all printed names.
The isolated reference takes the private functions unchanged and rebuilds
their style lookup from the same frozen registry. A wrong registry could
affect both. The full publication comparison must check this dependency.

The three-build run reached 108 tests. An optimized native comparison
matched one million seeded cases. Partial array import support required
a local value record. A first join failed with
`K line 182: place native imports before all declarations`.
The harness now collects imports before declarations, matching the lead.

## Motion

K uses the shared WebMotion record. An isolated reference compiles the
original detect, event, runtime, template selector and dynamic_style
bodies with plan and census fixtures. It checks every event in the plan
schema against seven combinations of property kind, ID and gesture fact.
Dynamic style covers all 256 bits plus one invalid bit. The reference
expression is fixed and shaped, so it does not exercise binding elision.
The script module is committed as literal pieces with photo alternatives
selected by K. SHA-256 uses snapshot 006. The isolated digest comparison
uses hashlib. Asset location, full Wasm validation and host I/O remain
Rust. The previous compiler's run passed 194 tests in total and 1,246
Wasm calls. Its mutation phase was interrupted by the compiler rollout.

## Sheet state

An opaque census loan holds the header and six words per CSS body. K
assigns IDs, charges each use and remembers only the latest document
number. That is enough because the only transitions are reset and
next_doc. The cache passes use deltas back to the same build. The
prepared suffix is unobservable on capacity refusal. K sorts savings
and assigns only profitable ranks. Resolution scans separate head,
shape, activation and tail windows. A document needs 32 extra bytes of
savings before a class can replace its inline attributes.

The native build with the updated checker passed after extracting the
initial file loops. On the prior spelling all 226 tests passed on three
arms despite a Lean cutpoint refusal. This distinction matters when
attributing regressions. The shared style escaper, mode predicates and
script escaper are selected by declaration for standalone checks.
Combined builds resolve these from their owning groups.
The private Rust fixture uses a minimal Document with the original
remap_ranges method. Its range trace covers one activation with a
trailing replacement, leaving complex multi-edit remapping for the
integrated run. The text table and JSON reader are from base 006.

## Oracle and boundary costs

One million seeded lists checked literal folding against serde_json and
the original resource quoting function. Another million marker strings
checked resolution and the used set, then installation and exact bytes.
The generators reuse three ranked entries. This gives broad variation
in marker syntax but little variation in table cardinality. Direct traces
exercise use deltas, two documents, four token forms, remapped activation
offsets, and failed writes followed by exact-size retries. The 50 JS
cases vary live values, linking, development and hoisting. The expanded
277-test run passed in all arms before adding export and site vectors.

Export cases enumerate the 64 subsets of ordinary requirements and the
256 subsets of photo requirements. The Rust fixture extracts the actual
required map. Reversed kinds and duplicate observations check the K mask
without constructing invalid Wasm. This does not test section decoding or
function typing. Binding eligibility uses original Rust reductions over
a one-row mock plan. Keep, pointer, link, literal, pin, retained mode and
tuple count are inputs to this comparison. It cannot detect a wrong fact
in the caller or a new definition of a plan bit.

The portable K API accepts u32 sizes. Physical storage, access to the
live object graph, publication maps and error conversion remain with
the scratch Rust adapter. A state mutation requires exclusive backing
storage from one sheet. K chooses the growth sizes. Physical reallocation still costs time
in the adapter. In K, linear interning and insertion by savings are quadratic for
large populations of distinct styles. The original map and comparison
sort have better asymptotic behavior. Neither the number benchmark nor
the repeated three-entry loops resolve that performance question.

The mutation runner closes each selected set of vector tests over the
declarations it uses. Only the test functions are exported in this
scratch Wasm. It requires the unmodified subset to pass and distinguishes
compiler refusal from an executed failing assertion or Wasm trap. Each
file receives two sampled kmutate edits when available. The property
table has no mutable expressions, so a separate edit corrupts a property
name. This is sampled evidence. It does not certify every condition.

## Failures exposed by the audit

The isolated dependency collector first missed a space-indented body
in digest.lsrk, yielding `expected a single indent after a block opener`.
Leading pairs of spaces now become tabs in the scratch copy. An early
binding test used a reserved local, producing
`[LSR0002] expected binding name; found out`. It now uses result.

Seed 1055 changed the range in resolve.lsrk line 58 into
`0..<=offsets.len`. The parser returned `expected exclusive upper bound
'..<'`. Count this separately. A third sample on resolve gives two
executable faults for that file. On state.lsrk the original sample
survived twice. Changing the guard at line 73 from or to and admitted
a malformed header or an exhausted document counter. Removing the
disabled branch at line 173 allowed ranking on a previously profitable
but subsequently disabled sheet. Two new private-state tests construct
these conditions.

The repeat run on the same state mutations rejected both changes.
No accepted mutant was waived.

## Differential checkpoint

The native64 and wasm32 release builds each reported 381 approved and
359 residual sites for the joined CSS unit. All 331 tests passed in
native-o3, native-asan-ubsan and Pilot. The 2,033 oracle rows include
41 numbers, 66 declaration cases, 1,013 motion cases, 320 required-export
cases, 81 sheet and expression cases and 512 binding decisions. Optimized
native comparisons matched four million generated inputs. Node checked
1,884 calls in the release Wasm module. The fault audit rejected 18
deliberate changes and 18 executable kmutate changes, with the invalid
range counted separately in evidence.json.

In addition, the lead's join.assemble on sanitize, styles, modes and css
produced a seven-module graph. The compiler reported
`OK (178672.33 ms, 0 diags, 1395/3212 checks deleted)` for laser check.
This separate joint check did not attempt Lean verification of the other
groups. The full system and the unmodified app tests are stronger checks
of the boundary than the private-function fixture.

## Integration and repository checks

After the next merge the lead joined a group's peer imports transitively.
The initial CSS-only join passed, but expanding the nominally unheld set
failed with `9 conflicting declarations, first: styles/support/printer.lsrk:
motion_easing_validate differs from edits/vendor/motion/linked.lsrk`.
The CSS order now includes the unchanged escape provider on its own. The
larger join assembled without conflicts. The style predicates and escape
functions extracted for the standalone tests did not change.

The repository gate passed all seven budgets but exceeded its 60-second
deadline twice. Node 22.23.2 reported 60.51 seconds and Node 24.18.0
reported 60.75. Both runs printed the following failures.

    caps tests: spawnSync node ETIMEDOUT
    issues: spawnSync node ETIMEDOUT
    LLP references and metadata: spawnSync python3 ETIMEDOUT
    Gate exceeded its 60-second budget.

Invoked separately under Node 24.18.0, the budget tests passed 22/22,
issue format passed and ref-check reported 310 LLP docs, 2,120 references
in 49,074 files, zero errors and zero unchecked.

The independent escape provider's header imports WebLayoutDefaults for
its sibling layout writer. Without that writer the partial graph gave
`[LSR0202] unused import WebLayoutDefaults from module types`. Vendoring
the unchanged 78-line layout sibling as well makes the graph self-contained.
With the explicit order, CSS plus automatic peers passed laser check
(1,025/2,340 checks deleted) and the unheld assembly took 471 source
files. Copies under vendor are excluded from CSS coverage.

## Persistent storage

Changing to compiler 335a4d45 reopens typed cross-file loans but an
owner still cannot lend its own u32 and byte arenas as mutable slices.
Both the owner method and a helper receiving its arena report
`LSR0107 unknown Arena method as_mut_slice`. The byte path also reports
`LSR1003 as_mut_slice requires a local var of type Arena[u8]`. Keeping
the pointer-free census loan lets the same sheet implementation serve
native and Wasm calls. A K capacity query now sizes the next loans. A
full output buffer alone no longer doubles an already sufficient
interning pool. Tests cover the exact byte boundary, an extra semicolon,
a finalized sheet and capacity arithmetic at the u32 limit.

## Compiler 335a4d45

Both native64 and wasm32 verified and built with 399 approved sites and
371 residual checks each. The additional capacity test takes the three-arm
total to 332. The 2,033 harvested rows were unchanged. Four million seeded
native comparisons and 1,884 Wasm checks passed again. The new fault on
the byte-growth threshold brings the deliberate count to 19. All 18
executable kmutate edits were rejected, with one syntax refusal tracked
apart. Changes in the set of sites moved the two sampled state edits to
sharing eligibility and use snapshots. The previous guard tests remain.
The number baseline above has been refreshed on this pin.

## Rust baseline for linked tests

The first linked pass and the stock run both passed all 19 shadow tests,
20 of 21 omitted tests and 2 of 9 active mode_pins tests. Rust ignores 32
browser matrix cases by default. Both runs failed the archived release
gate and the same seven mode cases. See [the stock output](oracle/reference-scoped-failure.txt).
The Rust archive supplied to the lane has no Git index. The scratch copy
stages only apps for the fixture's git ls-files. The fixture reported
60 stale input hashes, eight missing rows and two rows with no accepted
app. Do not infer byte drift from these input hash failures.

A fresh control export used the same compiled unmodified omitted binary
and its own output mode. It covered 68 accepted applications and 309
published files, totaling 5,787,206 bytes. Neither run modified the
official expectations. This supplementary comparison tests the full
generated files even for entries whose input hash has changed.

On compiler 335a4d45 the scoped run reproduced all eight failures.
The eight failure bodies matched after dropping Rust thread IDs and the
one-time backtrace hint. The comparison against the fresh Rust control
matched all 309 file records across 68 apps (5,787,206 bytes). See
[the records](oracle/publications.jsonl) and [the linked failure log](oracle/scoped-failure.txt).
The stock archive still fails. The comparison cannot qualify as a pass
of the archived test.

Test-thread observation established direct K use in 17 of 19 shadow
cases, 13 of 21 omitted cases and seven of nine active mode_pins cases.
The missing names include engine-only reads and validation failures.
Other threads may reach K independently, so these are lower bounds.
StyleSession is a test fixture without standalone cases. Do not mark any
of these files replayed on this evidence.

The latest partial join on 335a4d45 also passed laser check with 1,041
of 2,368 checks deleted. The unheld set of 38 groups assembled into
65,557 lines. The Node 24 repository gate repeated its timeout (60.83
seconds, caps tests, issues and ref-check reported ETIMEDOUT).

## Wider integration

The linked module filter passed the four original Rust tests. The test
threads all returned from K. Running the original Rust bodies also passed
the four tests. The first linked dependent run reported 84 passed, seven
failed and 21 ignored. Two failures were writes under target in the
scratch source tree. Cargo was using a separate target directory, leaving
the fixture with no parent directory for its reports. The setup now creates
the directory. See [the initial dependent output](oracle/dependent-failure.txt).

The linked web library passed 451 with 117 ignored. The four failures
requested the missing esbuild executable from the pinned TypeScript
toolchain. The authored_data snapshot differed only in provenance.json
in the second publication. Its HTML and routes hashes agreed.

The unchanged route binary ran again with the missing report directory
present and one test thread. Both report writers passed. It finished
with 86 passed, five failed, 21 ignored. The [retry log](oracle/route-retry-failure.txt)
retains the failures in region records, split size, keyboard mutation
anchor and the route source budget. All five names are present in
the lead's stock-exact-web-routes-check log. The lead's stock web
log also has the same observed provenance digest beginning e9c94f4f,
against an expected 2cdb808e.

At merge 4d183e23c9 the upstream script escaper began delegating to
a streaming implementation. The isolated provider selection now includes
the new function, its UTF-8 cut helper and the threshold declaration.
The staged mode predicates and style escaper were byte-identical.
The integration run in progress began with the preceding script provider
(SHA-256 6646e7a9a2c2c8a966fd27b6e0289f891541c085241c91fddad3c389d8cc6dbe).
The K sources in this group did not change. All seven base dependencies
also match snapshot 007 byte for byte.

[Independent stock controls](control.json) reproduced all five remaining
route failures and all four library failures. Stock Rust had 86 passes
and 21 ignored in the dependent, 451 passes and 117 ignored in the library.
See [route output](oracle/reference-dependent-failure.txt) and
[library output](oracle/reference-lib-failure.txt).

The dimensions target runs a filtered copy of itself in a child process.
Counting every result line would add one spurious pass. The collector
now takes the outer summary of each Cargo target. The original and
corrected counts agree on the scoped, module, route and library logs.
The additional seeded_web_delivery_mutations_are_refused failure starts
before any mutation. Four tests of the unmodified delivery.js copy
exceeded Bun's 5,000 ms deadline.

The updated escaper passed the same 332 tests on all three builds,
the generated and Wasm comparisons, and all the sampled mutations.
The new Wasm size was 231,305 bytes. The lead CSS assembly passed
laser check with 1,046 of 2,406 checks deleted, seven modules, no
diagnostics. This check ran under 335a4d45 before the compiler rollout.

## Compiler 3214567e

The 14-value shorthand array now uses the lead's WebSpan directly.
The former local duplicate had exactly the same two u32 fields.
The standalone source passed laser check after this change. Both
retained arena experiments still failed with LSR0107 and LSR1003.
The harness now requires version 2 of the test report, checks the
one expected file with status complete and matches every passing
name against the generated tests. A one-hour native limit accommodates
the load on the shared machine.

Lean approved 400 sites on each target with 370 residual checks.
The version 2 report confirmed all 332 tests on native-o3,
native-asan-ubsan and Pilot. All four million generated comparisons,
2,033 vectors and 1,884 Wasm comparisons passed. The release Wasm
was 231,367 bytes. The first attempt at reusing a sweep stopped
with `TypeError: string indices must be integers` because the name
of the report was also a loop variable for the replaced expression.
After fixing this, the run resumed from comparisons.json with the two
pins, source hash and complete replay file checked. Normalize, properties,
JavaScript and attributes needed new mutation runs because their closed
test programs changed. The six unchanged programs retain their results
from 335a4d45. The combined results reject 19 deliberate and 18 executable
sampled changes, with the malformed range still separate.

A direct single-thread retry ran the linked delivery executable with
`seeded_web_delivery_mutations_are_refused --exact`. The unmutated
JavaScript copy again failed before the Rust test reached its seed loop.
Several Bun cases exceeded their deadlines and other assertions also
failed. See [the retry output](oracle/delivery-retry-failure.txt).

## Shared plan view and sheet publication

The plan view is a table of words. The shared K functions count nodes
and step to a parent. The sheet requests only non-pin style bindings
on the selected node. It queries nodes and resources for retention and
link disposition, and reads literal expressions with the unchanged
plan bytecode walker. The isolated check selects that walker's closure.
Joining all six vendor files without the lead's text join produced
“plan_utf8 failed certify no_alloc, plan_reader_str failed certify no_alloc”.
Neither function is reachable here. The integration order keeps the
whole files so the lead can coalesce identical declarations.

K owns both file arenas and metadata matching. The caller lends the
output as temporary rendering room before K stores all files in order.
An insufficient buffer discards the private map. The adapter still
projects the plan afresh per call, which can cost quadratic work across
many sites. It also lends the retained sheet buffers and obtains pointer,
lowering, tuple and mode facts from Rust. No parity or complete row claim.

The focused three-arm run passed five tests. Three deliberate changes
and four kmutate faults were refused, including the exact output size
boundary. The first integrated build failed at the new adapter's direct
index of Rows<BindingsRow> (E0608). It now calls Plan::binding with
BindingsId. The original module and scoped Rust results in reference.json
are earlier controls with the same Rust pin. The fresh differential adds
one million comparisons of file bytes and remapped metadata.

## Motion assets and inputs

A second root owns two independent WebFile indexes and their byte pools.
The existing JS writer uses the output loan until the asset arena has
copied the bytes. A short hash buffer or asset buffer publishes neither
result. The root replaces an existing path and preserves unrelated rows.
Two focused manual faults and two sampled mutations were rejected.

oracle/gates.py links the adapter methods with small host fixtures and
the same native library. It checks the nonliteral binding in site.txt,
the first snapshot trace in traces.txt and the photo runtime vector in
motion.txt, with the digest of the three test bytes. The ordinary run
matched. Returning zero without calling each new entry made each of
six comparisons fail. This evidence concerns the new crossings alone.
It does not cover every earlier adapter entry. The fixture gives the
motion publisher admitted bytes. It cannot show validation equivalence.

The lead assembler accepted the 42 unheld top-level groups including
these changes (690 source files, 93,167 lines). This is an assembly
check. Verification counts refer to the standalone CSS group. The
linked CSS-only build passed four original module tests with four
direct observations. The three-arm CSS-only check passed 337 tests
and 1,884 Wasm calls, with 512 approved and 439 residual sites on each
target. The publication generator compared one million additional maps
against the original finalize_files, including range and file bytes.

## Combined evidence on 3214567e

Both native64 and wasm32 passed Lean with 526 approved sites and 440
residual sites. All 340 tests passed on native-o3, native-asan-ubsan and
Pilot. The six vector sets have 2,033 lines. The release Wasm comparison
passed 1,884 calls. Five generators each completed a million comparisons.
The normalizer now reports the count after the last comparison. The
mutation run exercised only plan, publication and motion_files. It refused
five deliberate changes and six samples. Identical closures carry earlier
results for 24 deliberate and 24 executable sampled rejections in total,
plus one parser rejection. This was a sample, not an exhaustive sweep.

The differential ran in a scratch checkout of the group. The outer shell
failed when it tried to save the exit code to zsh's read-only status
variable after the audit wrote evidence. The six bypass comparisons and
the measured normalization count ran separately against the same release
library. Before collecting evidence I compared the joined source and
generated replay byte for byte, checked the compiler and rustc versions,
and compared the linked library, generated bindings and adapter texts.
check.sh differential includes these two additional checks on a fresh
run. The four original module tests passed with four direct observations.
The CSS-only revision also passed 19 shadow tests. The broader failures
recorded earlier still block rung 3. The full suite did not finish in
the earlier session. Its last log was in paint_edits.

The adapters still retain the physical sheet buffers, call viewport,
lowering and mode providers, and obtain gesture and validated module
facts in Rust. Testing every adapter entry for bypass, generating
malformed module comparisons and proving matching refusal behavior at
all allocation limits remain open. Neither file is complete. The earlier
number benchmark measures no part of the new map overhead.

## Independent review follow-up

The reviewer found no wrong result in the claimed scope. The two sorts
were quadratic. The current normalization and class-order passes sort
stably with a left-run buffer, choosing the left item on equal keys.
The per-pass work is linear in the number of rows, plus the bytes
examined when comparing class bodies. The sort neither changes the
linear lookup used to intern a new body nor bounds the cost of many
equal-prefix string comparisons.

The large native differential constructs 120,000 reverse-ordered rows,
with a distinct decimal value on each. The first comparison took
932,986 microseconds in Rust and 1,045,852 in K. A second run took
554,165 and 1,015,216 microseconds respectively. Both compared every
output byte. The machine is shared and the input differs from the
reviewer's 1.9 MB example. The earlier number baseline remains a
separate timing and memory measurement.

The audit response lists the four new boundary refusals. The new K
guard tests additionally exercise invalid geometry, a zero-byte body
after publication, a missing file, a short JS suffix loan and negative
status propagation. A one-byte arena budget in the focused normalization
tests distinguishes failed sorting from success, and a short prefix
loan from a later declaration allocation error. The ordinary three-arm
tests use the unmodified K source.

An initial publication test used an invalid kind on an existing file.
A second check in sheet emission still rejected it when the first
guard was removed. Naming a path outside the file map isolates the
metadata admission decision. A looping merge mutant motivated a
30-second bound on execution of each focused Wasm test set. Compilation
time is outside that limit. Prior compiler observations and test totals
above describe their individual revisions.

The events provider can now answer the dataset predicate directly.
Only its declaration and its existing adapter method are selected in
isolation, with the same plan reader and shared string view as the
combined build. This removes a host-supplied gesture fact. The motion
row remains partial because obtaining and validating the module still
uses host services and wasmparser. K produces the files and hashes,
and Rust applies the updates to the existing host maps.

A plan initialization scan can resume on a UTF-8 boundary since the
only delimiter is a single byte. CSS declarations, marker references,
activation offsets and file bodies do not have that property. The
sheet protocol still needs segmented values and wide offsets before
an individual object exceeding the ABI slice length is covered.
