# Viewport port study

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Interop
**Author:** Codex
**Date:** 2026-12-15

## Field lookup

[observed] The unchanged Field implementation from viewport_topology.rs
and the K lookup agreed on 166 byte strings. The Rust probe adds UTF-8
validation to match the K boundary. The 2,094 borrowed input bytes
require no heap allocation during lookup on either side. The first
21 pairs in oracle/baseline-first.json gave a median K cost above Rust of 23.63 ns
per name (paired bootstrap 95% interval 18.56 to 26.15 ns). The time
includes generated FFI and validation for each name. The shipping Rust
call starts with a validated str. This is insufficient evidence for a
switch. Keep Rust. The shuffled order in the plan was replaced by stable
fixture order followed by seeded byte mutations to ease reproduction.

[inferred] Checked byte windows and labelled calls were enough here.
Keep the explicit length checks before eq_at. No language change proposed.
Compare once per plan in a later integrated optimization pass. No independent
reviews were run. The lane brief excludes all three reviewers.

## Retained lists

[observed] The first 30 distinct list edits from the viewport unit filter
agreed on all three builds, including hook diagnostics. The emitter shifts
the suffix in a private byte loan after each unique anchor check. It uses
one output loan instead of successive Strings. The Rust boundary still
collects plan and dependency facts. The existing field benchmark is the
lane baseline. List timing and peak memory remain unmeasured.

[inferred] Keep the ordered hooks. Combining searches would change which
duplicate is refused first. No syntax change proposed.

## First paint

[observed] The guard uses raw numeric bits, base 006 display and JSON quoting,
and the sanitize group's script escaping. The integration reader passes
comparisons and truth values from plan analysis. A WebSpan imported from
types.lsrk identifies text without a Rust reference. The first enlarged
replay passed 225 tests. The stock and differential runs both hit the
pointer_style byte ceiling in oracle/failures/stock.txt. No byte change
is justified. The field benchmark does not measure the complete guard.
String constants use an internal arena for the quoted bytes.

[inferred] Keep six-word comparison records at the scalar boundary for now.
A shared descriptor could reduce the number of offsets to audit. No
language change is needed.

## Projected rows

[observed] K emits the readers, comparisons, counter hooks, gate replay,
rollback and retirement. The scratch Cargo run passed 16 unit tests under
the viewport filter and the 292 comparison publication cases. It retains
Rust isolation of resource reads, collection of action references, and
clock and expression generation. The writer accepts a caller loan and
retries on capacity. This has no integrated timing or memory comparison.

[inferred] The sampled order differs from Field::ALL for motion and
scheme. Keep distinct order functions and the comparison against the
publisher. No compiler change proposed.

## Pointer presentation

[observed] K selects subscriptions and declarations, checks read opcodes,
walks nested arms, combines visibility masks and schedules reverse derive
baking. The scratch bridge still uses the core evaluator, style bridge,
Rust sets, plan patching and instruction assembler. Private tests exercise
the reusable root arena, nested hide masks, stateful arm refusal and derive
reference accounting. The first mutation pass missed eight of 24 edits.
Adding the extracted field and region fragments and running private owner
tests on Wasm rejected all 24 in the second pass. The sample is bounded.

[inferred] Avoid recursive calls by carrying arm and propagation state in
an explicit pending arena. Iterating all nodes on each arm is a performance
risk. The current field benchmark gives no parity evidence for pointer
lowering. Retain the indexed Rust plan. No new language form proposed.

## Integration and ownership

[observed] The second pass moved arm dependency ordering, platform counting,
refresh matching and declaration isolation into plan.lsrk. The publisher
lends one vector of dependency codes with child counts and pane flags.
K returns the exact order and the navigation bit. For isolated reads, K
writes the alternate sources while retaining all resource indices.
The scratch adapter still clones the plan for that call. On pointer plans
K inserts sorted sheet keys, selects keywords and eligible styles, checks
the instruction stream, emits literal code and relocates arm indices.
The adapter consumes visibility and bake decisions and patches the plan.
Patch application, style conversion and the tables holding three sets of
resources and derives still cost Rust allocations. They prevent a claim of
complete ownership.

