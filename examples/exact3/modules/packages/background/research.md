# Background study

## Registration

[observed] The first 24 vectors matched on all three arms. Accepting only
intervals strictly greater than the lower bound failed two cases. Lean approved
78 sites and left 44 checked, including the unchanged base 003 text and radix
providers. K owns trimming and message construction in a caller loan. A test
reader initially split a UTF-8 NEL inside a JSON string. Splitting on LF
preserves it. A second scratch copy collided with existing symlinks, so checks
now recreate the isolated tree.

## Redirects, declaration and L1

[observed] After the first slice, 34 redirect rows and one full schema matched.
The declaration is constant data in K, captured once in wire order and checked
against the original constructor. The K redirect grammar uses gr_lower,
gr_digit and comparisons from grants. The Rust constructor folds ASCII only.
The grants URL parser would also rewrite hosts, so bg_hop keeps the package
grammar. The vendored door and schema snapshots describe the external owners.
Their incomplete K implementations cannot operate on a caller's live Rust
ModuleDoor. The package treats that object as a borrowed effect provider.

[observed] Adding the reducer brought replay to 107 vectors. K edits ordered
objects and emits the durable intent or reply as part of the new revision.
wire.lsrk visits compact, typed JSON projections, retaining untouched spans
and comparing escaped keys in decoded order. The base 003 JSON renderer
does not retain spans. The port uses its sibling number, radix and text
routines for integer, escape and UTF-8 operations. ReducerInput, ReducerState
and ReducerEffect use the doubles wire layout. No doubles K existed in the
checkout. The standalone reducer takes the environment as implicit because
the reference never reads it.

## Native schedules

[observed] The default budget and seven multi-step traces brought replay to
115 tests. The budget calculation uses the whole-item quotient except when
the limit is u64::MAX, for which a saturated elapsed time always fits.
Completion wins over expiration, which wins over a simultaneous budget stop.
History is appended once after a successful wake. The host checks the size
returned with each revision. This follows the reserve-before-publication
discipline in directory and layout_graph with caller storage for wasm32.

## Door and dependencies

[observed] The door supplies admission, delivery, cancellation and grant
queries to a K continuation loop. The session stores pending calls by
request ID. Removal precedes execution. Additional deliveries join the tail
of the work list. Teardown cancels in numeric order and filters stale wakes
after all releases. Rust owns the live external service and borrowed type
projections. The adapter invokes K for each transition. Its only durable
representation of the package's session is the K snapshot.

[observed] At integration tree e1c90be6, vendor contains unchanged K files
from grants, door, schema and doubles. Only grants/text and the four base
004 files in order are linked into the background module. The other copies
document the dependency interfaces. The published doubles port keeps the
typed reducer with its caller. No other crate's scheduler or grant policy is
duplicated here. The local helpers in wire.lsrk exist for compact JSON
subtree spans, sorted key splicing and escaped key order. Base 004 ignore
needs a stack per nesting level and accepts whitespace. The compact scanner
borrows already typed tokens and tracks only depth. A joined build lets K
helpers remain private and shares the record declarations from base/fields.
There are no additional shared record types in this package. The updated
compiler accepts the complete joined module.

## Evidence and limitations

[observed] The Rust harness runs the test scenarios against the pinned crate.
A second real door supplies the corresponding completions in the queue
fixtures. The replay checks the requested operations in order and compares
terminal results, active keys, resumed replies and wake histories. It also
checks the entire serialized schema and both halves of reducer state with
every effect. A second example observes str searches in a copy of the
platform source test, including the seeded Swift and Kotlin changes. K
replays all 288 byte searches. The original test files remain byte-identical
for the integrated run. The ignored macOS probes require Xcode. Neither
source searches nor hostless receipt tests demonstrate OS scheduling.

[observed] [Mutations](oracle/mutations.py) clone only the path from one
test to the modified function, naming each clone independently. The
unmodified graph passes first. An early mutation dropped the colon guard
after a bracketed host and survived the input ending in `[x]foo`. The
digit check still rejected that suffix. Adding `[x]x443` isolated the
missing separator. Compilation errors cannot satisfy the mutation check.
Some invalid range mutations trap, which is also a detectable difference.
The proof checks bounds and effects under entry assumptions. It cannot
establish intended JSON contents or runtime behavior of the foreign caller.

