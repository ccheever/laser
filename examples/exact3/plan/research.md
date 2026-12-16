# exact-plan measurement notes

## Entry identifier

Use 200,000 synchronous calls per sample cycling through Snapshot_2,
x-y9, 9, A.invalid and longerName-100_12. Check 120,000 acceptances.
Warm both, alternate the order for 15 pairs, repeat Rust as a noise
control and report median elapsed times and paired changes. Measure the
optimized shipping Rust function and release K including generated ABI.
Both receive valid strings without copying. Count heap allocations by
source and the K no_alloc certificate. This is a leaf baseline only. Ran check.sh bench once on dc92ac9b.

[Raw samples](oracle/entry_baseline.csv) on Linux x86-64, release K,
rustc 1.100.1 -O3 with panic abort, one codegen unit. Median Rust
1,735,423 ns, K 941,402 ns. Median paired change −46.0% (inclusive
quartiles −46.4% to −45.8%), control −0.3%. No heap allocation in either predicate,
borrowed input and scalar locals only. No stack high-water measurement.
The harness link excludes cross-language LTO. Branch mix, ABI overhead,
machine load and caller inlining limit generalization. This gives no
evidence of integrated loading performance.

Three-arm entry test passed. Native and Wasm each agreed on 10,521 cases
including non-ASCII and invalid byte strings. Lean approved 12/12 sites
per build. Accepting any first byte made all three arms return false.
The initial harness used the shell rustc outside the pinned workspace
(`E0514: found crate exact_plan compiled by an incompatible version of rustc`).
Then the release crate required panic strategy abort. Resolve rustc from
the oracle workspace and match panic settings. All later links passed.

## Shared representation

The join keeps opaque descriptors and typed spans in one source.
Two three-arm probes exercise CodeError::at and range guards. Lean
approved 11/12 sites including their callers on native64 and Wasm32.
It retained the checked addition of start and length after the explicit
subtraction guard. The tests include an exact maximum and an overflowing
range. Record declarations without operations receive no coverage credit.
The schema writer must still generate typed row accessors. Within a
joined compilation unit field privacy relies on the accessor convention.

## Reader

The cursor holds its own last error. Sticky mode freezes that error
and progress. Reader mode can retry even after a short field. K validates
UTF-8 including surrogate, overlong and last-scalar boundaries. This
covers the portable check used in place of simdutf8. No exact-num subset
is needed here. f64 stays raw, including signaling NaN payloads.

The first version used `0..<span.len`. Verify returned
`reader.function 19 failed Lean cutpoint check` and the same message
for functions 20 through 27. Binding the field to a local before the
loop restored certification (LLP 0037, authoring evidence). Six tests
including shared types passed in all arms. Native and Wasm each matched
14,077 traces of 15 observations against Rust Reader and Sticky,
including format.rs's three full 64 MiB count cases and the text
alignment matrix. This exercises the string reader in isolation.
The Value decoder and whole plan are still Rust. Lean approved 124/134
sites on both targets. Ten residual checks remain. Thirteen independent
mutations in oracle/mutate.py returned false in their intended tests.

## Differential gate

The joined entry, types and reader check now runs 121 tests on three
arms and rejects 14 mutations. Lean approved 136 of 146 sites on each
target. The three large count inputs use the exact count and remaining
length in the embedded tests and actual buffers for both ABI runs.
Stock Rust passed 164 with three ignored. There is no integrated claim
from running the stock tests. The writer and pool streams are generated
first so the K implementation can replay them as it grows.

## Owned bytes

The writer, clone and owned string reader replay 269 cases on native,
including signed values, raw NaN payloads, empty text and text larger
than the initial allocation. Three tests pass on all arms and ten
mutations fail. Lean approved 97/134 sites with the writer harness.
A 1024-byte cap forces refusal inside both a word and a string. The
test inspects the preceding field, retries, then checks a short export
and a successful export with a sentinel. Arena has no slice loan on
this pin. Extraction copies to a measured destination. Wasm compilation
of an allocating entry fails on the missing LaserArena runtime.

## Strings

336 vectors include all four pool cases, both lending modes, every
truncation of the mixed-width fixture, nonempty enforcement, Unicode
escapes, pushes, clones and edits. The harness compiles the original
pool.rs by path with test visibility and links the release Reader and
Writer. Checking snapshots after each edit catches shifts in ID order.
K uses the same offset into a static input or a single owned copy.
It gives every store a session key in place of a pointer. It invalidates
the key on pooled edits. Keys do not model allocator address reuse.
There is no stable key guarantee between different sessions. Five
three-arm tests pass, 14 mutations fail, Lean approved 172/259 sites.
Capacity tests inspect unpublished state after refusal and retry.
Staging a replacement copies all owned text and raises peak storage.
No attempt to tune it.

The local UTF-8 helper substitutes for simdutf8. debug.lsrk freezes
the Unicode escape boundaries of the pinned standard library. The gate
regenerates and compares that property over all Unicode scalars. K
decodes, quotes and formats each scalar. No numbered base snapshot
has supplied these helpers. This group needs no exact-num operations.

Compiler dc92ac9b adds imports of public flat integer records. A shared
PlanText has a bool and PlanReader has a nested error. The owner API
also passes record arguments. Testing an import of PlanText returned
`public record fields require a fixed-width integer`. No source join
could be removed. The compiler changed during a check. Discarded that
run and added an end-of-run pin check. The new clean run still reports
`use of undeclared identifier 'LaserArena'` for Wasm owned storage.

## Integration and limits

The release plan suite passed 164 tests with three ignored in both
the stock and adapted workspaces. The exact-js-value suite passed 32.
Its type DAG builds a plan and its JSON comparisons call Value::to_bytes.
Neither suite calls the manifest identifier directly. Added the three
unchanged Contract watch tests as a targeted supplement. Those passed
under the test profile with default features disabled. The other 106
Contract library tests are outside that filter. A full integration run
does not by itself establish vector replay of any separate plan test file.

The adapter sends only copied messages between K sessions. The generated
binding supplies no arena loan. To return Rust borrows the adapter keeps
a published byte copy until an exclusive edit. This can copy the entire
owned store after each push followed by a lookup. It has no role in
decoding, assigning IDs, validating text, or checking equality. Static
loans retain the original input. The mutable session and output cache
also limit thread sharing. Reader::string validates to learn the result
size and reads again to export it. Rust validates returned bytes when
constructing its safe string types. Generated bindings are separate
from the crate's forbid(unsafe_code) boundary.

The owner's native build rejects the standalone --target=native64 flag
with `--target requires standalone check, verify, build or native test`.
Using the default native target works. The standalone release builds
and three-arm tests continue to give explicit targets.

## First four-writer join

At 310118ca all four slices and their group checks pass on the lead
host. Testing the whole frozen declaration set refines the earlier
single PlanText probe. 48 of 131 records qualify after changing
visibility in a scratch projection. The other 83 include noninteger
fields. A native values/page.lsrk client can import PlanPage directly.
The combined native build imported 25 names. With base text snapshot
002, both native builds approved 295/391 sites. Shared record parameters
and results still require a join. BLOCKERS.md gives minimal probes and
diagnostics. The compiler also accepts an unused private helper next
to a public record, though no build here relies on that.

Replaced the local UTF-8 implementation with snapshot 002 base_validate
over a checked subslice. The original boundary and overlong mutations
now target the vendored code in scratch. The Unicode debug boundaries
are separate from case conversion in the snapshot. Group launchers
target their authors' environments. Run their unchanged checks in
isolated copies, substituting only this lane's shell setup and supplying
the reader's newly vendored dependency to older join recipes.

## Envelope generator