[observed] The original integration used Rust plan analysis and core eval.
The next build used unmodified K sources from the plan-analysis and
core-eval ports, selected by the two order files in vendor. The builds
share snapshot 006 and keep transitive base exports private. The linked
analysis scan and the evaluator are independent native archives. Their
checked ABI facades are called in scratch, with Rust supplying plan columns
and scalar, record or string replies. The evaluator owns bytecode lowering,
the stack, jumps and comparison semantics. The 17-word state here needs
no handle alias tracking because the observable result is a scalar. The
caller retries a pure expression with larger storage on a capacity signal.
No external effects are admitted. This does not verify general evaluator
or plan behavior in the viewport Wasm artifact. That artifact takes the
already selected facts.

[observed] Common byte operations in common.lsrk use a sticky i64 cursor,
unsigned decimal printing, exact anchor search and a checked move of the
suffix. The latter is sensitive to which hook fails first. A hook error
inside a tail loan originally left its diagnostic after the edited source.
Move it to byte zero on refusal. The independent Rust fragments now check
four retirement inputs, including the case where a style marker belongs
to a separate source. The style marker in retirement code must survive.

[observed] The 1,029 retained vectors include 101 refusals. One additional
test covers 166 field names and seven tests cover private state, malformed
inputs and small loans. All 1,037 pass optimized, sanitizer and Pilot with
the 200 million fuel allowance. The native and Wasm Lean counts are 697
approved and 210 residual on each. Residual sites keep dynamic checks.
The separate generator compares one million cases each for field names,
region computation, flat or inline calls, field validation, pointer styles
and DOM edits. It compares raw UTF-8 failures on the name boundary, and
1,491,985 domain refusals across the writer inputs. This is a sample.
Control characters, duplicate markers, empty names, maximum u32 IDs and
large nested fragments are represented. Neither resource exhaustion at
the full u32 limit nor arbitrary invalid plan graphs have been explored.

[observed] After adding plan.lsrk and switching to wire opcodes, two of
27 seeded faults survived. An empty keyword may have the same end as
the previous keyword. Equality at that boundary is valid. Testing every
opcode from 0 through 42 behind a known derive also exposes a changed
predicate in the allowlist. The bypass test replaces the call with empty
success independently on all 22 writer operations. Each mismatch is caught.
The fault selections, including the initial eight survivors, are retained
in oracle/attempts.json.

[inferred] A typed writer with a cursor would shorten every emission path.
The current labelled calls make loan direction visible. A reusable arena
outside the branch loop avoids the moved-value diagnostic on continue.
Neither observation needs a new language form for this port. A later
profile should separate plan copies, repeated ABI transfers, sorted vector
insertion and arm scans from the emitted byte cost. The field probe is
the only paired timing here. Its Rust self-comparison median was -0.031 ns
per name, with a 95% interval of -0.114 to 0.047 ns. The observed K gap
is much larger. The allocation comparison covers borrowed lookup data
only. No integrated memory or speed parity is established.

## Window inputs and the publication owner

[observed] The windows group landed during integration. The native build
stages its two final predicates verbatim from selection.lsrk. Both checked
sites were approved by Lean. The adapter packs node ancestry, enclosing
arms, pitch admission and property presence. K decides whether a list
belongs to an admitted window and whether any other site needs containment.
The capture checks each result against the corresponding list_window call.
The integrated path omits both references. This changes the implementation
of an input shared by list adoption, retention and DOM editing.

[observed] The publication path has more owners than this group can replace.
The bindings, shapes and census slices do not yet cover the full child
walk, branch inputs or interning tables. The expressions and styles slices
need live scope and patch inputs. The timer group has a wall time writer,
but this experiment still takes the resource owner's Rust clock fragments.
The frozen plan lifetime and deltas in NOTES.md remain required. Rust
packs the read queries, selects which analysis operation to call per field,
and adapts painted reads. No claim of complete ownership follows from
exact byte results.