[observed] The port copies state on updates and scans maps linearly.
Large histories and repeated FIFO reserialization may be expensive.
Memory refusal is tested on an explicit loan. Allocator failure and a
caller unwinding during a door operation have no equivalence evidence.
Typed Rust input and output conversion, the generated FFI and backing
storage remain integration costs. An unexpected K trap has no known
partial charge. No test covers documents beyond the u32 slice limit.

## Registration baseline

[observed] The first [seven pairs](oracle/baseline.json) ran 500,000
validations per arm with alternating order after warmup. Each process
checked all five results first and observed 18,100,000 message bytes in
the timed loop. Median times were 44.06 ms for optimized Rust and
41.74 ms for K including the ABI and String conversion. The paired changes
ranged from −16.39% to +8.84%. Both median peak process sizes were
2,384 KiB. This is whole-process RSS, including the two implementations
in one executable. The K validator uses a 96-byte output loan and a
20-byte digit buffer. The benchmark includes no scheduler, reducer or OS
work. Shared machine noise and seven samples preclude a parity claim.

## First independent fault sample

[observed] kmutate with seed 1 tried ten changes per file except for
schema.lsrk, where it found only one numeric initializer. The runner checks
wasm32 against the committed oracle and private tests. It sampled 61 edits
in total and accepted five on the first pass. It does not classify compile
errors separately. The targeted three-arm tests check the declaration
strings and other changes that this sample missed.

[observed] One accepted edit changed the comma test in bg_after from
`and` to `or`. In the previous cases the next caller stopped anyway on
a non-key or the end of an array. A nested array now checks that the
last child returns the missing-position sentinel. Another edit removed
the short-key guard from bg_step. The Rust ABI supplies valid quoted
strings, so a private test truncates the wire after the opening quote.
With the guard removed the subtraction traps. Both edits now have
dedicated three-arm mutation witnesses. The three remaining changes were equivalent for that sample.
The two flags on the same decimal formatting line were disambiguated by
changing the radix flag separately. That changed a remaining count from
16 to 10, while changing uppercase has no effect on decimal digits.

[observed] K record imports can now share scalar fields. They do not let
a caller pass its live ModuleDoor by reference. The explicit request
loop keeps the external effects visible. The projection of the Rust
package tests includes a source-only case. A separate Swift typecheck
inside the code generation test is gated on macOS. Any live Swift result
would need its own run on that platform.

## First integration results

[observed] A fresh-cache build of the joined K alone, with RUST_TREE
unset, compiled a native static library. The module had the same SHA-256
as the one checked in the integration run. Lean approved 980 of 1,328
check sites, leaving 348 runtime checks. The standalone wasm32 build
reported the same counts.

[observed] The replay had 135 Rust-derived vectors, including 339 commands
in 21 stateful traces, and 11 private K cases. All 146 passed in optimized
native, forced-check sanitizer and Pilot builds. The 288 source searches
bring the total to 434 per build. Node replayed all 135 production vectors
on wasm32. Integration with the adapter passed all nine Linux background
tests and 41 registry tests. The registry marked 23 other tests ignored.

[observed] Repeating the same ten automatic faults each on wire.lsrk and
reducer.lsrk rejected all twenty. Across the seven implementation files
the first sample rejected 58 of 61, with three
equivalent changes and zero timeouts. This sample and the targeted
mutations overlap and should be counted separately.

[observed] The final six batches each rejected all sixteen targeted
changes. The harness required all 96 distinct failing test IDs. The
unaltered tests passed first. A diagnostic alone cannot meet that check.

## Audit rerun

[observed] The merge at 8cdd07950 brought in the tree at ff3c572c6.
The refreshed grants, schema, door and doubles files match the upstream
K, and the linked base files match snapshot 004. No local types replace
shared types. This package has no f32 arithmetic or platform math calls.
No background entry appeared in the coordinator's silent findings.

[observed] The original run wrote the live evidence, benchmark and oracle
captures over tracked snapshots. The check now writes only to scratch.
It requires the Rust vectors and uncompressed source searches to match the
committed fixtures. A run from a Git archive preserved the hashes of the
package files. The standalone build with RUST_TREE unset and a fresh
cache produced the same static archive as the full check. The portable
benchmark uses native time formats. An experiment with wait4 reported
the Python process's high-water mark on Linux and was discarded. The
Darwin branch converts reported bytes to KiB. Only Linux was available.