The source of the three generated files is K. The test corpus runs the
stock Cargo binary on isolated schema inputs and compares the stock
pin with the original build directory before replay. K uses snapshot
002 text, number, JSON and digest modules and plan_schema_hash. It
removes prose and filters root fields per digest domain. It checks
frame names and order, distinct authority, order, operation and paging
constraints, header masks, row widths, field offsets and List property
IDs. The native job has fixed 8192-byte canonical JSON and tape bounds
for collection declarations. Pinned schema identifiers are ASCII.
The whole kernel and format JSON loans run in the full replay. The
group gate approved 968/1332 sites. The first mutation driver stopped
at `AssertionError: ('omit', 2)` because two predicates shared a suffix.
Anchoring the edit to the start of the intended guard isolated it and
all ten mutations now fail their designated tests.

The integrated check links plan_env_build into the real build script
in a scratch copy. The adapter only reads and writes files and retries
after the K size query. All three K outputs match Cargo's stock files
(485, 663 and 5,870 bytes respectively). The same unchanged suites
passed with both build modules bypassed and the K runtime adapter in
place. The combined scanner rejects repeated definitions and unresolved
plan_ or base_ calls before passing the sources to the compiler.

## Joining the expanded groups at 4c2a6677

An initial build failed with eight LSR0102 diagnostics for
PLAN_CODE_LAYOUT in the decoding and assembler paths. The code check
generated the constant in its private directory. The lead snapshot
contains the 854 bytes emitted by plan_write_check_code. The full gate
compares its size and digest to the code check receipt. Drop the lead
copy when code publishes its own production layout.

The two K builds succeeded with RUST_TREE, KPORT and LANE_ROOT unset.
Both approved 2,380 of 3,408 sites. Thirty of the 48 eligible records
are used here. The page now uses values/scalar.lsrk and PlanValue.
The initial isolated import omitted PLAN_NONE and PLAN_INLINE_CAP and
reported LSR0102. Taking those constants from types.lsrk along with the
two record imports restored the separate build (80 of 99 approved).

Envelopes now use plan_schema_read for canonicalization and the index,
plan_schema_is and plan_schema_count for lookup, plan_schema_codec and
plan_schema_width for known field sizes and plan_digest before hashing.
The large outer format and kernel loans only need a validated read
cursor. The pinned collection input has its own 8192-slot job buffer.
The six field families keep variable-length ranges on the caller's
input and publish new arena entries only after the group is complete.

## Envelope boundaries

The shared reader discards underscore-prefixed prose for hashing. The
Rust Envelope, however, denies unknown fields before generation. A fresh
Rust case with a root _note refused publication. The envelope job now
counts the original validated root members as well as the compact ones.
The expanded corpus has 24 accepted and 64 refused schemas. It includes
each missing root member, operation counts 0, 1, 256 and 257, the region
boundary, malformed JSON, unknown fields, wrong types and byte overflow.
All 89 tests passed on three arms. A separate run covered short and exact
output loans and unchanged end offsets on refusal. The earlier 426 runtime
field traces and all seven field mutations passed against the real schema.

## Expanded join at a4758abd

The code writer now publishes the complete 61-opcode layout. Its
854 bytes differ from the earlier projection. The lead removed the
old copy and compares both byte count and hash with the writer's
fresh output. The code check still omits base_validate from its
isolated generator source. A check of types, entry, reader and
code/generate reported zero diagnostics. The combined checker scans
for unresolved names before compiling and supplies the source in the
private copy. The code and lead copies of base number are identical.

Both native builds approved 3,056 of 4,371 sites with 1,315 residuals.
The imported build uses 32 names. Page field queries moved into
values/fields.lsrk and the separate import trial covers them. The
group order also includes the K number and shape operations. Each
group has its own integration adapter and suite. Coverage combines
their successful receipts by path. It does not imply a run with all
the Rust adapters linked simultaneously.

## Kernel and loan probes

The build script consumes only the List node and two kernel properties
for the body guard. The Rust projection produces the same file as the
original full input. Across 26 variants the K kernel function matched
seven successful suffixes and 19 refusals on all three arms. Four
mutations of the ordinal, kind and output choice were refused. Three
private loan tests and six mutations exercise rollback and invalid
borrowed descriptors beyond what the Rust types allow.

In an isolated missing-callee probe the compiler checked and built the
function that called an absent base_validate. The test then failed with
a Pilot binary operand type mismatch and both native results false.
After prepending snapshot 002 text the test passed on all three arms.
See BLOCKERS.md for the two-function reproducer.

## Keeping coverage attached to the right merge

The 4c2a6677 run took longer than a merge interval. The five individual
checks passed and the adapted suites passed 164, 32 and three tests.
The final aggregate failed when it saw build/check_code.rs at rung 3
in the next merge and rung 2 in the running check. The captured
manifests and receipts verified all 41 paths when paired. Subsequent
cycles take a git archive of the plan directory from the checkout
root before running the full check. This leaves every coverage claim
attached to the sources that the check saw.

## Whole declaration blocks

The collection harvest exercised 940 calls in 64 ordinary test cases.
The 251 successful collection calls supplied 32 distinct declaration
blocks including 235 ordinary, three projected, nine flat served and
four extended served occurrences. The largest holds 65,536 field names
and occupies 262,272 bytes. The native K replay matched all 251 with
the name, declaration and optional served suffix in a single loan.
The group gate also exercises every field separately on three arms.
The initial whole-block diagnostic was stopped after 16 minutes.
The largest block consists of a 128-byte prefix and 65,536 empty
names, each encoded in four bytes. Passing the full slice through each
helper costs a copy per call in Pilot. On a 4,096-name subcase the
three-arm test took 25.65 seconds. Handling empty spans directly inside
the loop reduced that run to 1.21 seconds. The K code retains the
original offset after each length word and validates lent spans before
writing. A scratch trial routing those writes back through a helper was
stopped after the direct loop succeeded. A hyphenated scratch module
name also failed in generated C. An underscore fixed it. BLOCKERS.md
includes the minimized compiler probe.

The full fixture command passed the same 251 occurrences over 32
distinct blocks on all three arms in 5.69 seconds. Lean approved 218 of
270 sites in the isolated native build. Across the 123 non-ignored
fixture tests, the combined harvest recorded 6,446 observations. All
eight driver reports reproduced the earlier hashes. A successful
declaration replay alone earns no claim for checking the body.

## Envelope boundaries and linkage

The independent envelope gate passed four loan tests, 26 kernel
projections and 89 generator tests. It also checked 426 field traces in
one test. All 35 targeted mutations failed on the expected assertions.
Lean approved 1,182 of 1,688 sites. The loan tests include the empty
name at the cursor boundary, length prefix cuts, invalid descriptors,
order width, insufficient capacity and rollback.

Two symbol tests use nm on their own binary. They passed with an
unstripped test profile and debug info disabled, first against Exact3
and again against the lead adapter. The ordinary suites retain their
three upstream ignores. An explicit stock run of the third ignored test
damaged_tail_allocates_no_full_body_copy exited 101. It got through the
Truncated assertion and failed at collection_allocation.rs line 199.

```
assertion `left == right` failed: 8906-byte body-sized allocations
  left: 1
 right: 0
```

The ordinary decoder copies a contiguous body. The collection writer
needs a loan that restores the region kind without that copy. The
test remains an open target even though it fails on the upstream pin.
Link checks on the two Rust binaries do not establish which functions
will survive linkage with the future K collection decoder.

## Paired typed fixtures

An independent parser walked 116 launch sets including 159 rows,
4,221 refusals and 5,945 terms. The typed collection stream covers
all 365 encode calls and 472 selected decode variants, 41 successfully
decoded. The declaration inputs include 3,548 write sites. Reconstructing
the wire fields from those observations matched the original 251 blocks,
even when the optional fields or order bytes were empty. The pinned
digest repeated on a second run with Rust 1.100.1. The eight original
fixture hashes stayed unchanged. The typed streams do not replace the
work and allocation assertions in the source tests.