[observed] The control and bypass trees originally reused one target
directory. After a stock build Cargo could no longer find viewport_abi.
No tests ran in that failed build. A separate target for the linked tree
restored the comparison. See the stale logs and isolated_target_recovery
in oracle/attempts.json. The current harness uses separate targets by
default. The first routes run also needed the target directory within
the disposable workspace for a nested command.

[observed] The captured viewport runs compared 12,964 writer invocations.
The selected vectors were byte identical to the committed corpus with
the window predicates linked. The repeated app added six ordered calls,
of which three were absent from that selection. The control and experimental
publishers wrote identical pages of 18,481 and 286 bytes. All six calls
replayed on optimized native, sanitizer, Pilot and Wasm. The engine
retained the selected row through a reorder and dropped the press from
the retired revision. A browser has not consumed this trace here.

## Failure boundaries

[observed] A separate replay of the repeated fixture now includes six
private limit tests. The checked cases include invalid row and plan
shapes, UTF-8 splits inside a valid buffer, missing status space, decreasing
offsets, overflowing orders and literal widths. A 611-byte scratch buffer
fits the five initial DOM edits in the small Rust fragment. The cursor
pair needs a further reservation. Its failure must leave the draft private.
Together the two K runs passed 1,037 and 12 tests on each native backend
and Pilot with zero fuel exhaustion. Wasm checks both sets of byte inputs
and field names. The fault driver also calls all private tests on Wasm.

[inferred] A test for failure alone can miss a swapped refusal. The second
driver changes a single negative return code to another negative code,
requires a successful build and counts only a runtime assertion failure.
It excludes search-internal absence sentinels, a final fallback after an
unconditional return, and allocator exhaustion in the quoting arena. It
does not cover every equivalent guard rewrite, out-of-memory condition
or arbitrary invalid graph. The kmutate run separately changes expressions.

[observed] All 51 single-tag changes failed their runtime assertions,
including the cursor reservation. All 27 changes in the final seeded
kmutate sample were refused with no timeouts. See oracle/refusal-faults.json
and the mutation entries in evidence.json.

## Previous integrated results and decision

[observed] With the reference branches removed the two suites logged
54,182 calls to web_viewport_emit. The unmodified web suite had 1,041
passes, 43 failures and 250 ignored tests. The routes dependent had 86
passes, 5 failures and 21 ignored tests. The five routes failures and all
43 named web failures also occurred on stock Rust. Panic locations and
first diagnostic lines matched after normalizing temporary directory
names. The stock web comparison reran only those 43 cases. This comparison
does not measure regressions hidden by the same assertion failing earlier.
The recorded failing logs are part of the evidence. The combined check
returns nonzero. The explicit ignored control passed separately.

[observed] The viewport failure is the pointer_style byte limit. The raw
document fits at 1,132 bytes against 1,191. Brotli costs 287 bytes against
278 on both builds. The topology and copy fixtures reached their 292
and 194 publication assertions. The optional session suite failed before
browser comparison. Its tests use a hard-coded temporary root. The CLI
attempt was interrupted after the library and conformance runs. The
required dependent is exact-web-routes-check. No tests were weakened.

[inferred] Keep Rust in production. Rung 2 covers the compared behavior
in four partial source files and the inputs from three Rust test files.
Complete publication ownership, unmodified green suites, browser execution
and a paired profile including integrated time and peak memory are still
needed for adoption. This lane's sample gives no evidence of parity. The
research and checks are local because the lane excludes external review.


## Compiler and ownership follow-up

[observed] The 91ed8193 join checks for duplicate names. The compiler
checks references on both targets. The group uses no f32 arithmetic or
signed 64-bit slices. Its largest production fixed array has 13 bytes.
The four variable needles are the hook anchor, interned names, keyword
equality and a CSS range. The private tests distinguish same-length
misses and matches at nonzero offsets. The shared field declaration
still comes from types.lsrk. No affected viewport line appeared in the
silent findings list.