[observed] The declaration has fixed data and a mapping over seven targets.
The original K spelled the seven results separately. bg_schema now passes
each name to bg_target at run time. It computes support, binding, refusal
and the Android slice predicate. A whole-schema comparison covers these
branches in addition to comparing the adapter's serialized ModuleSchema.

[observed] Unmodified package and registry tests use the optimized archive.
A separate experiment adds logging to a copy of each generated C function
for a background body. Running the same Rust harness through that archive
must execute all 70 of those functions and reproduce the unmodified Rust
output. A stale Cargo link initially yielded no entry events. The build
script now watches both the library and the selected ABI directory, and
the trace run also invalidates the earlier archive timestamp. Neither
instrumentation nor its archive enters the measured run.

[observed] The previous scalar-state guard returned a generic invalid
status. Rust distinguishes a failed outer index from a failed inner one
and checks the session before the durable receipt on completion. The
oracle catches ten panics and records the key and JSON type. K returns
those two values so the adapter can panic with the original diagnostic.
Eight successful controls exercise null promotion, ignored scalar removals
and a no-op on otherwise invalid state. Maximum pending counts have a
one-item expiration bound so the reference terminates quickly. The packed
size tests exercise offsets at 2^32 without reserving four GiB.

## Faults found during the audit rerun

[observed] kmutate sampled 40 changes in each of six files and all 30
available changes in schema.lsrk. Of the 270, 242 failed immediately,
27 passed and one timed out. I reran each of those 28 changes in a full
copy with the final fixtures. Fifteen failed the expanded tests. Twelve
still passed for the reasons in [the equivalence table](mutation-survivors.tsv).
The [automatic ledger](oracle/automatic.tsv) distinguishes those outcomes.
It includes changes that a compiler can reject. Each of the fifteen
non-equivalent survivors also has a targeted mutation under laser test.

[observed] The earlier denied hosts happened to differ in length from the
allowed ones. Skipping the byte comparison passed. An allowed api.example
followed by bad.example and then a malformed URL must fail on the second
hop. The reverse order must fail with the syntax error. Other survivors
affected exact output fits, missing values, truncated key syntax, an
unrelated invalid session during registration, invalid transport,
temporary capacity, unknown commands and an empty left-hand wake queue.

[observed] Changing the right shift to a left shift at lib.lsrk line 21
sets the cursor to zero on every iteration. A leading whitespace scalar
then repeats forever. kmutate timed out after 150 seconds. A second run
reproduced the stall with a 15-second Node deadline. The version manager
could leave the child running when the deadline killed its launcher. The
runner now resolves the Node executable first. The changed build timed
out again and left no Node child. This timeout is separate from ordinary
rejections. The unmodified module completed the same inputs.

[observed] The [archive benchmark](oracle/audit-baseline.json) took
76.95 ms in Rust and 75.74 ms in K at the median of seven pairs.
Peak process RSS medians were 2,396 KiB and 2,320 KiB. The paired timing
changes ranged from −44.88% to +70.31% while other jobs ran. That spread
precludes a speed conclusion.

## Clean archive checks

[observed] A new Git archive at f1956e4d0 used empty Cargo and Laser
caches. Lean approved 1,022 of 1,384 sites and left 362 checked on each
target. All 155 vectors and 16 private cases passed on each native arm
and Pilot. The source searches added 288 per arm, for 459 in all on each.
The Rust vectors included 346 host commands across 21 stateful traces.
Node checked 155 vectors on wasm32. All 130 negative witnesses failed
with their own IDs. Four Rust adapter length tests passed separately.
The automatic fault sample overlaps the negative suite.

[observed] Nine background and 41 registry tests passed. The registry
ignored 23. Both original test files were byte-identical to the reference.
The instrumented adapter reproduced all 155 vectors and entered each of
the 70 package functions. The tracked files in the archived package
retained their hashes and modification times. With RUST_TREE unset, the
standalone build from a second fresh Laser cache produced the identical
static library. No Darwin host was available for the platform rerun.

## Independent audit corrections

[observed] The preceding archive results predate the independent audit.
That review exposed a difference between JSON quoting and Rust string
Debug and three unguarded mutations. The [response](AUDIT-RESPONSE.md)
maps each finding to its witness. The toolchain supplies the Unicode
transition table via oracle/debug_table.rs. This table is separate from
the base whitespace and case properties. The K formatter uses the shared
24-bit run lookup, UTF-8 scalar decoder and radix formatter. It needs no
table generation or Rust code at build time.