## Compiler 378c10b8

Rechecked all 131 import candidates. The same 48 flat public layouts
work. Thirty-two names participate in the current production join.
The isolated page client passes with 80/99 Lean sites and both native
forms at a4758abd approve 3,059/4,378. The missing base_validate
reproducer now gets LSR0102 and the direct reader span.len bound
verifies. Wasm Arena, a.as_slice(), noninteger record imports, cross-file
record signatures and hyphenated ROM names still fail. The scanner
reported ten false alarms in schema and no value errors in these
groups. The full standalone envelope rerun on Rust 1.100.1 passed
the same 120 tests and rejected all 35 mutations.

## Capacity and first-error tests

The original 40-fault writer sample missed four edits. Two changed
the overflow branch on a buffer close to 4 GiB. A checked K append
now accepts a caller's exclusive end offset, with the ordinary Writer
passing PLAN_NONE. This exercises the same subtraction with a small
buffer. Tests also supply an exact-size output loan and a destination
too short for even the string length. Both private writer tests pass
on optimized native, sanitizers and Pilot.

The initial field sweep left ten changes undetected. A new bounded
store test checks the prefix at each byte of a declaration, projected
order, page, served part, site and pointer list. The retry test lends
an undersized descriptor arena, checks rollback to a nonzero offset
and tries again. An invalid operation followed by another complete
site must leave the first error in place. All seven loan tests pass
on the three arms. These tests concern private storage and cursor
state that the public Rust result cannot express.

## Launch work

The Rust fixture reader checks 62 additional observations. Unindexed
source, header and token lookup go over their own bounds at both scales.
Repeated instruction and text reads break linearity on separate counters.
The copied gates at three and 256 nodes exceed their charges. All four
overlong inputs have the same peak at 4,097 and 65,536 bytes. The eager
copy exceeds the limit. These are Rust observations for the launch
writer. They add no K coverage. The eight per-suite digests, typed
projection and 251-block digests are unchanged.

## Semantic join and coverage

On ff3c572c6 the 378c10b8 builds with and without native imports each
approved 4,623 sites of 6,240. There were 1,617 residual checks. The two
files in generated/ match the newly produced schema constants and typed
functions. The semantics snapshot of the latter is identical. The root
build uses 41 flat records from the sibling declaration module.

The intermediate 41-file view combines the individual successful writer
receipts carrying dc92ac9b. It includes all five digest tests, the two
semantics rows and the value and text writers' integrated claims. It
does not establish that those adapters work together or certify them
on the new pin. The two envelope rows use the lead receipt's own
differential and integration evidence together. A separate envelope
rerun alone cannot promote a build script to integrated.

## Fixed-width limits

The field rerun rejected 38 of 40 edits. The two equivalent cases
are explained in mutation-survivors.tsv. The account sample left seven
edits alive. Test the private emitter with a missing frame before the
first write and with short stores ending at the digest, policy, order
and codec boundaries. A budget of 485 bytes must suffice. This test
passes all three arms. A second writer sample moved the three remaining
edits to the word overflow path. Both byte and word writes now use
the same checked end test, with direct u32 cases immediately below
and across the maximum. Pool tests exercise one invalid store component
at a time and check ID and generation exhaustion. The first test with
fresh per-iteration arenas failed LSR1005. Scoping each destination
in a helper passed all four pool tests.

## Quoting

The second pool sweep rejected 38 of 40 edits. Its two survivors changed
the leading E0 threshold and reported success halfway through a quoted
scalar. A private three-byte destination stops after the opening quote
and two bytes of U+0800. A five-byte destination succeeds exactly.
All five private tests passed. Both survivors now fail the added test
and are part of the ordinary mutation gate.

## Repeating the entry workload on 378c10b8

The [15 pairs](oracle/entry_378c10b8.csv) used the same five inputs,
200,000 calls, acceptance check and alternating order. Median times
were 9,100,701 ns Rust, 2,005,560 ns K and 9,132,679 ns Rust control.
Median paired change was −32.8% with inclusive quartiles −77.7% and
−13.6%. One pair was 31.5% slower in K. The repeated Rust control
ranged from −14.8% to +250.6% relative to its paired Rust sample.
This shared-machine run is too noisy for a speed claim. Both predicates
still borrow the input with zero heap allocations by inspection.

## Schema output boundaries

The 40-fault generator sample missed the short end array on the inner
publication and the check after stripping prose. The outer ABI had a
short-output check of its own. The private entry now receives just two
end slots with initialized sentinels and a valid full declaration. A
separate compact root check rejects an object that loses its twentieth
member and a twenty-element array. These cases, the account limits and
the full generator pass on all three arms. A zero-length successful
JSON document is impossible at this interface.

## Span limits and failed string reads

Compare byte, code and iterator limits with a u64 sum for 192 triples,
including empty ranges and u32 overflow. All four shared tests passed
on the three arms. The tests cover all 38 internal status tags and
the unused code error fields. The writer has an explicit end offset
for private word writes, matching byte writes. A trial that skipped
the check wrote across a reserved end. Ignoring the reader error at
a past-end cursor tried to create an invalid tail. The writer tests
refused both changes. The ordinary mutation gate includes both.

The base 004 cursor uses two u32s of sticky state and writes into
a fixed slice. The plan reader preserves full-width needed and
available payloads and permits ordinary recovery. The plan writer
owns append and rollback over an arena. Retain those operations in
K. Base 002 still supplies UTF-8, decimal, JSON and digest work across
the current joined writers.

## Capturing the ignored tail input

The new optional damaged command writes in scratch after WATCH stops.
It retains every original assertion. It verified that the second byte
string changes only the body size and loses one final byte. The
instrumented run, like the original test, exited 101 after checking
Truncated with four needed and three available. It reported one
8,906-byte allocation where the ignored test requires zero. This
is a pinned Rust failure. No K allocation claim follows.

## Schema link test on 378c10b8

The production join has one text module. In the writer integration
test the generator and rows archives both exported the same seven
base text symbols when the lead supplied the reader's dependency.
The first error was `rust-lld: error: duplicate symbol: laser_base_compare`.
The scratch row reader now has private text helpers. The generator
keeps its exports. The targeted integration check passed 164 tests
in exact-plan with three ignored and three in exact-plan-observe.

## Mutation probes on 378c10b8

The Unicode boundary search in debug.lsrk had 23 possible mutations.
Seventeen were refused and four failed to terminate within 15 seconds.
These changed the loop condition, pivot expression or low-bound update.
The two equivalent changes are documented in mutation-survivors.tsv.
The low bound may skip the first boundary because the only caller
handles U+0000 first. The ternary pivot still computes the upper bound.
The account generator refused all 40 sampled changes after the partial
output tests were added. A sampled projection sweep originally let
eight changes through. The new direct tests check the return values
even when a later generator would independently refuse the input.

## Intermediate builder results

The format probes already recorded both sides of 92 finish calls,
but a final wire image loses which operation returned an existing
index. The separate builder command runs the same query, list_maxima
and format tests with 12 method probes. Two passes reproduced 648
operations and all original output hashes. Three primitive calls,
three string interning calls, two bounded list calls and a record call
left the plan unchanged. The typed arguments and returned IDs distinguish
them. Private pending values and cache state still require a construction
sequence. The snapshots alone cannot resume arbitrary builder calls.
This is test input for builder and gives no additional coverage.

## Writer refresh at d45a2a5d3