[observed] The shared number formatter failed the Lean cutpoint check
on this pin. The isolated decimal scale function in repro/scale.lsrk
shows the two loops. Staging splits the remainder loop into a helper
only on 91ed8193. The checked-in vendor bytes match base snapshot 006.
The verifier still reports LSR1005 on repro/arena.lsrk. Keeping the
arena outside the traversal loop avoids that failure.

[observed] Selection of painted reads and of comparison or media requests
moved to K. The bridge borrows painted inputs through their public
accessors. The analysis library answers holds in K. The viewport library
owns the six field tags, watch masks, diagnostic and program bytes.
The native bypass keeps the Rust field enum for callers that require it
and dispatches the name lookup into K. No Rust paint implementation or
watch list remains in that build.

[observed] A flat region now requests an interned computation. An inline
region needs no such request. K orders the dependency codes and the
shapes K writer assembles the input list. The bindings and census owners
still need to supply the live scope replies. The provider for bindings
is web_viewport_enabled on the platform bit and region flags. A frozen
WebPlan contains only handles. See NOTES.md for the call.

[observed] K snapshots six words per platform declaration, then resumes
on success or failure of the caller's open specialization. The previous
Rust declaration map is gone. The row request distinguishes local, time
and projected work. The bypass links timers for wall time. The caller
still renders the gate expressions in order and lends the first one
and any baked value. The pointer evaluator obtains a fresh tagged reply
for each resource request. Passive checks use node and binding flags.
The style owner still records theme use and prepares the typed patch.
The bridge retains derived choices and commits plan edits.

[observed] The repeated field benchmark on 91ed8193 used 21 pairs.
K took an extra 18.55 ns per lookup (paired bootstrap 95% interval
18.11 to 27.43 ns). The duplicate Rust control differed by 0.07 ns
(interval -0.03 to 0.78 ns). The machine was shared during measurement.
The 2,094 input bytes are borrowed with no per-lookup allocation. No
integrated time or peak memory comparison is available. Rust stays.

## Mutation review on 91ed8193

[observed] The three-per-module sample with seed 1879 initially missed
two malformed descriptor changes. The script included private.lsrk but
left out limits.lsrk. Including both on the repeat rejected all 27.
The before and after files in oracle/audit contain the same changes.
The separate refusal run changed 56 individual negative return tags and
all 56 failed at run time. The code and exclusions are in oracle/refusals.py.

[observed] The default 40 changes per module yielded 317 refusals and
43 survivors in nine files. The first pointer run stalled on an inclusive
search bound with a missing interior key. I stopped that Node process,
added an empty search before the interior case, and repeated all 40
pointer seeds. The pointer TSV comes from the uninterrupted repeat. It
catches the inclusive search bound. The other eight modules used the
original private and limits tests.

[observed] The supplementary replay builds and runs the unmodified join
before applying any edit. It then checks the 43 survivors against a
stronger set of 31 tests and the committed Wasm corpus. This caught 28
changes including clock retirement, adoption at startup, the all-true
visibility mask and a non-passive branch. The remaining 15 are equivalent
for the reasons in mutation-survivors.tsv. The TSV does not record a
column. For common.lsrk line 70 both possible changes were rejected.
That is why oracle/audit.json has 44 replays. This is a bounded sample.

[inferred] The compiler update helped verification but did not provide a
live publication owner. The three examples under repro show what changes
with the same local descriptor when the scope, resource or style owner
changes its answer. Use those existing service boundaries when joining
the publishers. No new syntax or language change is proposed.

## Integrated result on 91ed8193

[observed] The linked web and routes suites made 54,138 calls. The web
run reported 1,040 passes, 43 failures and 250 ignored. Rustdoc then
could not find the exact_delivery archive. The separate unchanged
doctest passed after Cargo rebuilt it. Routes had 86 passes, five
failures and 21 ignored. Four first diagnostic lines initially differed
in their scratch directory prefixes. After normalizing only these roots
and random temporary names, the failure identities, locations and first
lines match all 43 exact stock web cases and the full stock routes run.
See oracle/comparison.json. These failures still prevent rung 3.