[observed] The provider refresh at 43407c77b matches 102 published files
at integration commit aa1a78cb3, including four base snapshot 004 files.
The changes to unlinked provider snapshots left the joined program
byte-identical. The queue tests now check a remaining wake followed by
a second list, and two successive foreign grants. Together they exercise
both separators that the prior sample missed.

[observed] The new archive at ffb9db228 used the existing Cargo and Laser
caches. Lean approved 1,038 of 1,401 sites on both targets. All 170 Rust
vectors and 19 private tests passed in each of the three builds, along
with 288 platform searches. The wasm32 release passed all 170 Rust
vectors. The separate automatic runner includes the private tests in
its checked Wasm build.

[observed] The generated comparison in that archive made 1,112,064
iterations over seven byte-input entry points. Each iteration tested
both error fields, a registration threshold, a redirect chain, durable
IDs, a reducer step, a native registration with its active IDs and a
denied call with its admission request. The Rust fixture uses fresh
doors every 1,024 iterations to bound external diagnostic history.
Periodic 32-level values supplement shallow nested arrays and objects.
All 7,784,448 entry comparisons agreed. Additional raw byte checks
covered all 256 possible last bytes after a granted authority. A
well-formed Rust String cannot represent the invalid cases.

[observed] A K-only build with both RUST_TREE and EXACT3_BASE unset and
a fresh Laser cache reproduced the full run's joined source and static
library byte for byte. The library SHA-256 was
`0c76a295bdab9acd154eda15147fb91a6ec8ed7c4fde47eaa408f587df7e624d`.
The 21 traces contain 346 commands and 20 admission requests checked as
whole serialized values. The example checks the live external service
separately through the adapter.

[observed] All 143 negative witnesses failed on their own test IDs. The
four adapter length tests passed. Nine original background and 41
registry tests passed with 23 registry ignores. The adapter trace
entered all 70 package functions, reproduced the 170 vectors and
detected early returns from all ten exports independently.

[observed] The automatic sample in oracle/audit-automatic.tsv recorded
254 initial rejections, three additional rejections on the door rerun,
one stalled whitespace mutation and 12 equivalent edits. An early wire
sample overlapped a test edit and reported 40 rejections. Repeating the
sample on a frozen copy gave 38 rejections and two equivalents. Only
the frozen result counts here.

[observed] The updated [registration benchmark](oracle/review-baseline.json)
used seven pairs of 500,000 validations each. Median time and peak RSS
were 49.12 ms and 2,340 KiB for Rust and 57.25 ms and 2,320 KiB for K.
The machine was shared. These measurements cover only registration.

## Second review and compiler update 4

[observed] The independent review verified all prior corrections and
reported zero differences on 5,473,146 further comparisons and 720
panic-parity cases. It identified four gaps addressed in the
[second response](AUDIT-RESPONSE.md). The source rows now separate
the K runtime work from five public types whose serde implementations
are in Rust. A typed transport still assumes canonical escaping.

[observed] The provider check used snapshot 006 at integration revision
3b5476346. All 102 vendored K files matched published files after the
refresh. The join uses four base providers and grants/text. The remaining
97 external files document the published interfaces. Updating these
unlinked files left the checked source unchanged.

[observed] With Laser 9d7587d8 the joined module verifies 135 functions.
Both native and Wasm report 1,055 sites approved by Lean and 377 checked
at runtime. Relative to the previous 363, six additional checks are in
base_char_case, four in base_flags, two in base_exact and one each in
base_kind and base_case. All 177 package-specific residual checks are
unchanged by function and kind. No change to wrapping arithmetic was
required. A separate K-only archive build with no Rust-tree variables and
a fresh Laser cache matched the full static library, SHA-256
`7743c1a5a9675f13674fab73edf00767af57ccc2503cfcf039a6f19aaf8381d2`.

[observed] The automated sample repeated the same 270 changes as
oracle/audit-automatic.tsv and matched every final classification. The
12 equivalents were unchanged. The whitespace shift fault again stalled
and the Node timeout stopped it. The other 257 changes were rejected.
The separate three-arm tests now include maximum teardown IDs, the
door's discretionary bit and strict hexadecimal syntax.