All writer checks now include their own dependencies. Schema keeps
the two text definitions from colliding by suppressing the row export.
The scratch tree uses the original launchers and sources without any
injection. The Exact3 tree exported to this lane has no Git directory.
Pass its companion pin to each writer. The combined gate compares it
with the root pin and compares each reported compiler revision with
the current pin. It also measures the compiler binary on both sides
of each check.

The writer receipts moved to 378c10b8. Several ledgers now use the LF
count. The lead keeps the assignment's 19,080 fields and reconciles
a one-line difference only after counting the LF bytes in the pinned
file and checking the final byte. These changes add several value
and semantic paths to existing rows without raising their status.

## Mutation results by source

[The sweep table](mutation-results.tsv) records 543 seeded changes
across 14 implementation files. It selects one sweep per file, using
the later pool, writer, account, generator and layout runs. The source
hashes name the implementation files. The harness evolved between
runs. The selected runs refused 472, timed out on five and accepted 66.
Direct replays after expanding the tests refused another 52. The
[remaining fourteen](mutation-survivors.tsv) have equivalence arguments.
The five timeouts are four binary search edits in debug.lsrk (15 seconds)
and the search for an absent table in envelopes/body.lsrk (90 seconds).
They are excluded from the refusal count.

Direct replays used the changed line from the sweep and the private
test that covers it, with an unchanged control on all three arms. If
the changed literal occurred more than once on that line, each position
was tried independently. Returning true on malformed magic initially
escaped the missing-key case. Without the type guard, a final number
with five digits takes six bytes to the end sentinel, just like a quoted
four-byte name. The numeric case caught the error. The shared tests
also check every public tag and limit numerically to catch accidental
renumbering. None of these test changes alters the shared declarations.

## Envelope rerun at 378c10b8

The first full rerun stopped because the check still expected four
loan cases after that suite grew to seven. The receipt showed seven
passing on each arm. Requiring all seven and all 24 private generator
checks passed. The five suites now contribute 7, 26, 24, 90 and 1
tests respectively. The last suite compares 426 runtime field traces.
Of the 88 schema inputs 24 are accepted. Of the 26 kernel inputs seven
are accepted. All 35 targeted changes were refused in the intended
test. Lean approved 1,194 of 1,702 sites. The standalone evidence is
rung 2. The root gate separately tests publication by the Cargo build.

## Table ID generation and lookup

The schema compiler supplies validated names, widths, typed rows and
digests. The codec's K generator packs the 60 directory entries and
259 fields in 1,796 bytes. It runs in Wasm without a Rust tree. A
short buffer refuses publication. Retrying with exactly 1,796 bytes
reproduced the output and left a following sentinel intact. The test
compared the widths' codec tags, targets and enum sizes with format.json.
The generator's Wasm build had 755 Lean approvals of 1,311 sites.
The lookup builds each had 32 of 54. On all three test arms the 256
Rust ID cases and constants case passed. The three planted mistakes
in name start, unknown label and digest position failed 60, 196 and
60 cases respectively. This tests schema dispatch at the pin. It
does not by itself exercise Plan loading, generation for other schema
versions or integrated calls from an adapter.

## Format-7 admission

The codec checks extensions before surface selection, then reads pools,
the whole directory, the row payloads and references in order. A paired
field must use two primitive reads to preserve the Truncated payload.
The passed-in scratch carries code and page projections. The K reader
publishes the borrowed view only after semantics succeeds. Header and
pool loans still limit its lifetime. Both row modes together match 1,949
real decoder calls on native and 1,948 on three arms, including the
paired owned and static calls at all 913 cut positions. The remaining
1,620,256-byte graph was run through the optimized ABI. All 40 accepted
images re-encoded byte for byte. Five runtime faults and three ID faults
failed their replays. The native codec probe approved 1,151 of 1,623
sites. These are differential checks, without a Rust adapter for codec.

## Structure images

K marks design-only values, cancels marks on table and instruction
references, checks body starts, sorts retained IDs and patches the
new code copy. The original tie-breaker failed at 33 IDs in three
repeating classes. The first ID was 0 in K and 30 in Rust. Each
instruction stores the rank, so stable ordering changes the result.
The revised ID permutation mirrors ipnsort for three-word items.
The local Rust 1.99.1 standard library documentation provided the
partition and pivot algorithms. All comparisons use 1.100.1.
K uses iterative ternary sampling, a bounded stack of partitions,
stable insertion on short runs and heap fallback. A u32 input takes
at most 62 partition levels and ten levels of octant sampling.
All 5,190 native permutations matched through length 65,536. All 16
captured images and ten generated images passed on three arms.
Restoring the original tie-breaker failed five of the ten new cases.
The Rust sort is unspecified, so retest this when changing toolchains.

## Generated entry and primitive reads

The first Update 3 trial streamed one million generated inputs per
operation through the native library. It compared 16 million calls,
including six sticky operations, with the original Rust trace. Every
primitive had both successful and failing reads. The string reader
accepted 360,248 inputs. An entry containing invalid UTF-8 is outside
the Rust str domain and expects refusal before the predicate. The
committed generator prints the first difference including all input
bytes. Fixed three-arm and Wasm replays remain separate.

## Negative adapter checks and generated strings

On 2f0700f0 the unmodified lead adapters matched the Rust checks in
the positive control. A scratch binding then returned the result
type's default before calling each of 23 K functions in turn. Every
run reached the selected binding and then failed the comparison or
a result assertion. The envelope control compares all three emitted
sources with the Cargo outputs. The ordinary build uses a fresh
unmodified binding and unchanged tests. The check compares the list
of test names and ignore statuses with that host's stock run.

The second generated comparison built the pinned pool file unchanged
with the stock Reader, then built the same driver against the adapter.
It compared results, every returned string in order and the reader
position on one million cases per mode. Both owned and borrowed modes
accepted 262,483 pools with empty pools permitted and 158,334 under
the nonempty policy. The owned string reader accepted 652,742 cases.
The remaining calls returned the same error and cursor as Rust.

## Codec integration and invalid typed IDs

The scratch Cargo adapter using K encoding, decoding and validation
passed all 164 active tests with three ignored. There were seven
processes reporting image results, six reporting decoded carriers
and nine reporting validation status. The 18 contract-lower attr_cuts
tests passed with both image and validation markers. This trial still
used Rust to generate the table_id module. A separate control forced
the generated bindings for masks, images, decoding and validation to
return before entering K. Each comparison failed as expected.

The standard projection of an optional reference as a u32 loses
information before validation. Some(u32::MAX) has the same row bytes
as None, but Rust still checks it against the referenced table. In
a header the corresponding mask bit is set and the four bytes appear
in the encoded plan. The distinction matters for the first reported
field when several references are invalid. The K options entries take
a presence column from typed callers. Normal decoded plans omit this
column. No shared type or wire layout changes.

The Rust structure generator directly writes table counts while the
regular encoder checks the 24-bit row bound. The K writer now applies
that refusal only in the latter path. Oversize structures can include
high count bits in a table ID, exactly as with the original operation.
The first small-input suite did not allocate an over-limit table.

## Codec mutation follow-up on 2f0700f0

The ten codec rows added to [the sweep table](mutation-results.tsv)
record six seeds per file except layout, which had only two. The initial
run refused 36 of 56 with no timeout. The private command used
`kmutate codec/FILE.lsrk --root . --run "python3 -B codec/oracle/fault.py codec/FILE.lsrk" --max 6`
with the stock and generated input streams. Replaying the same edits
after adding tests caught 18 more. Four were in the mask suite.
Two of the other fourteen terminated the native entry on an invalid
index. Their unchanged controls passed. The first validation replay
stopped at the missing DeriveOrder diagnostic in the projection.
After mapping both indices the unchanged control passed and the
forced unsettled bit failed test_plan_validate_44. The two remaining
changes have [equivalence arguments](mutation-survivors.tsv).
Together with the previous sweeps this accounts for 599 seeds,
508 initial refusals, 70 more after replay, five timeouts and 16
equivalent changes.