[observed] The differential capture matched its saved selection and
12,964 calls. The ignored control passed separately. The repeated fixture
matched both pages and all six calls. Its five frames include a dropped
stale press. The browser package remains unavailable.

[decision] Keep the topology source at complete, rung 2, and the list,
row and pointer sources at partial, rung 2. Keep Rust in production.

## Audit follow-up on compiler 335a4d45

[observed] With update 6 the unchanged snapshot 006 formatter verifies.
The ABI changes use a local record for the three derive offsets, a
borrowed arena for declaration lookup and mutable slices for the caller's
plan columns. The type checker caught a missing edit on the second buffer
and a test keeping a shared view alive over an exclusive call. Passing a
short-lived view to the matcher fixed the test. The specialization
callback is generic over Rust result and error types, takes the mutable
Rust plan and may capture other state. A named scalar K function parameter
does not express that interface. Snapshot before the call and restore on
success still gives the owner one point to apply the changes.

[inferred] For d saved declarations, indexing needs 2d+1 u32 slots in
addition to six words per saved row, before arena capacity rounding.
An allocation failure switches to the reverse scan. Linear probing may
still cost quadratic time on colliding names. For n derives, the packed
store needs 3n+1 offsets and n availability bytes plus the encoded
payload. Rust owns capacity across ABI calls. Copying the replies and
marshalling the entire node and region table for a single containment
query remain costs to measure. A shared plan generation could lend these
columns once, with invalidation when the plan changes.

[observed] baseline.json records 21 alternating pairs, 498,000 calls per
arm, with the original 166 inputs occupying 2,094 bytes. The extra 32
field cases are correctness inputs only. Median optimized Rust cost was
4.49 ns per lookup and K through the ABI took 22.91 ns. The median paired
difference was +18.38 ns with a 95% bootstrap interval of +18.24 to
+19.07 ns. The Rust self-comparison was -0.002 ns with an interval of
-0.010 to +0.070 ns. Both lookups borrow the same bytes and allocate
nothing per call. This measures the shipping field match with UTF-8
validation against the K byte boundary. It includes ABI overhead and
does not isolate the cost of validation. The shared host and small fixed
corpus limit generalization. No integrated parity or peak memory claim
follows. Keep Rust and profile a batched lookup and plan packing separately.

[observed] The linked publisher called the writers 54,138 times. All
43 failing web tests also failed on the pinned stock build. All five
route failures reproduced there too. The first diagnostics and locations
match after temporary path normalization. The measured K-only replay
repeated after integration moved from snapshot 006 to 007. The five
archives and Wasm bytes matched. AUDIT-RESPONSE.md gives the input
pins and the limits of this comparison. The current evidence supports
rung 2 and further experiments only.

## Shared plan and walk on 3214567e

[observed] The order for this pass was rows (794 Rust lines), pointer
(515), then lists (346). The three production commits are 6e47d9d3ff,
739abae536 and dabe319ae0. The published types are flat slices. Imports
in peers.lsrk resolve to the lead's View and Code conventions, the
active group's plan decoder and walker, windows selection predicates,
and the bindings version sorter. oracle/stage.py stages them beside the
joined viewport. The shared Rust adapter supplies the same word layout
to the linked publisher. The root hash excludes the imports. The compare
command separately checks the staged sources against the checkout.

[observed] The older refresh test encoded Pop as Refresh. On the pinned
plan wire those are 36 and 42 respectively. Both new action tests failed
before the correction (oracle/failures/seam-refresh-before.json). The
new gate check follows the ordered handler, timer and mutation targets.
It decodes the direct action's valid prefix. The Rust predicate does
not follow a resource or derive reached by that action. A gate uses
web_active_resource_inputs with only its own argument interval, including
when its row is detached from the current resource table.