[observed] The [new baseline](oracle/update4-baseline.json) used seven
pairs of 500,000 stateless registration validations on a shared host.
Median time and peak RSS were 20.84 ms and 2,512 KiB for Rust and
20.30 ms and 2,512 KiB for K. These timings do not measure host updates.

[observed] The full archive at 745e6dcf4 passed 480 cases per build
and 170 release Wasm vectors. The seven generated entries agreed with
Rust on 7,784,448 inputs. The committed fixtures matched fresh output.
All 147 targeted edits failed on the expected test and the five adapter
limit tests passed. The original tests passed with 9 package passes,
41 registry passes and 23 registry ignores. The direct trace showed all
ten bindings and 70 package bodies. Returning early from any binding or
body failed the comparison. The substituted Rust validator preserved the
answers and the internal K hit while removing the direct binding call.

[observed] The scale comparison measured 1.13 ms with the reference
and 373.95 ms with the adapter for 1,500 distinct registrations in a
single run. The debug Rust adapter logged every binding call and used
the release K library. This is a diagnostic timing, with different
instrumentation from the reference and from the reviewer's trial.
The count of 1,502 bg_native calls included construction and the ID
query. The registration sequence had zero retries and yielded the same
ordered IDs. State growth still requires a linear scan and rewrite per
registration. The current implementation remains quadratic in total.

## Compiler updates 6 and 7

[observed] The unchanged checkout stopped at the freshness gate with
`Update oracle/base.json to snapshot 007`. The refresh tool found four
matching files and copied zero. The [baseline](oracle/update7-before.json)
therefore ran in a detached, unchanged package archive with the 006 hashes.
On 3214567e Lean approved 1,058 of 1,432 sites, up by three on
identical K. Each arm passed 480 cases. The release library agreed with
Rust on 7,784,448 generated comparisons. The baseline rejected all
147 targeted changes and ran both crates. At integration revision
03cc742837 the package pins base 007. All 108 provider files were
compared with the published sources. Only grants/text and the four base
files are linked. The other copies preserve the published interfaces.

[observed] The old test runner named exactly one K file per invocation.
The new one uses report version 2, checks the filename, the complete
entry, all three arms, the complete set of test names and each result.
A trap in a seeded mutation can reject it. A broken or invalidated run
is a harness failure. Batches now group up to 64 independent mutations.
The Cargo scratch workspace copies the package and its ancestor manifests.
It links sibling directories as read-only inputs, avoiding a long full
tree copy on the shared host. Neither tests.rs nor swift_tests.rs changes.

### Public codecs and reducer

[observed] The caller supplies an open set of generic serde implementations.
K cannot invoke those Rust traits directly. As with the door, the adapter
forwards K requests to the caller. The field lists in codec.lsrk are the
only schema for these requests. At runtime bg_codec tracks seen bits,
chooses output fields in order, compares complete byte identifiers and
u64 indices, skips unknown fields and selects duplicate or missing errors.
The generated slot projections also supply serde's required static names.
The Rust bridge holds the live, typed output slots across callbacks.
It passes K's error requests and the caller's primitive errors to serde.
No intermediate JSON object collapses duplicate field names. K now also
formats the full panic payload for refused reducer indexes. The reference
records the actual caught string.

[observed] A scratch macro prototype failed with `struct literal body without
path`. Matching individual Rust identifiers allowed construction of both
records and variant payloads. A scratch probe initially missed the examples
parent directory. A quoting error in the first trace generator gave
`SyntaxError: expected expression after 'else'`. Both were corrected before
the integrated runs. A provisional Cargo build was stopped during compilation
to stay within the lane's process limit. A smaller linked probe reproduced
all 170 vectors including the changed panic payloads.

### Native publication

[observed] The same field protocol now covers HeadlessWakeBudget,
AccountSchedule and all three WakeOutcome variants. The discriminant
request rejects unknown variants and selects the external variant index.
The caller's generic trait methods still read or write scalar values.
The door and background error tags only need ABI projections.

[observed] bg_history selects the byte range for a new publication and the
row range for each borrow. A Rust slice of String and WakeOutcome requires
stable addresses until the next exclusive operation. The returned boxed
slice is an immutable output, inaccessible to the next K transition.
There is no lazy lookup or invalidation. This costs a second representation
of the published history and projects it again on each new revision.
Growing flat snapshots retain the previously reported quadratic cost.

