# Forma core study

## Matched workload

Before timing, require agreement on the name vectors. The workload
`corpus_names` passes the validated UTF-8 names from the fixture and
seeded corpus through the public is_name call. Each sample visits the
same list 2,048 times, consuming each result in a rolling checksum.
Use release Cargo with LTO off on each arm and K release with Lean.
Rotate stock, K and a second stock control over nine rounds. Record
elapsed nanoseconds around the loop and process peak RSS from Darwin
time. Report the median of paired K/stock ratios and range. RSS includes
the harness and input ownership. No threshold, optimization or adoption
decision. This baseline measures one public predicate including the ABI.

## Dependencies

Snapshot 002 provides base/text.lsrk and base/number.lsrk. Vendor trees preserve the available
K implementation files from color, motion, num and plan at Laser checkout
310118cac0b526775eb0c4bbd4d859c0060eb896. They are inputs for
other groups. Name recognition needs only an ASCII grammar.

## First slice

The unmodified public Rust parser supplied the declared names and export
spellings. Raw assignment left sides include invalid declarations. The
boundary and seeded cases bring this to 716 distinct names. All three
laser test arms and Node Wasm agreed, including empty segments. Four
source mutations failed replay. Lean approved 8 of 8 sites in the small
library. The subsequent lexer replay covers the private identifier separately.
Stock Rust passed 279 Forma and 205 contract-lower tests, with three
upstream operand-width cases ignored. No adapter was used in that run.

[First measurement](oracle/first-baseline.json) covered 1,466,368 calls per sample.
K/stock median 0.567, range 0.535–0.578. Stock control/stock median
0.995, range 0.961–1.024. All three median peak RSS values were
2,162,688 bytes. Each predicate uses scalar state and a borrowed slice.
This narrow result says nothing about the cost of a full design.

## Selector cursor

K validates each continuation before moving the rightmost available
position. Exhaustion and refusal keep the cursor unchanged. Rust owns
the iterator loan and converts each published pick to usize. The 81
Rust traces include the five exact calls in selectors.rs. The unmodified
suite keeps its lazy first-pick assertion. Seven selector mutations
failed the three-arm replay. The initial --extern adapter failed with
E0463 in consuming tests. The binding crate now declares the native
library as a Cargo dependency. Integration remains separate evidence.

The scratch path dependency fixed E0463. With selectors.rs and is_name
bypassed, 279 Forma and 205 contract-lower cases passed, matching stock.
The same three operand-width tests remained ignored by upstream.
This only establishes integration of the named paths.

## Lexical rows

The Rust example links exact-forma, imports the original private lexer by
path and includes its Diagnostic definition verbatim. It extracts the ten
calls from both embedded tests, visits fixture lines, and adds separators,
mixed whitespace, escaped quotes, URLs, contractions and seeded strings.
739 input rows compare identifier acceptance, both split offsets, every
word and line in order, refusal locations, equality spacing, decoded text,
error bytes and the sequence of rewrite requests and answers. Some inputs
are multiline. Offset rows avoid copying text while scanning. A sizing
call for lines means the Rust adapter can scan the source twice.

Native modules import FormaScan once per consumer. The separate smoke
entry and lexer use the same sibling schema. The budget imports FormaWork.
No repeated declaration or join is needed for that graph. A record-valued
call still fails with LSR0203. The standalone replay, ABI and Wasm builds
join the schema, the unchanged UTF-8 and decimal digit functions from
snapshot 002 and core sources. The first full join exposed a C keyword
in a field that passed K check. The field is now short_id.

## Import work

K enters and leaves the outer budget, shares its remaining units with
nested jobs, computes tree, member and copy charges, and latches refusal.
It formats the error and decides whether the tree may be published.
A four-cell loan is per thread only in the Rust adapter. The Rust guard
forwards entry and Drop so an unwind leaves the active scope. The JSON
adapter still walks the existing serde values to marshal their structure
into a temporary Vec. That allocation can be substantial. The remaining
importers still parse JSON in Rust. In a joined port, pass the ordered
K node sequence directly.

The stock module's measured closure and spent observation supply 273
operations. Traces include the original two tests, nested scopes, last
unit, zero charge after refusal, fresh budget after refusal, maximum
credit, Unicode keys, empty containers and rejected export trees.
The standalone budget and lexical replays each passed two test functions
on the three laser test arms. The native module build first rejected
the caller's no_alloc claim. Explicitly requesting the proof on the
staged base_digits as well as its caller fixed it. Vendor files stay
byte-identical. No new numeric conversion, JSON parser or collection
was implemented locally. The whitespace predicate implements Rust
White_Space and the JSON projection is specific to this adapter.

## Integration at the three-file checkpoint