[observed] Visibility takes the shared node, region, binding and arm
slices. The first-child query alone loses siblings. K visits all the rows
and applies the baked-arm filter before queuing children. A component
region is absent from the child index. An owner on either arm still
precludes a passive branch. A LoadDerive is literal only if the body
is unsettled and every reached instruction passes the same predicate.
Malformed bytecode and a short work buffer have different outcomes.
The linked host still owns the style patch, theme tracking and mutable
plan application. See NOTES.md for the missing columns and operations.

[observed] The list query climbs through arm owners and parent nodes
and stops at the nearest List or ScrollView as the window policy requires.
It checks the Virtualized property in the binding table. The bindings
provider supplies ordered child spans and a pane bit. K keeps duplicate
roots, traverses the active graph at pop time, and treats validated
derives as leaves. It selects the version inputs including owned slots,
live reader, router, resource page and mutation reads. Only derive calls
and scope replies use the live providers for version terms. The bindings
sorter preserves the distinct navigation entry even for equal bytes.
The adapter still asks for validation, pitch, leaf and pagination facts,
shape environment and a name interned in the live census.

[observed] The nine new comparisons in oracle/seams.rs each run one
million seeded cases. The opcode stream and literal checks call the
pinned plan decoder and literal predicate. The smaller structural models
cover a two-arm visibility decision and a list reached through an arm,
including a duplicate span, a derive and a gate. They cover a constrained
grammar. They do not sample arbitrary complete publications. The capture
build checks the real Rust decisions where the tests reach them. For
each of the nine generated workloads a separate process skips the K
answer and must fail at the named assertion. oracle/seam_tests.lsrk adds
private state, failure, capacity and ordering checks. The K-only replay
with an absent Rust tree passed 1,095 tests plus 12 fixture tests on
native O3, ASan/UBSan and Pilot. Both Wasm replays passed.

[observed] The field workload still has 21 alternating pairs of 498,000
lookups each on 166 inputs occupying 2,094 bytes. Median optimized Rust
was 4.51 ns per lookup and K via the ABI was 23.62 ns. The paired median
difference was +19.21 ns (95% bootstrap interval +18.16 to +43.31).
The Rust control difference was -0.011 ns (-0.075 to +0.108). Neither
lookup allocates. These numbers measure only field lookup. The native
viewport archive was 386,808 bytes. The list and pointer experiments
each materialize a View and sometimes a Code, even when a single query
needs few columns. The list stack starts at roots plus 32 u64 words,
with 384 instruction words. Visibility starts at 32 stack words and
192 instruction words. Both double on short storage. The version sort
also allocates a heap. Neither peak resident memory nor integrated
latency has been measured. Retain Rust. A separate performance pass
should measure lending each table once per plan generation and batching
visibility reads against optimized Rust at the publication boundary.

[observed] The 42-group source join at 03cc742837 with dabe319ae0
verified on native64. The lead held motion out of that join. Lean
approved 43,699 of 62,795 sites. This is a joined verification only.
The viewport library has separate native64 and wasm32 results in
evidence.json. See oracle/audit/seams/join.json.

[observed] The seed-1 sample covered the four changed implementations
only. The first 160 trials rejected 145 changes, missed 14 and timed
out on a reversed iterator comparison. A valid Refresh now comes before
the malformed-input probes so a reversed loop fails on its first input.
All 40 action trials then failed as intended. The first trials remain
in oracle/audit/seams and the repeat is in its repeat subdirectory.
Boundary cases exercise every changed arm of the length checks. In
particular an extra owner word on an empty plan must be rejected before
clearing it. That case distinguishes the second Boolean operator on
line 90 of viewport_visibility.lsrk from a later independent rejection.

[observed] After replaying every ambiguous position in surviving
changes, 159 of 160 mutations were refused. The rows.lsrk line 127
comparison is equivalent because a successful comparison has already
emitted nonempty bytes. See mutation-survivors.tsv. The separate
seed-1879 run rejected all 12 changes. All 38 explicit error-tag
changes failed runtime assertions. The private suite passed 52 cases
on optimized native, sanitizer, Pilot and Wasm builds. The evidence for
the other eight implementations remains on 335a4d45. peers.lsrk holds
imports only. No additional sweep was run on unchanged files.