### Update 7 checks before the third review

[observed] The joined module verifies 138 functions. Lean approved
1,080 of 1,463 sites with 383 runtime checks. Each arm passed
486 cases, comprising 170 Rust vectors, 28 private tests and
288 platform-source comparisons. Wasm replayed 170 vectors.
Across 9 byte-input entries the release run compared
14,456,832 results with Rust, including 5,560,320 public type
round trips or full errors. Each type receives one generated input per
Unicode scalar. Additional identifier checks cover all byte tags, indices
through u64::MAX and ignored values nested up to 4,096 levels.
No public parameter accepts a float.

[observed] The regular check refused all 165 targeted edits. The
[automatic ledger](oracle/update7-automatic.tsv) retains 230 samples from
9d7587d8 for lib, redirect, schema, wire, door and native. Their K and
individual witnesses stayed unchanged. The remaining 106 samples were
run on 3214567e. The reducer first reported `40 seeded, 38 refused,
0 timed out, 2 SURVIVED`. Both changed the nested temporary capacity
check. A six-byte loan traps in the mutant that deletes the guard.
A seven-byte exact fit refuses the mutant that changes > to >=.
The codec reported `40 seeded, 39 refused, 0 timed out, 1 SURVIVED`.
Its final delimiter cursor skips equality on all descriptors.
The history sample refused all 26 available edits.
The combined 336 rows comprise 322 rejections including regression
tests, 13 [equivalents](mutation-survivors.tsv) and the previously
recorded stalled cursor. These samples overlap the targeted checks.

[observed] The adapter passed 5 size checks. The untouched package and
registry suites passed 9 and 41 tests, with 23 registry ignores.
The instrumented run observed 73 K bodies and 12 direct bindings.
It detected every independently skipped body and binding, the substituted
Rust validator and 8 independently skipped codec paths. The
trace requires reads and writes for 7 concrete payloads. The
1,500-registration host required 1,502 bg_native calls and
0 retries. The count excludes separate history projections.
No claim covers the macOS-only Swift execution or typecheck.

[observed] The [paired samples](oracle/update7-baseline.json) measure 500,000
registration validations per arm on the shared machine. Across seven
pairs the median time and peak RSS were 29.90 ms and 2,524 KiB for Rust
and 27.18 ms and 2,524 KiB for K. Every arm returned 18,100,000 message
bytes. This stateless benchmark excludes the larger native snapshots.

[observed] All four repository checks passed separately. The scan passed all
seven budget categories. All 22 cap regressions and issue formatting
passed. The reference checker reported `ref-check: ok — 337 LLP docs, 2305 refs in 60877 files, 0 errors, 0 unchecked`.
The combined npm gate reported `Gate exceeded its 60-second budget.`
Timed-out runs took 60.60s, 60.05s, 60.07s, 62.87s. The combined time budget remains unmet on this machine.
A retry used an empty Git template directory for throwaway test repositories.

[observed] The growing-host diagnostic separately timed 1,500 registrations with
no wake history. The reference took 1.17 ms and the traced adapter took
457.98 ms. The trace includes 1,501 direct bg_history calls for construction
and publication alongside the earlier count of bg_native calls.
This single debug sample includes binding logging. It illustrates the cost
of rescanning and rewriting flat snapshots. It cannot isolate logging,
history publication and schedule rebuilding costs.

The last gate retry also disabled Git fsync only for its temporary
fixture repositories. The checks and time budget were unchanged.

## Third review

[observed] The reviewer found no output difference in 122 additional
calls. A one-line change to make the last finite budget unlimited
still passed the previous check. The new reference traces exercise
three pending items at both limits, with two different costs.
The last finite budget drains zero and two respectively. The unlimited
one drains three in both cases. Empty diagnostic fields and combining
acute accents now exercise the separate reply formatter directly.
See the [response](AUDIT-RESPONSE.md) for the individual witnesses.

[observed] The first borrow of a revision now builds the public typed
wake history from the byte range K requests. The row range for each
borrow still comes from K. Rust keeps the projected slice stable and
drops it on a new revision. Reading after every update still incurs
linear projection work per read. Append and registration still rewrite
flat snapshots even when clients never read history.