The [new entry baseline](oracle/entry_2f0700f0.csv) ran the same
15 pairs of 200,000 calls. The medians were 6,172,293 ns for Rust,
3,297,233 ns for K and 6,299,614 ns for the Rust control. The wide
spread persists. Neither predicate allocates.

## Builder pools

The first slice uses separate ID chains for borrowed input strings
copied into the pool and for completed assembler bodies. A duplicate
reuses its earlier range. A resumed builder indexes old strings from
the beginning so the last equal one shadows earlier IDs. The body
index starts empty. A value appended to data never shares a range.

The first native build certified 195 of 283 sites with 88 residual
checks. Against the unmodified Rust builder, 4,096 generated batches
made 1,050,624 calls each to string, code, no_data and data. K matched
the IDs, offsets, lengths and final bytes. Removing the last byte
failed every comparison. The two three-arm tests cover one Rust
batch and the resume boundary. Edits to string deduplication, code
sharing and data lengths each failed the tests.

The next builder comparison replayed 648 independently captured
operations in 32 of 39 stock tests. All output IDs, lengths and images
matched. The inputs include repeated primitive, record, bounded list
and string calls. The body operations all append in this sample. K
rebuilds the indices on each independent replay. The pool comparison
above checks repeated bodies without a reset. The seventeen tests
per arm include twelve observations and the separate finish boundary.
Changing a generic member or erasing an explicit maximum was detected.

## The 24-bit table limit

A native test allocated 16,777,215 list_maxima rows. Rust and K
produced identical 67,109,041-byte images. With one additional row,
both encoders refused and the two structure results still matched
at 67,109,045 bytes. The first adapter lost the name of the table
on refusal. Its assertion printed only "n > 0". The adapter now
returns the offending table ID plus one in the high word on this
failure. The rerun checks the panic payload in separate processes.

The combined builder scenario covers declarations and edits from
font faces to component slots. Its 2,406-byte pre-validation image
agreed on all arms. Changes to stable look ordering, the empty initial
argument list and the second timer gate failed the comparison. The
first version's final loop was beyond the Lean tracker's local limit.
Moving image projection and comparison into a separate helper passed
with 848 of 1,224 sites approved and 376 residual checks. The production
candidate never had this loop.

## Builder and codec substitution on 2f0700f0

In the [builder run](builder/evidence.json), the K owner held the
mutable candidate through all calls. Both versions ran the same 164
exact-plan tests with the same three ignored. The K version also
passed all 18 attr_cuts tests in contract-lower. The snapshot exposed
a way to test invalid intermediate states. We compared its 2,423
bytes even for an unpublished plan and disabled each of 94 session
bindings in a separate process. Every omission caused a mismatch or
a failed assertion. The session verification approved 2,258 of 3,570
sites. K initializes the blank plan as well as the generic stacks. This
revision lost the presence bit on invalid all-ones optional IDs. Its
Debug output omits the private indices.

The [codec run](codec/evidence.json) replaced all three build functions.
Seven separate omissions were detected. Every nonconstant lookup now
executes K including table names and digests. The Rust test interface
uses std and makes those two functions ordinary runtime calls. The
unmodified tests passed with the same counts as for builder. This is
a separate substitution. It does not show both adapters active in the
same process. Of the 2,062 native cases 64 succeeded and 1,998 were
refusals. The three arms covered 2,061 cases and 710 tests apiece over
all suites. Thirty seeded edits were rejected. A further seven million
generated decoder calls covered the seven variants equally. The largest
legal row count produced identical 67,109,041-byte images. At one row
over the limit the two panics identified list_maxima with the same text.

## Builder and collection mutation replay

Run the corresponding group check once and export its printed scratch
path as PLAN_PRODUCER_VECTORS. Set TMPDIR to a scratch directory.
The mutation replay compares the SHA-256 of each stock vector with
the committed receipt before compiling the altered K source. For each
builder file and for collection/write_sites.lsrk and
collection/pointers.lsrk run the following from the plan root.

```bash
f=builder/types.lsrk
kmutate "$f" --root . --run "python3 -B oracle/producer_fault.py $f" --max 6 --timeout 150
```

## Joining snapshot 006

Schema moved to Base 006 while the common source list still contained
002. The join stopped on digest.lsrk. The lead snapshot now copies
fields, text, number, radix, pull, ignore, json and digest from 006.
The production join uses these files once. Generator and mutation
launchers share the same order. Only the scratch source normalizes
the digest indentation. Both native builds succeeded with 5,923 of
8,374 sites and 5,927 of 8,378 approved. Both page targets built.
The EXCL guard additionally uses the unchanged 006 table.lsrk map.

The first framing sweep allowed a change from count zero to count two.
Truncating a block before the count never reaches that comparison.
Three additional complete blocks with counts 0, 2 and 255 caught the
edit. The 454-case probe passed on each of the three arms. Lean
approved 260 of 314 sites. This oracle stops before ordinary decoding.

## Builder mutation results and admission at 7e9f73504

The 14 added rows in [the sweep table](mutation-results.tsv) cover
all 12 builder files and two collection files. Of 84 seeds, 55 failed
immediately. The first 28 builder survivors failed after adding tests
of invalid spans and table indices, short loans, list and number
literals, default construction, type reindexing and row growth. The
unchanged replay passed first. Six changed programs exited Native(1)
and the other 22 identified a failing assertion. For rows.lsrk the
overflow predicate moved into plan_builder_run_fits. Its new test
reaches the boundary without a four-billion-element allocation.
One pointer sort edit is [equivalent](mutation-survivors.tsv).
Together there are 683 seeds, 563 initial refusals, 98 later refusals,
five timeouts and 17 equivalences.

The [admission probe](collection/evidence.json) passed seven tests
per arm and rejected 34 targeted changes. Its full reader approved
1,676 of 2,418 sites. The stock calls cover each public reader. The
declaration and normalized body stay in separate stores. The ledger
keeps collection.rs partial while the public errors, write projection
and substitution are under test.

## Invalid IDs in unvalidated plans

An all-ones ID does not denote a valid row. A public builder can still
receive it and the caller can inspect the plan before finish. Rust
preserves the distinction between that value and an empty option.
Three added stock cases check header router, type element and route
parent before and after resuming. Each reports BadReference at finish.
The same cases passed through the linked owner before the 94 omission
checks. Bit 32 carries the
presence flag in candidate cells. Header presence travels separately
to validation. An ordinary wire loan continues to have only 32 bits.

## Launch set port at 871cb5874

[observed] `launch/` ports src/launch_set.rs to K: terms.lsrk, graphql.lsrk,
body.lsrk, derive.lsrk and debug.lsrk. The work is in the derivation, not in
the types. Rust's `decided` recurses for each derive it reads and for the
first way of each branch. K runs one explicit frame stack instead. A
branch pushes a wrap and a frame that copies its caller's stack and
locals suffixes. Closing a frame applies its wraps innermost first, so
the If nodes are charged and built in Rust's order. The `Lookup` trait
becomes a `seeds` word. 0 is the index. Bits 1, 2 and 4 are the test's
three `Unindexed` seeds. K has no trait objects, and the seeds are the
only other lookups in the crate.

[observed] Correctness. launch/check.sh passes. `laser verify --lean`
certifies the code the public names reach: 743 of 1,169 sites approved,
426 residual, and the gate accepts. The 20 stock Rust tests pass. Then
a capture mode reruns them and records every derivation: 116 `derive`
calls, 6 seeded `derive_by` calls and 8 read-only checks. One lead case
adds 22 plans that Rust derives. K replays all 152 on native-o3,
ASan/UBSan and the pilot. Each must match the eight counters and the
Debug text of (rows, refused) byte for byte. Sixteen seeded edits are
all refused (launch/evidence.json).