### Measured publication results on 3214567e

[observed] The independent build used base snapshot 007, rustc 1.100.1
and the original Exact3 pin fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
Lean approved 946 sites and kept 403 residual checks on both targets.
The unchanged replay corpus contains 1,065 calls, including 107 refusals.
The Wasm build was 305,205 bytes and matched those calls and 198 field
names. All 22 writer omissions and nine additional omissions failed
their comparators. The selected 910 vectors from 12,964 capture calls
were byte-identical. Capture passed 28, failed one and ignored one.

[observed] The linked suites made 54,182 writer calls across all 14
required operations, up 44 calls from the previous run. Call counts
describe observed execution and are not a performance measure. Web
passed 1,041, failed 43 and ignored 250. Routes passed 86, failed five
and ignored 21. All 48 failures reproduced on stock with matching test
names, panic locations and first diagnostic lines. The size case
pointer_style measured 1,132 raw and 287 Brotli bytes with limits
1,191 and 278. Both the source and linked failures remain in the logs.
The explicit control passed and the two repeated pages (18,481 and
286 bytes) and five engine frames agreed. Browser playback still lacks
playwright-core. The main check returned 1 and the comparison returned 0.
The repository's combined gate exceeded 60 seconds at ref-check. All
four parts passed independently, including 22 budget tests and 2,305
references across 337 LLP documents.

[decision] No promotion. Topology remains complete at rung 2.
The other three source files stay partial at rung 2, and all three
test files stay replayed there. The active walk and the shared plan
view cover the queries described above. They cannot own the outstanding
live callbacks, mutable style and plan changes, or census interning.
No reviewer or external service was used under the lane's fences.

## Round 2 audit on 3214567e

[observed] The reviewer's three accepted changes were in the branch that
computes how Coarse and None differ from the default Fine sample. A test
of an unconditional pointer read does not exercise either side of this
operation. The stock apps now exercise both comparison operators and each
of the four constants. The masks occupy every point of the three-bit
domain. The rebuilt A3 produces two different answers, B1 four and B2
two. A successful compiler invocation alone never counts as a rejection.

[observed] The shared plan code iterator supplies one instruction at a
time. Repeated spans are references from distinct sites. They must not
be deduplicated. The K pass keeps u64 counts, scans bodies in reverse
order and releases their outgoing references only after the corresponding
derive becomes unreferenced. A million generated plan fragments agreed
with the pinned Rust instruction iterator, including malformed suffixes,
duplicate ranges, self references and empty bodies. K selected 546,337
rows across these inputs. The counters and release mask both matched.
See oracle/release.json. A skipped call and a replaced result each failed
on the first case. Rust retains the mutable Plan, enumerates each_code
and installs literals in K's chosen order. Each plan span costs 8 bytes,
each derive 18 more plus allocator and storage capacity overhead.

[observed] The earlier single-slice writer could ask the binding to
represent a length of 2^32. The segmented protocol separates a small
K-authored draft from borrowed field data. K carries the sanitizer state
between pieces and accumulates pointer differences across row blocks.
Only data returned by the draft calls is interpreted. A string containing
the placeholder bytes therefore cannot supply a second operation. The
two work buffers together take at most 786,436 bytes of payload at the
normal 64 KiB chunk size. The final String, input, descriptors, candidate
draft and ranges are additional. Group expansion scans up to eight times
over the records and can make an ABI call per record and requested group.
A batched renderer is worth measuring before using this on a large
publication. No 4 GiB allocation or allocator failure was induced.

[observed] The new 21 alternating pairs measure 498,000 field lookups
each over 2,094 borrowed bytes. The median K minus Rust cost was
+18.85 ns per call with a paired bootstrap interval of +18.05 to
+28.80 ns. The Rust control interval was −0.123 to −0.008 ns. Neither
lookup allocates per call. This is a regression. The microbenchmark
does not measure plan packing, the wide renderer, integrated memory or
the cost of ownership transfers in the live publisher.