[observed] In the old redirect adapter a checked length addition could
panic before K saw a URL. The packer now chooses the segmented path on
overflow. Single-hop calls take that path too. K tracks the authority
phase, host equality and port across byte windows. With widths 8 through
23, the comparison checks both parsers against the same Rust decision,
including exact hop and URL on error. A separate 131,072-byte authority
crosses two 64 KiB boundaries. Registration tests place an ideographic
space across a boundary and check both blank and nonblank tails. These
are actual loans. Offsets near usize::MAX are arithmetic tests only.
Nested JSON host and reducer inputs and outputs still use contiguous
u32 loans with reserved reply codes. Behavior beyond those aggregate
limits remains unverified.

[observed] At 31a620780c all 113 dependency files matched the source
copies. Four base files and grants/text are in the linked module. The
other 108 are reference copies. The benchmark measures only validation
of 500,000 registrations. Across [seven alternating pairs](oracle/audit3-baseline.json),
median elapsed times were 46,724,130 ns for Rust and 32,420,424 ns for K.
Median peak RSS was 2,488 and 2,504 KiB respectively. Both emitted
18,100,000 message bytes per sample. These noisy shared-host measurements
do not establish an advantage for either implementation.

[observed] The [fresh sample](oracle/audit3-automatic.tsv) used 40 edits
each for native, door and segments on 3214567e, two jobs and a scoped
Wasm replay before the complete Wasm replay. Native refused 39 edits.
The second comparison in the duration guard assigns the same count on
equality. Door refused all 40. Segments refused 39. Omitting HTTP scheme
validation still rejected short bad URLs because they lacked an authority.
With a matching one-byte host, abcd://X must fail and http://X must
pass. The additional test passed on the baseline and gave an assertion
of 1 versus 0 on the exact changed Wasm program. The check also seeds
this change on every run. The [manifest](oracle/sweep.json) includes
the private test hashes before and after this regression. The 256 results
kept from the prior ledger comprise 150 on 9d7587d8 and 106 on 3214567e.
Across the 376 samples there are 359 initial refusals, three regression
tests, thirteen equivalents and one earlier stalled cursor. The samples
overlap targeted checks and are recorded separately.

### Latest checks

[observed] K compiled with the Rust tree environment variables unset.
The release module has 139 functions. Lean approved 1,089 of 1,479 sites
and 390 runtime checks remain. Native O3, native ASan/UBSan and pilot
each passed 499 cases, comprising 178 Rust vectors, 33 private tests
and 288 platform source checks. The Rust fixtures include 362 host
commands. Wasm passed 178 vectors. The ten input entries matched Rust
on 15,568,896 generated comparisons including 5,560,320 codec results.

[observed] All 189 targeted tests failed on their changed programs.
The three complete reports contain 64, 64 and 61 failures with zero
entry errors and no exhausted fuel. All five adapter size tests passed.
The adapter probe compared each of 34 operations against the original
Rust module. It rejected every missing direct call and every scoped
suppression of K answers, including both directions for each public
codec type. Setup and result formatting run outside the measured call.

[observed] The repository wrapper failed twice with ETIMEDOUT during
caps tests. After 61.75 and 60.64 seconds the shared budget also
expired for issues and LLP references. The four individual checks
exited zero. Budgets passed all seven categories, caps passed 22/22,
issue format passed and ref-check reported 337 LLP docs, 2,475 references,
zero errors and zero unchecked. These were independent commands.

[observed] The unmodified Linux suites passed 9 package and 41 registry
tests with 23 registry ignores. The package Swift probes require macOS.
The host growth run returned the same 1,500 active IDs. The trace
counted 1,502 native calls including construction and final lookup,
zero retries and zero history requests. This one diagnostic measured
1,442,824 ns for Rust and 337,854,285 ns for the adapter during
registration. Adapter tracing, JSON transport, allocation and snapshot
scanning all contribute. The figures cannot isolate their individual
costs. Neither the growth run nor the validator sample supports rung 4.

[observed] The full check exited zero in 887 seconds on Linux. The
adapter reproduced all 178 vectors, reached all 74 package functions
and called each of 13 bindings directly. It rejected 13 skipped bodies,
13 skipped bindings and 8 skipped codec shapes. Substituting the Rust
validator preserved all answers but lost the required direct call.
The input manifest passed. The [evidence](evidence.json) records the
pins, actual binary hashes, counts and skipped platform probes.