[observed] Weak evidence, and what fixed it. The first mutation trial
on the stock captures refused 13 of 16 edits. It did not refuse:
- raising the 1,024-step bound by one, since no stock plan lands on it
  without first crossing 256 nodes;
- misreading a fetch's own Accept header, since no stock fetch has one;
- keeping the last fetch of a source name, since no stock plan has two.

The lead case adds Rust-derived plans for exactly these edges: gates of
1,008 to 1,025 jumps, own Accept and Content-Type headers, and one
source with two fetches. All 16 are now refused. The cost law
(`lawful`, `linear`) and the allocation counts (`held`, `constructed`)
are judged in Rust from the same counters K matches. They are not K
tests, so the K side shows equal counters, not the law itself. The
Rust allocation counts have no K analogue.

[observed] Authoring friction (BLOCKERS "Launch port"):
- Returning a `Slice` view needs a `project` parameter, so the code
  passes `PlanText` spans and slices in place.
- `as_slice()` works only on a local owner. A `var` cannot hold a slice.
- Recursion fails the Lean gate, hence the frame stack.
- `out` is reserved.
- Two limits cost the most time. `Arena.fill` replaces rather than
  extends, which silently emptied the source index. And the build's
  Lean cutpoint check refused `derive_by` without naming a cause until
  each loop had its own helper. The native diagnostic driver
  (oracle/diag.lsrk, diag.rs) found the fill bug in one run, after the
  three-arm tests had reported only "false".

[observed] Allocation. Each derivation fills caller-owned arenas:
nodes, children, names, value slots and cells, text, rows, headers and
refused. Its index store, frames, asks, placeholder flags, over list
and decided terms are the call's own. Rust allocates a `String` per
copied name and a `Box` per term node. K copies bytes into one text
arena and appends nodes to one arena. No memory baseline was taken:
K arena peaks against the Rust `held` counts are still open.

[observed] Time baseline (launch/oracle/bench.*, raw logs
bench-11-rounds.log and bench-31-rounds.log). Workloads were named
before measuring:
- W1: the Notes plan.
- W2: the captured plan with the most instructions (1,024 resources,
  8,192 instructions, 64 KiB of text).
- W3: the lead plan with 1,024 gate steps.

Rule: decode once, then time 2,000 derivations per run (W2: 100). Rounds
alternate K and Rust, with a repeated K run as the A/A noise control,
in one binary at -O3, `-C panic=abort`, the same inputs, and equal
checksums asserted. The host had load average ~200 on 96 cores, so
both runs are noisy. In the 31-round run pinned to one core:

| Workload | K median | Rust median | K/Rust median [min, max] | A/A [min, max] |
|---|---|---|---|---|
| W1 | 2,980 ns | 3,187 ns | 0.943 [0.619, 1.287] | [0.498, 2.037] |
| W2 | 1,251,641 ns | 665,163 ns | 1.817 [1.249, 3.549] | [0.651, 1.522] |
| W3 | 30,638 ns | 23,674 ns | 1.265 [0.721, 1.955] | [0.645, 1.595] |

[inferred] W2 is a measured loss: every paired round has K slower.
W1 and W3 are inconclusive. Rust stays in place. Likely W2 costs, not
yet separated:
- K decodes each resource row from cells twice per resource, once for
  the source counts and once for the pass.
- It copies names a byte at a time with `push`.
- It hashes with FNV and compares names with a byte loop.

Rust looks names up in a BTreeMap over borrowed `&str`. Each cost is
a candidate for the optimization pass: read each row once, use a bulk
arena append, and compare with `eq_at` on equal-length spans.

[observed] Host ownership. None in the derivation. The caller decodes
the plan and owns the result arenas. No integrated (rung 3) caller
exists yet, so the rung stays 2.

## Account classification, envelopes and paging