[observed] The first detached run at 144e2ca9f8 finished every Cargo
stage. Stock failed 44 web tests and linked failed 43. The extra stock
failure was every_mechanism_and_pair_publishes at mechanism_matrix.rs:208.
The navigation-listener+design-mode pair reported Style(BadColor) for
TextColor. The same test file had identical SHA-256 in the pin and both
workspaces. A different answer on stock alone does not establish a K
fix. The check returned 1. The original evidence and failure logs remain
in oracle/audit/round2/initial. All other failure names, panic locations
and first diagnostics agreed. Both routes runs had five failures.

[observed] The next integration revision aa4e82d684 updated the sibling
shapes and timer producers. The viewport harness now assembles them
directly from their owners. This removes 19 private copies and consumes
the current plan-view and JSON imports. It also reads the owners' Rust
bridges. The other 45 manifest entries passed the content check.
No base file differed from snapshot 007.

[observed] The complete web assembly at aa4e82d684 stopped before Lean
on ten conflicting declarations. Nine involved the routing copy of
the route code and the evaluator vendored by bindings. The other was
web_split_stack from split and history. The initial smaller assembly
needed facts, then events and hooks, then controls for transitive calls.
With those included, the twelve-group assembly verified on native64
with 17,435 approved and 7,874 residual sites. See the exact inventories
in oracle/audit/round2/conflicts.json and subset.json. No group outside
viewport was edited.

[decision] Keep the shipping Rust. K can decide the release set from
immutable views without accepting a mutable Plan. The live style service,
specialization callback, expression printers and interning services are
still missing. NOTES.md lists the exact provider operations. No benchmark
here supports adoption and this lane convened no reviewers.

### Clean rerun at 1cdc9bec90

[observed] The detached checkout took about 40 minutes with warm Cargo
targets. The Rust-free check passed 1,110 plus 12 tests in three modes.
Native64 and wasm32 each report 1,010 approved sites and 415 residual.
The 1,073 vectors include 107 error results. The check regenerated the
14 paint guards and 29 comparison records from Rust, and compared 198
name cases. The six million generated writer and field cases, two million
comparison and scalar cases, nine million shared-view cases and one
million derive graphs used seed 1879. These counts refer to exercises
per operation. Several operations share the same generated input.

[observed] The full comparison and the standalone comparison each exited
0. All 12,964 capture calls retained the same selected 910 records.
The 54,182 linked writer calls covered all 14 required operation numbers.
Stock and linked web passed 1,041 tests, failed 43 and ignored 250.
Routes passed 86, failed five and ignored 21. Both viewport selections
passed 28, failed one and ignored one. No failure name, panic location
or first diagnostic differed. The initial mechanism matrix discrepancy
did not recur. The explicit control passed, and the two repeated pages
matched stock at 18,481 and 286 bytes. The engine ran all five frames.
The nine-byte Brotli excess and missing browser package remain.

[observed] npm run check reached its deadline during ref-check at
60.01 seconds. The four commands passed separately, including 22 budget
tests and 2,371 references across 337 documents. The earlier combined
attempt also exceeded its deadline. See oracle/failures/round2-*.

### Rerun at 11d2937f7e

[observed] On the lane checkout at merge 31a620780c and compiler
3214567e, the full check exited 0 after about 55 minutes with a host
load near 67. The Lean counts, 1,110 K tests, pointer guard controls,
23 bypass skip and substitution controls, release iterator and viewport
and routes selections all equal the 1cdc9bec90 values. The Wasm fault
trial fingerprints matched the recorded sweep, so the sweep was reused,
not rerun. Stock and linked web passed 1,037, failed 47 and ignored 250,
with identical names. The four added failures are app_data, modules and
data_split tests. They report a missing esbuild under
$HOME/.cache/exact/ts-tools. That host directory was removed after the
previous run. None of the four exercises viewport code.

[observed] Neither the expr-eval, census-maps nor style-parts seam
changed at 31a620780c. expressions/expr.rs and expr_print.rs are still
partial. The three partial viewport sources stay at rung 2 for the
reasons given above.