The checker and editor still determine the designs, values, ops and
callback answers. Calling either suite therefore tests the substitutions
inside existing Rust consumers. It cannot establish port coverage for
the other 50 source files or replay of their 23 test files. Integrating
the other [groups](PLAN.md#dependency-order) requires their bodies,
private-to-public conversions and vectors. In particular, the proposed
request sequence for file publication has no implementation here.
No independent reviewer was invoked and no shipping change follows.

## Three-file core result

The first combined run covered 36 functions on native64 and wasm32.
Lean approved 147 of 218 sites on each target. The other 71 retain
runtime checks. The native sibling smoke test loads seven modules.
The Wasm library occupied 14,234 bytes. The replay module, including
its vectors, occupied 276,116 bytes. Node ran all seven checks.

All seven checks passed on optimized native, forced-check ASan/UBSan
and Pilot over 1,809 Rust rows across the four streams. A row may be
one operation within a trace. These are not 1,809 Rust unit tests.
Replay refused all 44 mutations at that checkpoint. With
all three production modules bypassed, the unmodified suites passed
279 Forma and 205 contract-lower tests. Upstream ignores three
operand_limits cases in both runs. The suite retains 46 Forma unit
tests, four file tests, four inheritance tests and 225 integration
tests. Passing them does not establish that every operation they
exercise has a K implementation.

## Timing with all three substitutions available

The [second measurement](oracle/core-baseline.json) uses the same K library digest
as the combined verification run at 1fab8c3a. Each of its 27
processes returned checksum 3011914679949512704 for 1,466,368 calls to
`is_name`. Nine paired rounds gave the following results.

| Arm | Median time (ms) | Median peak RSS (bytes) | Median paired time / stock | Range |
|---|---:|---:|---:|---:|
| Rust | 17.431 | 2,162,688 | 1.000 | 1.000–1.000 |
| K through the ABI | 9.744 | 2,162,688 | 0.558 | 0.541–0.594 |
| Rust control | 17.530 | 2,162,688 | 0.998 | 0.956–1.037 |

The K call was faster in all nine rounds on this machine. The equal
median RSS values include process startup and inputs. The loop omits
line materialization, JSON projection and every other pipeline stage.
It cannot measure their cost or predict whole-crate performance.

## Sibling imports in the integrated build

On compiler dc92ac9b the [combined runner](oracle/aggregate.py)
generated two independent consumers of the same sibling types file.
Each constructs 104 records, checks 377 fields and reports a scalar
status. Both passed in one release graph. Importing names without using
them first produced LSR0202 unused import diagnostics. Import exactly
the needed names. The shared declarations and layouts are unchanged.

A minimal two-module graph also emitted a static library and per-module
Rust bindings. A separate three-module scalar call passed all three
test arms including Pilot. Native imports therefore work for those
uses. Record and arena parameters still fail at a module boundary.
An explicit native64 or wasm32 target still requires one file. The
combined build uses the same flattened providers for target verification,
mutation replay and ABI generation. It checks for duplicate definitions
and absent Forma helpers before invoking the compiler.

## Condition keys and names

The lead's expanded core begins with four private syntax helpers.
The stock pairs on either side may be in any order. Equal lengths
and equal sets suffice, even with different numbers of repetitions.
K sorts borrowed indices by key, value and position with a heap,
compares runs of equal pairs and publishes the stable order on request.
Rust lends a flattened UTF-8 buffer and three offsets per pair. The
extra copies matter for short conditions. No speedup was measured.

All 63 rows passed the three arms and Wasm. Scoped mutations were
necessary after the new file also matched the first dotted-name edit.
The original check stopped at `AssertionError: dotted`. Each mutation
now identifies one module and still must match exactly once there.
All 48 mutations were rejected, and both integrated suites retained
their 279 and 205 passes with three upstream ignores. The parser and
formatter were still Rust at this checkpoint.

## Design grammar and layout

The parser writes the order, names, values, locations, ranges,
metadata, component relationships and refusals into one caller loan.
It tracks block repetition, matching indentation and component names.
It compacts diagnostics in source order, preserving the original early
return for a missing header. On short storage K publishes no result.
The adapter owns the growth loop and reconstructs public Rust values.
Most lines require a shallow scan, while duplicate components and
params can still take a quadratic number of comparisons. Both the
transfer tape and Rust copies are live during conversion.

The formatter classifies comments independently, carries blank and
group state forward, and validates the complete candidate before
returning text. An indented comment preceding the first entry always
resolves to one level. The next code is a first entry or a top-level
line, whose minimum level for that rule is one. An absent next line
also gives one. Thus this case needs no reverse pass. Value replacement
shares the token and dial writer. The Rust edit path still chooses the
line and replacement. Its full decisions belong to the edit group.

The oracle uses every .forma fixture in the three formatter directories
and all 17 distinct newline-containing literals from tests/it/fmt.rs.
It adds malformed blocks, ranges, labels, Unicode, names, repeated
declarations, seed-derived designs and the reference formatter's
outputs. Replaying 132 parse rows initially trapped on 38 short literal
windows. Explicit bounds before eq_at fixed all 38. Nine parser tests
passed on all three arms. Seven layout tests matched 132 format calls
and 40 single-line replacements. All 19 parser and 11 formatter
mutations failed their respective suites. The formatter's first
standalone Rust harvest encountered E0277 from distinct Diagnostic
types. The private reader now includes its original syntax provider.

The [grammar build baseline](oracle/grammar-baseline.json) retains the original public
predicate workload to isolate the effect of linking the larger library.
Nine paired rounds of 1,466,368 calls each gave median times of
10.802 ms in K, 21.139 ms in Rust and 20.683 ms in the repeat Rust
control. Median paired ratios were 0.545 for K (0.449–0.595) and
0.947 for the control (0.818–1.158). All three median process RSS
values were 2,162,688 bytes. The control variation limits comparisons
across runs. No grammar timing claim follows from these numbers.

A separate [native stress test](oracle/stress.rs) makes one to three
seeded edits to each of 18,000 variants across six small designs. For
each input it compares the K parse stream and formatter bytes against
the public Rust crate, including exact refusals. All 36,000 comparisons
passed in the first run. This is native ABI evidence only. The seed
and input count are fixed so that a mismatch prints a reproducer. It
does not exercise a Rust checker bypass or allocator exhaustion.

The first six-module integration passed all 279 Forma tests, including
the nine formatting cases, and 205 contract-lower tests with three
upstream ignores. The 2,176 rows split into 24 replay tests. All 78
mutations were rejected. The compiler changed during Cargo integration
after building the core archive and Wasm on dc92ac9b. The separate
sibling probe and joined archive ran on 378c10b8. The runner now checks
the pin at completion, records rustc, uses the system archiver and runs
the three full-width operand cases explicitly after each regular suite.

## Compiler update 2

The coordinator's SILENT-FINDINGS.md records two false alarms and no
real or unchecked findings in Forma as of its scan. On 378c10b8, both
sibling consumers still import all 104 records and read all 377 fields.
The system archiver works. The native record and Arena parameter
probes still fail with LSR0203, now also producing LSR0102 at the
rejected call site. Explicit targets still require standalone source.

The [pre-audit benchmark](oracle/pre-audit-baseline.json) keeps the same inputs and
checksum on rustc 1.100.1. Nine rounds gave median K 12.879 ms,
stock 19.621 ms and repeat stock 21.321 ms. K/stock had paired median
0.597 and range 0.474–0.678. Control/stock had median 1.005 and range
0.849–1.241. All three process peak RSS medians were 2,162,688 bytes.
The controls varied enough that the measurements cannot isolate the
compiler change from host load.

## Mutation audit after the third integration pull

The new port instructions require a native kmutate campaign alongside
the three-arm checks. The [driver](oracle/mutate.py) joins the relevant
production closure and the committed vector readers, adds a scalar entry
and runs optimized K. The [audit runner](oracle/audit.py) compares its
results with the explicit [equivalences](mutation-survivors.tsv).

The first campaign exposed untested cursor continuations, malformed
budget loans and JSON triples, missing equalities at buffer boundaries,
and invalid row fallbacks. It also found a missing case in the Rust
condition corpus where one list repeats a pair and drops another.
The additional parser cases cover a bad header on its own, Unicode
trimming, malformed when clauses and a component param called when.
The formatter now uses the lexer's tested end cursor helper. It trims
trailing CR as part of the final Unicode whitespace trim of either
code or comments. The guard round the formatter's short diagnostic loan
now has a test for whether an unpublished tag was written.

The [280 sampled faults](oracle/mutation-audit.tsv) include 275 direct
refusals. Four changes preserve behavior. One mutation changes the
layout loop from less-than to less-than-or-equal. At end of input the
empty line leaves the cursor at the same offset forever. The mutated
program hit the 25-second timeout, recorded separately. The unchanged
control passed for all seven files. These default samples are a subset
of all possible faults. They do not imply exhaustive mutation coverage.

One development run stopped at `AssertionError: replace_value` because
I edited the formatter between building the library and applying its
mutations. The root runner now takes a snapshot before it builds. The
new refusal test first hit LSR1003 when it held the borrowed rows over
a second edit of the tape. Limiting the lifetime to the comparison
block fixed it. The production join now runs independently of Rust.
The regular runner also verifies reference file hashes before harvesting.

The [post-audit name workload](baseline.json) had median K time
15.314 ms, Rust 25.062 ms and Rust control 23.743 ms. Nine paired
rounds gave K/stock median 0.596 (0.326–1.118) and control/stock
0.947 (0.729–1.141). One K sample was slower than stock. Each median
peak RSS was 2,162,688 bytes. The control variation and narrow workload
preclude an adoption decision.

## Verified six-file integration

The [combined check](evidence.json) on 378c10b8 and rustc 1.100.1
ran the same 33 checks on optimized native, forced-check ASan/UBSan,
Pilot and Node Wasm. The 2,189 Rust rows include 716 names, 81
selector traces, 739 lexical rows, 273 budget operations, 64 condition
cases, 138 designs and 178 layout or replacement cases. Replay rejected
all 78 targeted mutations. The native stress loop again matched all
36,000 results. The second native audit reproduced the sampled outcomes
above, including the single timeout.

Lean approved 515 of 932 sites across 83 functions on each target.
The 417 remaining checks stay in place. The Wasm library used 61,047
bytes and replay used 550,836 bytes. Joining production code without
a Rust tree, running the combined build after merging ff3c572c6 and
running the benchmark all yielded the same K source digest.

Stock and integrated runs each passed 279 Forma tests and 205
contract-lower tests. Both also passed all three ignored operand
limit cases when run separately. The adapter bypasses six of 53
source files. All nine cases of tests/it/fmt.rs run against K.
The other 47 source and 22 test files belong to ten open groups.
No group checks or requests had arrived at this merge. Passing the
suites with remaining Rust bodies only supports the [listed rows](core/coverage.csv).

## Values and provider selection

The expanded library selects a closed set of declarations from unchanged
vendor copies. The numeric reader and shortest writer come from num.
Family validation uses plan's CSS family-name predicate. Transition
validation uses motion's parser and its word tables, with the 95645d51
snapshot kept separately from earlier vendor copies. The stock motion
path already uses libm 0.2.16. No new platform trigonometry was needed.
The standalone assembly command produced the same bytes as the library
in the group check. The combined runner compares the core and vendored
base whitespace predicates with the pinned Rust char predicate over
1,112,064 Unicode scalar values, including all 25 accepted values.

The CSS and motion integrations exposed the cost of re-encoding a parsed
tree. A flat input with absolute subtree ends permits K to advance over
one argument or scan a nested function without recursion. The typed
adapter preserves argument order, unit spelling and the original text.
The quantity machine keeps running sum and product slots separate, so
a nested expression can replace the previous operand without copying
the rest of the frame. Rust callbacks run in response to K requests.
The resolver test emits both the next request and the final result,
so a lookup in the wrong order is observable even when values coincide.

The residual checkpoint ran 2,301 vectors in 22 tests, including signed
zero, nonfinite refusal, cancellation, scale, selection, CSS and folded
columns. Optimized native, sanitizer, Pilot and Node Wasm agreed. All
27 targeted faults failed replay. The two Cargo suites passed with the
same counts as core. The next replay widened to 6,358 rows over 76 tests,
including the shadow tuple grammar, the 256-atom limit and guard entry at
reference depths 511 and 512. See the [group evidence](values/evidence.json)
for the exact integration reached.

## Compiler update 3

The 03:21 merge included the new compiler revision. The checker
now tests shared arguments directly. One sibling creates each record
and another reads every field, in addition to both constructing and
reading the 104 records locally. This also works on wasm32. The earlier
record-argument and explicit-target limitations no longer apply. The
production assembly remains flat to select private provider closures
and to expose a single ABI for the scratch Rust bindings.

Recompiling the immutable vectors dominated the values mutation run.
The group check now shares constants and unaltered functions within
a batch. For each fault the generator copies the changed function and
its transitive callers under a unique prefix. It preserves string
literals, comments and the vector inputs. Each exported fault test
requires a disagreement with the Rust oracle. The control must first
pass every test. Each fault must then be detected separately on the
optimized, sanitized and Pilot builds. The native kmutate sweep still
alters one K file at a time in independent copies.

### Shared whitespace provider

The original scanner's local predicate is gone. The text provider in
`vendor/base/text.lsrk` is a byte copy of snapshot 005. The joined build
includes its scalar and validation code, page index, flag pages and
whitespace lookup. Case conversion is outside that closure. The combined
test regenerates the Rust whitespace set and compares snapshot 004,
snapshot 005 and the lexer on every scalar. All three give exactly the
same 25 characters. The updated native values archive verifies with
1,755 approved sites and 1,591 residual checks across 268 functions.

### Repeatability after the provider change

The old whitespace fault changed an inline test for U+3000. The
corresponding new fault suppresses the shared result at U+3000.
The scanner also checks the u32 sum limit before appending two spans
and backs up to a scalar boundary when resuming a rewrite. The new
capacity and previous-scalar mutations both failed the three-arm
comparison. The native audit totals across the seven core modules
are 276 refusals, three equivalent changes and one diagnosed timeout
in the mutated formatter. Across 12 values modules the seed-1 samples
gave 460 refusals, five equivalent changes and no timeouts. Values
sampling was incremental over the update 2 and 3 compiler builds.
The regular group check uses one compiler from start to finish.

The update 3 name benchmark ran 1,466,368 operations in each of nine
rounds. Median times were 14.844 ms K, 29.878 ms Rust and 31.088 ms
for the Rust control, with a median peak of 2,162,688 bytes for each.
The median paired K/Rust ratio was 0.493, range 0.339 to 0.702. The
control/Rust ratio ranged from 0.508 to 1.637. Shared machine load
makes the ratios noisy. They describe the name predicate only.

### Wide sums and callback progress

The first integration with the entire values adapter returned the
expected size refusal, but the original two-second wide-sum test
measured 2.667265709 seconds. It generates 200 tokens with 60 min
expressions per token, then sums their names. Replaying the prefix
at each nested request repeatedly combined the same residual terms.
The K quantity entry now retains its 32 operator frames, input offset,
reply offset, pool cursor and stack depth. After the final addition
of an argument it clears the pending operator before requesting guard
release. A short loan restarts with the known replies, without repeating
external calls. The unchanged isolated test passed three times at 0.12,
0.13 and 0.11 seconds. This is a regression check on a shared machine.
The suite still enforces its original limit.

### Generated comparisons

The seed-1773 grammar test exercises both parse and format on each
mutated design. It stops at the first disagreement, including location
and diagnostic bytes. After adding line breaks, Unicode and control
characters, all 2,000,004 comparisons on 1,000,002 inputs matched.
The seed-6907 values test compiles the stock CSS and lex modules in a
Cargo example and compares the K item tape, including f64 bits, or the
full rejection tag and text. It composes nested calls, empty arguments,
quotes, operators, exponents, control characters and multibyte text.
The generator also exercises 4095–4097 bytes and 31–33 nested calls.
All 1,000,000 CSS comparisons matched. Both Rust inputs are str, so the
generators produce valid UTF-8. The K-only buffer tests are separate.

## Values integration after the continuation repair

The [values evidence](values/evidence.json) records 12 files
bypassed, including six core files. The 6,377 rows passed in
79 tests per arm and under Node Wasm. The targeted campaign refused
59 faults. Lean approved 1,772 sites on native with 1,593 residual,
and 1,772 on Wasm with 1,593 residual. Production Wasm occupies
258,611 bytes and replay 1,164,750 bytes. Each of stock and
integrated passed the original 279 Forma tests, 205 contract-lower
tests and three separately enabled operand-limit tests. This includes
the wide-sum case under its original time limit and the four parity
tests. These exercise value inputs with the downstream checker and
colour algebra still supplied by Rust. The million-input CSS campaign
ran separately on this same library and now runs inside the group check.

## Color

The [color group](color/NOTES.md) adds K interpreters for icon
sources, aliases, component placement, parameter lookup and color
folding. The color frame stack holds item and reply offsets. A fold
can stop for a name, a guard acquisition or a release. The harness
records each prefix of the original callbacks and the final answer.
This checks order even on error paths. It keeps the original depth
accounting in the reference. The integrated adapter still dispatches
to the existing scope and depth API pending the check group.

The 2,032 replay rows comprise 344 icon, 94 parameter, 419 color
projection and 1,175 folding rows. The reference uses the locked
exact-color libm path. No additional platform math call was required.
The K closure uses the original vendor declarations at 177a80bac,
including the default signed-zero tie data on all targets. A scratch
probe with the opposite data bit passed the 1,994-row replay on arm64.
This is not a run on x86-64.

Two differences came from boundary cases. The generated fold at seed
5729 for `color-mix(in oklch, white 25.2%, #000 0%)` retained the
converted white hue in Rust. K incorrectly replaced both missing
hues with zero. The interpreter now borrows only a meaningful hue
and preserves each converted hue when neither endpoint has one.
A surviving argument-loop mutation also revealed that a trailing
comma requires another argument. With a color space but no colors,
a missing list and a list containing an empty argument give different
diagnostics. Both distinctions now have explicit faults and inputs.

The [audit](color/oracle/mutation-audit.json) covered 40 sampled
mutations per implementation file. The replay refused 352 of 360.
The [eight survivors](color/mutation-survivors.tsv) concern UTF-8
continuations, unreachable or repeated bounds checks, a discarded
intermediate and an extra read of the stop marker. The samples were
run by file as cases were added. They are separate from the targeted
mutations in the group runner.

The [color integration evidence](color/evidence.json) checks a join
bypassing 16 files, including four from color. All 44 tests passed
on the three native replay arms and under Node Wasm. Each arm
caught all 96 targeted faults. Lean approved 3,072 sites on each
target with 2,398 residual. Production Wasm used 507,947 bytes
and replay 998,794. Stock and integrated each passed 279 Forma,
205 contract-lower and three explicitly enabled operand-limit tests.
The same native K archive matched one million icon inputs at seed
87917 and one million fold inputs at seed 5729.
## Semantic checker

A raw token name, an accepted binding and a role alias have different
lifetimes. The checker records written names first for the unset-length
test. It then builds the accepted bindings, distinguishing token, dial,
icon and refusal on each spelling. This avoids an accidental fallback
to a base when a written token's declaration was refused.

The graph uses indices into a u32 arena. Every cell belongs to a token
and tuple. The active stack is independent of the memo so a reference
can see a cycle even when reached from a hidden value. Repeated requests
for a completed value share an opaque typed handle. Ordered per-tuple
reads are stored separately from declaration-order dependency lists.
Trace projection compares the actual two lists in each tuple before
assigning a compact index. Hash matches alone would be insufficient.

The influence sweep is a second consumer of the same graph. It freezes
reverse edges only after the baseline, assigns the current dial as a
visit mark on enqueue, and sorts the affected subset with an in-place
heap. The capacity of the work queue is the token count. Only reached
cells are cleared and restored. Probe values are generated in K. The
host presents integer and string fields separately from f64 fields
so structural comparison handles signed zeros and NaN with ordinary
floating equality. The stock example records typed replies inside the
sweep before the reference compares them.

The final error pass uses a stable bottom-up merge of offsets into the
diagnostic bytes. Sorting deliberately omits the message. Deduplication
checks the complete record only against its immediate predecessor,
including when two different messages tie on the entire sort key.

The optimizer can turn the guard on a saturating tuple product back
into a wide multiply. The joined wasm32 link required splitting the
64-bit accumulator into 32-bit limbs. The checked source and Node
replay use the same implementation as native. The compound assignment
for doubling a merge run is written as an explicit multiplication.
## Compiler update 4

The new name benchmark used the same 1,466,368 operations in nine
rounds. The medians were 12.327 ms in K, 20.557 ms in Rust and
20.400 ms in the Rust control. Peak memory had a median of 2,162,688
bytes in all three arms. The paired median ratios against Rust were
0.585 and 1.005 for K and the control. These are single-machine
measurements for the identifier predicate.

The core native join changed from 518 to 517 approved sites, with
the same total of 939. Comparing runtime checks by function in the
two generated C archives shows one extra checked u32 addition in
forma_work_message. Its indices include two literal lengths and
the length of the decimal representation of a u64, at most 20
digits. Lean lacks that fact across the base_digits call. The
runtime check remains enabled. I also compared the prior checker
preflight to the new combined checker. New runtime checks cover
offsets and slice widths in token diagnostics, color arithmetic
and numeric conversion. The two deliberate source changes in the
axis product and error merge also change their checked operations.

## Folding, contrast and IR

The public layer adds a user-visible ordering rule distinct from the
semantic checker. If a successful colour check has no icon errors,
base-name refusals alone follow declaration order. The other refusal
paths use stable location order with no tie-break on diagnostic id and
no deduplication. A synthetic design with reverse source positions
makes the difference observable. The K passes share the checker's
diagnostic framing and use a separate merge comparison.

There are two kinds of colour comparison. Ratio uses the original
evaluation order for composition and luminance and the shared base
snapshot 006 power routine for the nonlinear branch. The two-digit
hex reader mirrors unsigned Rust parsing even for a leading plus in
an individual channel. Platform power is measured separately. For
declared pair warnings, the comparison cuts to two decimal places
before selecting a minimum. Positive integer hundredths preserve that
ordering and allow emission of the two digits without another decimal
rounding operation. White text queries select on raw ratio bits, which
are ordered for positive finite values. Their scheme travels in the
otherwise unused sign bit.

A publication loan is retried in full on a short destination. The IR
writer uses the same rule with a first-occurrence table of string
offsets and a per-tuple index, borrowing CSS bytes from the immutable
input. The digest multiplies with wrapping arithmetic. Escape tests
include all ASCII controls because a generic JSON string serializer
would produce different bytes for several of them. The adapter still
projects the result of earlier K CSS calls into typed values, then
back to packet fields. Those extra copies are integration overhead.
The IR writer and byte digest are local K implementations of the exact
Forma format. No new shared dependency on a Rust serializer was added.

The production base directory now matches snapshot 006 and includes the
libm sources and license. The decimal digit helper in the actual join
is unchanged. The sibling build now stages fields alongside number
and the previous whitespace check uses its historical snapshot 004
from the oracle archive. The root check compares production copies to
the published snapshots before staging its immutable input.

The folding run agreed on a million generated ratio inputs with Rust
libm, accepting 843,750. Platform ratio differed on 92,564, by at most
six ULP. The separate power measurement observed 98,449 differences,
by at most one ULP. All 2,400 traced and cached generated designs
matched, including 352 successes with IR. In the first attempt at
skipping individual calls, bypassing value lookup returned index
zero and the test happened to ask for token zero. The amended test
selects the second token. The rerun detected all 20 bypasses, including
the cache route by observing the number of fresh folds.

The aggregated stock suite once failed while rustdoc loaded two
dependency artifacts during overlapping group and crate runs. Repeating
the doc stage in an independent target passed. The root snapshot now
assigns a separate target to all its children so a concurrent writer
cannot replace artifacts in the root runner's target.

## Transactions

The comparison is intentionally over declarations, including designs
that do not check. History uses an ordered union with an independent
first-occurrence index per version. The reverse token walk finds
anchors in linear time. Native parameter closure needs two notions
of equality. Treating the lowercased word as the returned name would
lose an actual spelling. The K queue publishes all exact spellings
and expands each lowercased declaration chain once. The session packs
typed values as discrete fields and f64 lanes, reusing the checker's
projection. This preserves numeric equality without conflating a
length and a number with the same printed magnitude.

These joins add the shared base comparison from snapshot 006. The
provider selector excludes the UTF-8 functions the core already
supplies. I verified identical production digests for the earlier
five groups and the independent edit slice after that change.
The snapshot has no Debug string formatter. transactions/debug.lsrk
implements the file-error formatter with a local table generated by
the pinned toolchain's Debug implementation. The check regenerates
the transition points for all scalar values and tests the interval
boundaries. No host Unicode predicate or serializer is used in the
library. Filesystem errors retain their platform wording.

Three replay batches initially disagreed on icon changes. The
read-only declaration conflict has an absent current value even for
an icon present in all three versions. The K implementation now
selects that conflict before interpreting the icon as a token.
The first integrated plan run also trapped on a final short suffix
of a CSS string. Literal eq_at requires enough bytes to hold the
needle. Bounds on that probe and on diff signs fixed all six
session failures. The real host tests cover concurrent edits both
with and without a byte change. The preparatory integrated rerun
passed all 279 Forma tests, including the 30,000 declaration history
sweep and the 40,000 dependent token plan.

The edit implementation landed after the first session test. The
joined preflight with the complete edit provider ran the same public
Rust example against each library in an isolated scratch directory.
It compared one thousand generated history triples and the transaction
and host traces, then replaced one generated binding at a time with
a default return. Each of the 22 skips changed a result or prevented
decoding a required value. No edits to the writer's directory were
needed. The root runner will revalidate the full edit join, whose
earlier independent evidence predates the folding provider.

The final release preflight caught all 109 targeted changes after
adding restoration and normalization cases. The separate seed-one
sample changed 600 expressions. A boundary change at the end of the
declaration list still survived when a checked token was present
but not retained. Enabling computed colors in the private case
exposed that extra iteration. The completed sample now rejects 581
changes and documents the remaining 19 by file and source line.
The ordinary group runner checks the saved sample against each
source line and all equivalence explanations, and records its
digest in the evidence. The full replay still reruns the targeted
changes on the three builds.

## Exchange reader checkpoint

CSS comments leave spaces. The reader stores the original line at
every replacement boundary. A linked opening stack in the mark
index pairs braces in one pass. Unclosed braces remain distinct
from literal unmarked bytes. Each block keeps its declarations until
the next nested rule or closing boundary. Copy cost is charged at
publication. Refusals link to their source offsets so a late refusal
about an earlier enclosing rule retains source order.

The shared base 006 JSON, pull and radix files are copied unchanged.
The selector now excludes the base_digits already present in core.
The K reader follows the shared object index, preserves number bits
and emits a tape of decoded entries and subtree end offsets. The
Rust API materializes caller-owned Values from that tape. The Rust
adapter does no source parsing. A typed tree loan goes in breadth
first and K selects strings in depth-first order. The first two
million-case runs compared original CSS declarations and reports
and JSON values and error wording independently.

The selector expander carries one sorted, deduplicated level at a
time. K chooses the first name for each declaration, indexes sparse
theme sides and sorts the winners by target then variable. One memo
per variable is sufficient because that traversal finishes a target
before advancing. The explicit path holds 257 declarations including
the final literal. A longer walk saves only the start as refused.
The engine then finds cyclic components with an iterative Tarjan walk.
Failures spread backwards in waves. For competing failures on one
wave K retains the earliest target. Rust services requests for source
names and literals, then decodes the outputs.

The role traversal uses two indices and one reversed edge list.
Exact names take precedence over the editor's shared role spelling.
One mapped token determines a pair of source and design definitions.
Without a mapped token, alternate spellings share a design definition.
The query retains alternate spellings actually mentioned. Holding
predicates are asked once per pair in first-use order. The split test
propagates two independent bits for an affected value and a branch.
The dial search compares token identity, including equal but distinct
tokens, and marks both selected and other readers.

The joint kind probe keeps an insertion-ordered queue of referenced
colours and a line interval for each included token. It sends only
used axes to the checker. K matches refusals to the intervals, removes
failed colours and retries remaining typed tokens. A changed untyped
declaration is checked without a kind annotation. K compares its
inferred kind on success. The oracle logs each request and complete
reply as well as the final reasons. No generated text is parsed in
the Rust shim.

The landing pass compares errors by id, line and message, leaving
the column out exactly as the original does. Name lookup for laid
values and for applying changes uses different duplicate policies.
The former uses the first occurrence and the latter the last. The
reverse index for carrying a refusal also uses the last imported
occurrence of a name. Its edge list preserves source order as the
refusal queue is a stack. Quoted strings are text for this pass,
whereas role reachability scans words even inside strings.

A checker request borrows one of four layouts. The first projects
the axes, the second lays all active proposals, the third leaves
out one candidate and the fourth keeps it while omitting its peers.
The next action depends on whether the same error id and line
remain. On a scratch retry the read stack starts over before K
commits any work charge. A normal checker request spends its
charge before the adapter constructs the new design. Source groups
are linked backwards by name so settlement emits entries in the
original order without a scan per token. Derived sources are reported
and excluded from the count.

## Compiler update 6

The identifier benchmark under 335a4d45 checks 1,466,368 names in
each process. Across nine paired rounds the medians were 14.699 ms
in K, 24.657 ms in stock Rust and 23.093 ms in the Rust control.
The median of the paired ratios to stock was 0.551 in K and 0.968
in the control. All three had median peak resident size 2,162,688
bytes and checksum 3011914679949512704. The core benchmark library
has 517 approved sites and 422 residual checks in 86 functions.
These are shared-machine samples of one predicate.

The root record check already constructs every published record and
passes each by value to a reader in another file. The byte and word
arrays at the host boundary encode variable-length data and offsets
within borrowed packets. A host-callable export still uses those
loans. The private K call graph owns the table contents and the
decisions about their publication. The const constructor issue in
tokens.rs concerns Rust constant evaluation across the ABI.

## Exchange integration

The exchange gate bypasses 38 production files including the five
shared importer modules. Both Rust library combinations passed 279
Forma tests and 205 contract-lower tests. The three ignored operand
tests also passed in separate runs. All 65 calls in the 13 import_kinds
cases matched on input, vocabulary and result. Skipping each of 47
exchange bindings changed 35 answers and caused 12 assertions to fail.
The CSS comparison used seed 9143 and the JSON comparison used seed
7241, with one million documents per reader.

Native and Wasm verification each approved 7,493 sites and retained
7,587 checks in 1,066 functions on compiler 335a4d45. The Wasm
library used 687,190 bytes. With replay it used 1,333,493 bytes.
The 91 tests used 947 Rust rows and additional private-state cases.
All passed on the three native arms and under Node. The gate detected
136 targeted changes. The independent sample detected 950 out of
960 changes. The ten equivalent changes are explained in
[the exchange ledger](exchange/mutation-survivors.tsv). The independent
sample finished while the gate was running and is recorded separately
in the exchange oracle.

## Theme importers

Tailwind has two independent orders. An override keeps the first
insertion slot, while a declaration after a reset receives a fresh
slot. The order of removal also affects the reports. The K input
index reserves a queue only for each distinct namespace actually
reset. Each new slot joins the queues for its matching prefixes.
Removing a single key clears the slot. A later wildcard then skips
that slot and can still remove a newer declaration of the same key.

Comparing final reports missed a mutation that reserved the same
queue twice. That had no visible effect on a roomy table. The
private checks now inspect the namespace count, the slot chosen by
a repeated reset, and the exact size of the last two-word link. They
also lend a buffer one word short to the public slot builder. The
same distinction matters for type parts. The same suffix can request
a separate fold for a type and cause a refusal for another kind.

On a chain of references a cached expansion at one depth can exceed
the limit at another depth. K indexes each result by both the key
and the caller depth. It charges every substitution, including reuse.
The length cap on one output is checked after substitution errors.
Truncating storage after the first excess byte still lets a later
missing variable determine the reason. A direct test sets the spent
counter just below 16 MiB to check the last byte, the first excess
byte and a subsequent empty substitution.

The extra call comparison captures input, design, vocabulary when
present, and the complete public return in the same order in both
processes. Both sets of unmodified tests also run. Only the extra
transcript fixes the number of repetitions of each scale input.
That makes the comparison independent of the time taken by either
implementation.

## Crossing the theme and exchange boundary

The source history crossed this boundary twice. Each theme importer
produced named groups with the original block, variable, spelling,
token and reason. The adapter reconstructed nested Rust vectors,
joined the groups, and sent just the names and blocks back to K.
For a refusal it used the indices from K to copy a report and replace
its token and reason. This left an intermediate object whose lifetime
extended across a checker callback.

The shared directory in [origins.lsrk](shared/origins.lsrk) now owns
the publication cursor and the index. Its record fits in four words
and the groups occupy a variable-sized loan. A failed append cannot
change the visible count, end or earlier directory entries. That lets
the caller retry even after an incomplete token or an exhausted buffer.
The same K module works when imported from a sibling and in the full
ABI assembly. The binding lends two lists and a checker reply. The
existing exchange name lookup sees the same first field for each
source. K computes the final report text from the complete record.

A missing test for ordering came to light when changing the two output
passes had no effect. All retained indices happened to precede all
refusals in the first vectors. Running the same Rust calls with a
refusal first killed both substitutions. The integration control also
returns an incorrect order after an otherwise valid K call and checks
for a difference in the public answer.

The 40-change sample on the sibling rejected 36 changes. All four
survivors are explained in its ledger. The one-word-short directory
case is distinct from a successful directory followed by insufficient
room for the reply count. At exactly 100 bytes the latter test must
return short even with no groups. The first theme-wide sample after
adoption rejected 1,345 changes with 38 explained equivalents. Both
samples used compiler 335a4d45. The root base comparison found all
vendored inputs byte-identical to snapshot 007.

### Folding result publication

`shared/folding.lsrk` moves result ownership into a loan that survives
more than one override. A failed probe rewinds tentative writes, then
publishes the complete diagnostic stream under the same key. Exact
numeric payloads avoid recovering a value from CSS. The two test
functions are separate K consumers. Early mutations found exact-fit
and null-handle gaps, including an empty last string. The capacity
mutation at 24 bytes cannot fit either required length word.
This gives lower a result store. It does not establish that lower
has removed its Rust calls. No foreign rows are counted here.

### Design publication

The K parser can be imported as a sibling when staged from the same
production sources. Its original grammar records need no second
parser. `shared/design.lsrk` indexes them by source and parent.
A package override hides the token and its children as one unit.
A selected when has its own value position. Keeping it distinct
from the declaration avoids losing the original diagnostic offset.
Tests exercise two packages with the same short component name and
different parameter lists. The ambiguity is on component identity.
An exact home still finds the original declaration.

The shared handoff checked three probes with the original library and
again with an integrated K build at 335a4d45. The downstream caller
reproduced all 24 tuple values, both icon records and the diagnostic at
line 11, column 20 on the three test arms and on wasm32. The first
fixture had a conditional duration and therefore gave only errors.
The revised fixture retains that explicit rejection and varies a length
on the successful path. The replay asserts nonempty values, icons and
errors to keep an all-error case from passing as coverage.

### Package line bands and override probes

Lower needs two locations for a replacement. The name still refers to
the declaration, but the value may come from a later condition. Keeping
the original source and both row handles in the table frame also lets
lower report an error before translating to a package line. The source
grammar remains immutable. Table links in FormaDesign are offsets in a
separate output loan, so a failed append can be retried without exposing
a partial design. The exact same frozen record type now passes into
lower's design arena without a second declaration in the parser.

For the three-probe differential, Wasm produced 526, 526 and 530 bytes
excluding the reserved prefix. The integrated Rust caller converts
those frames to public types and no longer appends library declarations
or sets override values. It invokes the K-backed layout and checker.
The stock side independently clones, selects and joins through the
original Rust API. Both produced the same two successes and one
refusal. Tests of the shared result loan separately compare the values
with the independent reads. Profile substitution, the choice of probe
sets and foreign call-site adoption remain lower's work.

The focused caller also rejects a missing packet and the next valid
packet substituted for the requested probe. The shared audit rejects
153 of 160 sampled changes. Each of the seven remaining changes has
an equivalence argument in the survivor ledger. In particular the
two band checks compare the same line whenever the band is nonzero.
The sibling checks include 15 module tests and one generated consumer,
plus a separate opt-in consumer using the downstream K declarations.
The combined build at 3214567e approves 9,251 sites and retains 9,611
checks on each target. These interface checks add no Forma file credit.

### A generation loan for the CLI

A parse cache can answer before a fold exists. The new generation
arena records the materialized design and the exact source hash up
front. It permits one later publication when the result header and
folding agree on the design, tuple count and probe. A later source
version cannot observe a fold by reusing the same cache index.
Original row handles stay in the materialized frames, so the CLI can
name a package source and still report the precise conditional value.

The extra consumer imports contract/cli's cache table and checks the
source digest independently. It reads lib.curve from source 35 at its
original line 4 and reads the selected 8px parameter. The cache grows
a K arena in Wasm. Growth detached the Node view used to read the
test return slot, which produced an undefined result even with a
successful call. Acquiring a fresh view fixed the original binary.
The two-space base SHA-256 source is unchanged from snapshot 007.
Only leading indentation is normalized in the joined build.
The generation sample rejected 39 of 40 mutations. The redundant
zero-header rejection is enforced inside the Folding reader as well.

### DTCG and Pen callback journal

The CLI needs an import together with its baseline.
K keeps a generation and a serial with each published row and checks
the generation before each completion. A selected explicit baseline
must have the current axes and context mapping. With a header the
newest kept export with the digest wins before a fresh export. The
headerless case considers only matching context names and refuses
two different digests even when the same one occurs more than once.

The public Rust example wrote 5,474 bytes of DTCG. Changing the ink
colour produced the same SetToken with an explicit, kept or fresh
baseline. Ordinary DTCG and Pen produced AddToken for ui.pad and
p.fill respectively. Each had one source value, one mapped and none
reported. The K handoff tested all seven column handles and checked
the output bytes. The transfer sample rejected all 40 changes.
This proves the callback protocol. DTCG conversion, Pen reading,
edit planning and marking remain separate provider work. The probe
uses the Rust implementations for those calls. No provider file or
foreign row is counted on the strength of this test.

### First completed importer

The source-directory snapshot replayed 3,720
stock calls in 193 test functions. It rejected all
220 named faults and detected 32 missing bindings. Returning an
incorrect order after successful settlement changed the result.
The integrated tests matched stock for 279 Forma and
205 lower tests plus three full-width cases.
Each of four public import entry points ran one million generated
comparisons. This closes Astryx. The archive is the source-directory
snapshot, before the later package-table and override API for lower.

### CSS sheet and remaining shadcn operations

The K packet distinguishes the counted source, the first theme
block and the output route for every block. The typed shadcn replies
now include owners and accepted values. Injecting a wrong answer in
the declaration copy originally changed nothing. Mutating the actual
returned pair instead changed the public result. In the focused run,
all 37 skipped bindings were visible and all four changed successful
replies changed output. The 121-call transcript matched stock.

The three-group capacity test exercises all shorter outputs through
an exact 170-byte fit. The first two groups fail for distinct reasons
and the third accepts a value. Four equivalent sample changes remain
in replies. An empty list can finish at its count word, but a pair
needs both offsets and two lengths. The expanded group sample rejected
1,454 of 1,497, with 43 explanations. The ten shared modules alongside
it rejected 391 of 400, with nine explanations and 34 test functions
across the imported probes. Full importer coverage awaits integration.

The combined preview with the four additional modules, the CLI
generation and transfer APIs and the lower probes verified 1,339
functions per target. Each target approved 9,527 checks and retained
9,797. The Wasm library was 835,963 bytes. The preview result in
[joins.json](shared/oracle/joins.json) includes a digest of the exact
join. It is separate from the full stock and integrated run.

### Running the checker from materialized inputs

The lower caller used to supply precomputed checker replies to the
Folding writer. [The direct test](shared/test_probe.lsrk) lends the
parsed rows, the selected override ID, declarations and vocabulary.
The K entry point [forma_check_probe](shared/probe.lsrk) lays out the
parameters, schedules dependency reads, folds the values and icons,
and publishes diagnostics through the same book. The result is
committed only after all of its rows fit. A mismatched probe and a
short destination both leave the first result readable. The test
compares all 24 value rows and both icons of two admitted probes.
The third returns the unknown token error at line 11, column 20.

The [stock example](shared/oracle/checked.rs) supplies 19 additional
designs. The K test compares the complete table through the exact
last byte, including scalar bits. These cover all nine token kinds,
multiple axes, forward references, cycles, inherited and unused
dials, invalid motion, icon references and an empty design. The
[run](shared/oracle/probe.json) matched 61 more values, two icons
and 16 errors on optimized and sanitized native, Pilot and Wasm.
The [separate lower test](shared/oracle/lower.json) runs the actual
consumer operations on these shared types. These are interface
checks. The consumer owns its coverage and range policy.

The Wasm arena ABI uses the default stack. A fixed scratch array in
each nested call overflowed it. Caller-owned byte loans and growable
dependency frames leave room for nested color and quantity calls.
The registry needs 32 header words, seven per hash cell, ten per dial
and twelve per token. The example with four tokens needs more than
256 words. A larger registry and graph fixed the short-loan result.
The direct API publishes token and icon rows and ordered diagnostics.
It does not expose the checker's internal dial traces or warnings.
Fixed internal scratch still bounds complex operands. A short or
unsupported evaluation is a failed call, never an admitted table.

The joined [direct2 preview](shared/oracle/joins.json) verified
1,399 functions on each target, with 10,093 Lean checks approved
and 10,514 residual on each. The Wasm library was 901,164 bytes.
This preview checks the combined production sources independently
of the full crate test runner. The CLI integration now calls the
same K checker to produce the selected 8px result before lending
the generation to the cache. It also checks the digest, origin
locations, incorrect probe and stale generation.

The direct caller also clips a binding list and a nonempty vocabulary
at every nonzero short length. It rejects an invalid design, an open
book, duplicate lookups, an empty registry or graph and short output
loans. The exact-sized destination still accepts the empty design.
The audit driver limits individual processes to 120 CPU seconds.
Changing `and` to `or` in the parameter walk can otherwise loop at
the end of the list indefinitely.

The lower cross-test now appends two more designs using lower's
actual `cl_design_probe` indices, keeping the first design's axes
and icon handles. It reads 8px from the second selection and the
same error bytes from the missing one. Both are found by their
new design and original selection. The 20-case probe command also
compiles three versions of the handoff. Only the unchanged provider
succeeds. Skipping execution and substituting probe zero for the
result key both compile and return a failed comparison.

Two public wrapper mutations initially survived. I injected a
failed Folding push into the writer and an unsupported evaluation
into the kernel, using otherwise unused test scratch sizes. The
wrapper under test is unchanged. A failed push must leave its book
and Folding count untouched. An unsupported evaluation must return
all ones. The ordinary run uses the two original provider modules.

### Theme integration

[The theme evidence](themes/evidence.json) covers all three
import modules. The K production source is the same as in
7e8da3d2e3. The check resumed after an interruption by rebuilding
the unchanged inputs and validating the first 17 completed batches
against their original receipts. It rejected all 230 changes,
including both separate trap cases, and replayed 3,818 vectors in
206 tests on all arms and Wasm. The 1,276 production functions had
9,239 approvals and 9,528 residual checks on each target.

Stock and integrated runs each passed 279 Forma tests, 205 lower
tests and the three separately run full-width operand tests. The
generated driver compared one million examples per entry point
across Astryx, shadcn, Tailwind and Tailwind with explicit vocabulary.
The public transcript covers 42 cases and 121 calls. The comparisons
detected each of 37 bypassed bindings and each substituted sheet,
literal, draft or axis reply. Reordering retained declarations
changed output and corrupting the movement count caused a panic.

All 2,542 theme source lines have integration evidence. The two
test rows retain partial status for DTCG and dial marks. The shared
audit in this snapshot covers the ten siblings at the time of the
theme build. The later direct checker is verified separately.

### Direct checker boundaries

The expanded stock sample covers 31 designs, including conditionals
that hide a default, ambiguous selections, colour dials, fixed
schemes, shadow chains and invalid motion names. All 32 tests in
[the sibling run](shared/oracle/probe.json) passed on all three
arms and Wasm. With the three overrides this compares 95 value
rows, four icons and 27 diagnostics.

The independent checker audits include private K callers in
`shared/oracle`. A caller can probe a short scope, a negative
zero, failure to allocate a reply or an out-of-range ordinal.
The injected upstream failures use reserved scratch lengths only
in the copied providers. The file being mutated stays verbatim
in each run. The published modules contain none of those hooks.

The [full shared check](shared/evidence.json) passed 64 module tests
and the handoff and transfer consumers on native-o3, native-asan-ubsan,
Pilot and Wasm. Bypassing the checker or substituting the wrong probe
failed the guard. The four new modules rejected 157 of 160 independent
mutations. The complete ledger rejected 548 of 560, with the [remaining
cases](shared/mutation-survivors.tsv) explained individually. This
provides the checker for the 8,160 lines of waiting lower rows. Only
the consumer's integration can change its coverage ledger.

## DTCG inheritance

The [reader slice](dtcg/evidence.json) regenerated 341 stock results
and passed nine tests on all three arms and in Wasm. The same 85
functions verified on native64 and wasm32 with 552 approved sites
and 393 residual checks each. All 16 targeted faults and 158 of 160
independent faults were refused. The two [equivalent
changes](dtcg/mutation-survivors.tsv) concern a UTF-8 continuation
and an empty output loan.

A small destination and a small work allowance can fail at different
steps. With a one-byte pointer loan, a reference to a longer key
must stop before charging the next group. The first short-loan test
also failed later if the early check was removed. The budget at
exactly the first member charge exposes that difference. The stock
helper calls are private, exposed to the example in scratch. The
public read, plan and Pen bodies remain in Rust, so the partial file
stays at rung 1.

### Token collection

The walker emits ordered `FormaDef` records with original paths,
inherited types, relocated JSON and Studio refusals. A late error
can be shorter than the rows it replaces. Once the answer fills,
continue the work and skip provisional writes. On any short return
the four work cells retain their incoming values. A one-byte-short
test found this case in the first run. A separate sweep tries all
83 insufficient capacities for a whole alias and a short lookup key.

The extended [reader check](dtcg/evidence.json) passed 454 cases in
12 tests and refused 24 deliberate faults on all three arms. All
12 tests passed in Wasm. Lean verified 95 functions with 644 approved
and 442 residual checks on both targets. The independent sample
rejected 197 of 200, including 39 of 40 in the new walker. The
public importer still needs file selection and external resolution.

### Document resolution

The [reader check](dtcg/evidence.json) now covers a directory of
named JSON tapes. Each reference carries the file that supplied the
resolved value. A sibling `sources` field changes that owner. An
ordinary sibling only replaces the corresponding member. A borrowed
object can be reused without a copy when there are no siblings.

The check matched 895 examples in 21 tests on all three arms and
Wasm, refused 38 deliberate changes and verified 110 functions
with 724 approved checks and 562 residual on each target. All 120
independent changes in the three new modules failed, bringing the
combined reader sample to 317 of 320. Testing the final copy with
one byte too little and testing a reference with zero copy space
both mattered. Expansion of resolver sets and mode assignment are
separate from following a document reference.

### Layer selection and unused sets

The directory reader builds a [single packet](dtcg/NOTES.md)
for plain files, Figma collections, Tokens Studio and the resolver
module. Store original spellings separately from normalized axis
and mode names. A three-mode collection starting with Dark and
Light is an axis. The exact two-mode case alone is the scheme.
Errors apply in source order before Figma layers are sorted by
precedence. During unused-set expansion a failed branch discards
its provisional definitions and adds one refusal. The work it
spent remains charged.

The [reader check](dtcg/evidence.json) matched 1,255 vectors in
43 tests on three arms and Wasm. Lean verified 164 functions on
each target with 1,139 approved and 1,076 residual checks. The
suite refused 73 deliberate changes. The independent audit refused
638 of 646. The eight [equivalences](dtcg/mutation-survivors.tsv)
include the first counted field after an exact-size header and
insertion into an empty sorted list. A separate joined import run
passed 73 cases with the stock reader removed. The planner and
Pencil's own calls to the layer methods still use Rust.

### DTCG typed values and tuple resolution

The expanded [reader check](dtcg/evidence.json) covers the reader,
type walk, composite expansion and colour references. Each target
verified 305 functions with 2,110 approvals and 1,806 residuals.
The 115 tests cover 2,247 vectors on all three native arms and
Wasm. The suite refused all 130 targeted changes. The independent
audit refused 1,070 of 1,086 changes with the remaining sixteen
[accounted for](dtcg/mutation-survivors.tsv). The joined import
filter passed 73 tests after the adapter began growing the memo pool
separately from the working buffer. Before the fix, three tests hit
an overflow trap and the run used over 21 GB. The successful run
used about 760 MB. The public planner and Pencil still need their
own joined evidence.