[observed] `account/` ports collection/account.rs, collection/paging.rs
and units.rs. classify.lsrk holds Plan::needs_account_classification,
account_call and resource_sources. units.lsrk holds each_code and
CollectionPlan::each_unit. envelope.lsrk holds AccountPartition
validation, the account origin frame and the CollectionPlan
classification cache. paging.lsrk holds Paging, its validation, the
query-name rules and the paged frame. Rust's `read: fn(&[u8],
Admission)` becomes a reader number (0 decode_flat, 1 decode, 2
decode_served_extended, 3 decode_extended). K has no function values
here and the four readers are the only ones in the crate. Rust's
`Box<Paging>` becomes an index into a caller-owned `Arena[PlanPaging]`.
The once-computed classification sits in the low two bits of the
existing `classification` word, and the bits above count the
computations as Rust's development-only `classifications()` does.

[observed] Correctness (account/check.sh, account/evidence.json, compiler
91ed8193):
- Classification. corpus.rs compiles every app and the account
  fixtures with the pinned compiler, derives 70 variants and adds 11
  PlanBuilder plans for edges no app reaches. K matches all 112 on
  native-o3, ASan/UBSan and the pilot. 27 seeded edits are refused.
- Envelopes. envelope.rs records 1,041 Rust results: every reader and
  admission on the account fixture and apps/notebook-auth, 20 byte
  edits of each frame, frames around plan edits validation reads, 40
  pagings on the served PRODUCTS source of contract-lower's tests, 10
  query names against 18 compiled URL queries, plan edits of method,
  body, pointer and URL, the tests' three single-reply uses, and byte
  edits of one paged frame. Each success compares the plan image, the
  declaration name, the policy, the paging, every unit and the cached
  classification. Each failure compares the refusal (and an
  AccountFetch source) or the format error. The release build replays
  all 1,041 through an exported probe. 52 records, one per op and
  outcome, replay on the three arms. 56 seeded edits are refused,
  including six early returns that skip K's work entirely (R9).
- Generated inputs (fuzz.rs, R11). One million iterations with seed
  20261215. Each iteration edits the bytes of an account or paged
  frame, draws a random paging, a random query name and a random URL
  against it, then replays every resulting record in K. That gave
  4,667,159 records with no mismatch. The query-name check agreed on
  all one million names, and the URL collision check agreed on all one
  million URLs. Every Unicode scalar went through the refused-character
  rule (1,112,064) and K agreed with Rust on each.

[observed] Weak evidence:
- No stock exact-plan test calls any of these functions. The inputs
  come from the two corpus oracles. They reuse the contract tests'
  sources (the account fixture, PRODUCTS and its single-reply uses),
  but the edits are the lead's.
- The AccountFrameWork counters are behind the dev-only `account-work`
  feature, which the contract library build does not enable. K now
  keeps them in a caller slice (account/README.md). They are compared
  with an `account-work` build of exact_plan on the nine frames
  contract/tests/account_work.rs builds, each once on fresh write sites
  and once on sites a previous wrap already advanced (18 cases). The
  first full run used only fresh sites. There every wrap counts one
  encode, so an edit that stored the constant 1 survived; the reused
  round refuses it. Frame site visits are zero on every input. No
  integrated caller reads these counters, so the claim is rung 2.
- sends_from treats an undecodable unit as a send. An admitted plan
  has no such unit, so no record reaches that arm.
- Removing the record-kind test in the projection check is equivalent
  on admitted plans: only a record type has fields, so an empty field
  range already refuses the others. It is not seeded.

[observed] Authoring friction. The limits launch met applied again:
`as_slice()` only on a local owner (frames copy an origin `Arena[u8]`
with a push loop), no view returned without `project` (paging texts are
clamped `PlanText` spans), no `+%=`, `out` reserved, one loop per helper.
The collection readers take 19 parameters, so each wrapper repeats them.
A workspace record would shorten every call. That is a types.lsrk change
for a later pass, not a language change.

[observed] Time and allocation baseline (account/oracle/bench.*, raw log
bench-31-rounds.log). Workloads were named before measuring:
- W1: classify the account fixture's plan (needs_account_classification
  and resource_sources).
- W2: decode_account of its frame with CollectionPlan::decode.
- W3: decode_paged of the items frame with a body cursor.

Rule: the same bytes, one binary at -O3 with `-C panic=abort`,
checksums asserted equal, 2,000 operations per timing, 31 rounds
alternating order, a second K run as the A/A control, pinned to one
core. The load average was ~100.

| Workload | K median | Rust median | K/Rust median [min, max] | A/A [min, max] |
|---|---|---|---|---|
| W1 | 4,280 ns | 1,423 ns | 2.986 [1.601, 6.522] | [0.873, 1.307] |
| W2 | 20,983 ns | 10,184 ns | 2.045 [1.563, 2.383] | [0.833, 1.385] |
| W3 | 18,551 ns | 9,267 ns | 1.941 [1.045, 3.745] | [0.478, 1.909] |

Rust allocates 14 times (1,126 bytes) per W1 operation, 48 (7,240
bytes) per W2 and 43 (4,482 bytes) per W3. K's W1 allocates only its
result and graph arenas. After one W2 decode, K's caller arenas hold
48 spans, 60 tables, 376 cells, 2 work words and 2 texts, beside the
caller's normalized copy. These are counts, not equivalent byte
measures.

[inferred] All three are measured losses. Every paired round has K
slower, so Rust stays in place. W2 and W3 are dominated by the
collection reader (frame, declaration, normalized copy, codec read,
check). The account and paging code adds one frame parse and one
validation. W1 rebuilds the dependency graph in arenas on every call,
and Rust's cost is near its allocations. Candidates for the
optimization pass: classify with one pass over resources and fetches
before building any graph, which is Rust's shortcut. Reuse caller
graph arenas. Profile the shared collection reader in the integrated
pass rather than here.

[observed] Host ownership. None. The caller owns the envelope, the
normalized and workspace buffers and the result arenas. No integrated
(rung 3) caller exists yet.

[observed] Review. LLP guidance asks for independent panel review.
The lane brief forbids other agents, reviewers and remote commands, so
no panel was run. The assessment above is the author's alone.

## Collection tests replayed in K

[observed] `collection_tests/` ports the five collection test files:
collection.rs with collection/projected_order.rs, served_extended.rs,
collection_add_id.rs and collection_allocation.rs. The tests keep their
Rust assertions. Their plans and declarations come from the Rust
builder, which K has no typed counterpart for. oracle/harvest.py reruns
copies of the files against the pinned exact_plan build. It routes
every CollectionPlan encode and decode and every ordinary Plan decode
through oracle/capture.rs. The capture records Rust's result, Display
text and nested-error labels in the account record layout, and
oracle/replay.lsrk replays each record in K.

[observed] Correctness (collection_tests/check.sh, collection_tests/evidence.json):
- Cargo first runs the four targets unchanged: 58 + 2 + 2 + 2 pass,
  with one ignored test each in collection and collection_allocation.
- The tests make 941 calls. 17 lead encodes, built from the tests' own
  Notes plan, reach the encode preflight branches no test does. Each
  early check is paired with a later failure it must precede. The
  first full run failed without them: removing K's snapshot-entry
  check left all 941 records and all 45 three-arm cases passing.
- The certified release build matches all 958 records: 473 collection
  decodes, 383 encodes and 102 ordinary decodes, with 345 accepted,
  169 format errors, 441 named refusals and 3 product-link refusals.
  The comparison covers the plan image, declaration name, policy,
  paging, units, classification, frame bytes, error operands and
  Display text. A refused encode must leave the output arena unchanged.
- 49 records replay on the three arms.
- 17 seeded edits and six early returns (R9) are refused. Two of
  them refuse by trapping, which R12 counts.

[observed] Weak evidence:
- Nested plan errors need host-supplied labels, which are the quoted
  strings of Rust's error. K checks the template and the words, not
  how the labels are resolved. In K's API resolving them is the
  caller's job, as in the semantics adapter, and no K caller does it
  yet.
- The harness reads each declaration without wire limits and each
  plan in GUI, then terminal, then snapshot mode. A host with typed
  values would do the same, but no integrated caller exists yet.
- collection_allocation's allocation counts stay Rust observations.
  The ignored damaged-tail test still fails upstream on one body-sized
  allocation. Its encode and Truncated decode are replayed.

[observed] Authoring friction. Nothing new. K's lack of function values
again turns `[CollectionPlan::decode, CollectionPlan::decode_flat]`
into reader numbers. The 19-parameter reader calls repeat in every
harness function.

[observed] Time and allocation baseline for the collection reader and
writer (collection_tests/oracle/bench.*, raw log bench-31-rounds.log,
compiler 335a4d45). Workloads were named before measuring:
- C1: CollectionPlan::decode of the 1,356-byte notes envelope from
  collection_envelope_roundtrips_the_notes_declaration.
- C2: CollectionPlan::encode of the plan and declaration that decode
  yields.
- C3: decode_extended of the 955-byte served-extended envelope.

The rule is the account one:
- the same bytes in one binary at -O3 with `-C panic=abort` and one
  codegen unit;
- checksums asserted equal;
- 2,000 operations per timing and 31 rounds alternating order;
- a second K run as the A/A control;
- pinned to one core.

The load average was about 165.

| Workload | K median | Rust median | K/Rust median [min, max] | A/A [min, max] |
|---|---|---|---|---|
| C1 | 14,506 ns | 7,012 ns | 2.068 [1.948, 2.805] | [0.777, 1.048] |
| C2 | 17,146 ns | 5,559 ns | 3.083 [1.785, 3.655] | [0.839, 1.093] |
| C3 | 10,189 ns | 4,997 ns | 2.037 [1.892, 2.771] | [0.738, 1.027] |

Rust allocates 36 times (3,817 bytes) per C1 operation, 39 (7,493
bytes) per C2 and 40 (3,189 bytes) per C3. K's arenas are reused
across operations. After one C1 they hold 24 spans, 60 tables, 172
cells, 3 sites, 2 work words and 2 texts, beside the caller's
normalized copy.

[inferred] All three are measured losses: every round has K slower,
so Rust stays in place. C2's K side re-encodes the ordinary plan from
decoded tables (plan_encode), then runs the body guard, validation and
the decoded check on that copy. Rust encodes its typed plan once and
checks it. Profile the shared codec read and write in the integrated
pass. That pass can also try caller-owned output reuse for plan_encode,
which currently allocates its ordinary arena on every call.

[observed] Update 6 (compiler 335a4d45) adds function parameters.
Rust's `read: fn(&[u8], Admission)` in account.rs and the test's
`[CollectionPlan::decode, CollectionPlan::decode_flat]` could now take
a named K operation instead of a reader number. The ports keep the
numbers, which still pass, and the update advises against rewrites
for style.

[observed] Review. LLP guidance asks for independent panel review.
The lane brief forbids other agents, reviewers and remote commands, so
no panel was run. The assessment above is the author's alone.

## Publishing the plan's K to other crates (shared/, compiler 335a4d45)

[observed] Other crates' leads asked for eleven types and operations
that plan owns (STEER; EXPORTS.md, SEAMS.tsv). All are published as K
modules under shared/, generated by shared/publish.py from the same
text the joined build runs:
- tables.lsrk: typed access to all 60 tables.
- plan.lsrk (24 public functions): contract/cli's `Plan`, opened from
  encoded bytes, edited, admitted and saved; its `Code` (instructions,
  read_code, transitive_instructions); apple/tool's package lookups
  (package_extensions, view_named); web's is_component_region; and
  contract/lower's `CollectionPlan` (from_plan, from_plan_paged,
  from_plan_account) over that plan.
- stdlib.lsrk (16): contract/types' `Stdlib` and the source classes,
  from tables publish.py generates out of schema/inputs/format.json.gz.
- builder.lsrk (149): contract/lower's Asm and Code, BindingsRow, and
  admit and encode, as every PlanBuilder and Asm method under its
  production name.
- values.lsrk (53): contract/cli's Value, the value store with holds
  (retain and release for aliases), equality, bytes and text.

Rust oracles print the tests (shared/oracle). plan_test opens Rust's
encoded sample plan and reads tool, module and hatch rows and strings.
It makes contract/cli's four edits and must equal Rust's `encode()`
byte for byte. A dangling action reference written through the rows
must give Rust's validate refusal tag. builder_test drives one body
through all 41 Asm methods and builds an extended sample plan with
Rust's IDs and code and data ranges. `plan_builder_save` must equal
Rust's `finish().encode()`, refuse a short scratch without finishing,
and match Rust's first refusal for a dangling router. It also runs the
builder group's scenario and finish tests. values_test builds twelve sample values and follows
aliases through retain and release against Rust's clone and drop
counts. plan_test's collection tests build tests/collection.rs's Notes
plans and declaration in 31 from_plan cases, 12 paged and 6 account
cases. In each, K must equal Rust's envelope, projected order,
declaration, paging and account policy, or its error tag, Refusal,
nested error and Display. Two more tests check the workspace retry
answers and encode_origin_order. The code test walks every code range
Plan::each_code names, an out-of-pool projection and five malformed
bodies. The package tests read module and view strings, package
extensions and view lookups before and after a K add_view, and
is_component_region over a component plan. stdlib_test checks all 63
entries and the source classes. plan_test (57), builder_test (5),
values_test (15) and stdlib_test (2) pass on the three native arms and
on wasm32. Lean
approves 1,289 of 1,779 sites in plan.lsrk and 488 of 678 in
values.lsrk on both targets.

[observed] Friction, each with a reproducer in BLOCKERS.md:
- `pub const` cannot be imported, so each module copies the constants
  it uses, and a consumer must declare its own PLAN_NONE and layouts.
- Every record an imported function's signature names must also be
  imported, with the records it nests (LSR0203). Unused imports are
  errors (LSR0202). publish.importing therefore computes a test
  module's import lines; a hand-written consumer must do the same.
- A function returning a Slice needs a `project` root (LSR1002), so
  fixtures inline byte literals.
- A published record must be declared once. A group record named by
  two modules' signatures (PlanValuesSlot in builder and values) moved
  to records.lsrk so a consumer of both sees one layout.
- `Arena[u32]` has no `as_mut_slice()` (Arena[u8] has). Validation
  scratch therefore comes from the caller as `edit Slice[u32]`, and a
  K caller can only make one from a FixedArray. A 16,384-word
  FixedArray exceeded the 64 KiB wasm32 frame, and modules that lend
  arenas across files cannot raise the stack. Both plan_open and
  plan_builder_save answer a short scratch with PLAN_CAPACITY and the
  words needed.
- A whole record copied from a record parameter into an `edit` record
  links `memmove` on wasm32, which the freestanding module lacks. K
  passes both by pointer and C cannot prove them distinct. from_plan
  did this with its 88-byte PlanDeclaration. Native tests passed on
  all three arms, and the joined build had not exported the path to
  wasm32. collection/admission.lsrk now writes the record a field at a
  time. A compiler that lowered K's distinct borrows as `restrict`, or
  copied without memmove, would remove the workaround.

[observed] R9 at this scale. A three-arm `laser test` of plan_test
took several minutes per skip under the shared machine's load
(load average above 200). A wasm32 build and node run of the same
tests took 12 to 25 seconds. The skips therefore use the wasm32 run.
Two builder skips, plan_asm_new and plan_builder_empty, return
all-zero records that equal their whole bodies. They are equivalent
mutants, reported apart from refusals. The first plan sweep found a
real gap: plan_admit skipped to PLAN_OK survived, because every admit
in the fixture expected success. The fixture gained the Rust-matched
refusal above, rather than the check being weakened. The full sweep
of 16 December 00:16 left three more, each closed by a stronger test:
plan_builder_from_plan returning true survived because nothing was
appended after resuming (now a new Bool type row must be); a fresh
reader returning an all-zero error survived in plan_reader_new and
plan_code_cursor (now the fixtures require PLAN_NONE table, row and
field); and both plan_value_release skips failed to build because the
check inserted them before a `certify` clause (they now follow it, and
both are refused). Targeted reruns refused every one.

[observed] Sweeps of K edited on 16 December, `kmutate --max 40 --jobs
2` at 3214567e against the wasm32 run, are two new rows in [the sweep
table](mutation-results.tsv). The first covers shared/stdlib.lsrk after
plan_stdlib_text moved onto plan_writer_bytes. There were 40 seeds: 34
were refused at once, and six survived. One survivor was a real gap: an
absent default answering is_text true. The fixture compared only the
absent default's text offset. It now requires all three fields to match
Rust's absent answer. The mutant is refused, and the check stays as
strict as before. The other five are
[equivalent](mutation-survivors.tsv). Four depend on how stdlib calls
its helpers: the writer's rollback and room check with limit PLAN_NONE,
and plan_semantics_words with fold false. The fifth depends on the
table: no format.json entry has two defaults, so a partially omitted
range cannot arise. The second sweep targeted plan_collection_open,
which collection/admission.lsrk now writes a field at a time to avoid
memmove. It ran on that function's lines (admission.lsrk 12 to 33,
copied whole into the sweep root): 8 seeds, 7 refused. The survivor
turns `return true` into `return false`, which is equivalent because
the only caller discards the answer. Combined counts are now 731 seeds,
604 initial refusals, 99 later refusals, five timeouts and 23
equivalences.

[observed] Record imports at 3214567e. The import experiment that
accepted 48 of 131 records at 9d7587d8 accepts all 131. Each one, with
the records it nests, checks as a `pub record` imported by a consumer
that constructs it, including bool fields and nested records. The
joined crate with all of them removed and imported (imported.lsrk, 118
in use) builds with the Lean check on native64 and on wasm32. On
wasm32 it approves 7,233 of 10,462 sites against the join's 7,237 of
10,466: the 4 fewer sites match the 4 fewer approvals, and the residual
is 3,229 in both. imported.wasm matches the same 10,521 entry cases as
all.wasm. A skipped plan_entry_identifier body built into imported.wasm
fails at entry case 3, so the replay checks this K (R9).
shared/records.lsrk now publishes all 131, appended in types.lsrk's
order with no existing line changed, and groups import from it in
place of joining types.lsrk (PLAN.md). Four forms still force the
crate's join: constants (`pub const` is refused), sums (`pub sum` is
refused), a Slice of a record with a bool field across a call
(LSR1003), and each group's private functions and records. The
minimal files are in BLOCKERS.md under Friction.

[inferred] Publishing does not free a row of this crate. Rust's tables
lend `&mut Vec` (BLOCKERS.md), so lib.rs, rows.rs, builder.rs and
write_sites.rs stay partial. The published modules let other crates
call K for the plan's state and failure where their own rows wait.
All eleven requested needs are published; the Schema object, which
build.rs hands to the codec, envelope and check_code generators, stays
the schema group's own output. contract/cli's evaluator,
which writes frames, stays theirs. No timing is claimed for
the shared modules: they run the joined build's functions, whose
baselines are recorded above.
