# Web active port study

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Verification
**Author:** Codex
**Date:** 2026-12-15

## Reader input

The oracle links the original reader module against exact_markdown built from the
pinned sources. Twenty resize transitions check zero fill, preservation, shrinking
and the 16 KiB threshold. K keeps a logical length in caller storage. Rust grows
a thread-local Vec. The input byte loan ends at return. Neither the allocator nor
the final Wasm pointer interface is compared by this experiment. The boundary
mutation accepted 16383 but incorrectly rejected 16384 and failed replay.

The baseline workload alternates optimized Rust prepare and K prepare over
the same sizes, checks retained bytes and reports all paired times and capacity.
Measure resizing only after warming both buffers. Shared host timings cannot
establish a shipping performance win.

## Reader ABI and parser

[observed] The vendored Markdown implementation matches the integrated
markdown directory byte for byte. The group uses the internal piece table
after styling and flattening. It encodes flags, weight, scale bits, length
and text directly. The C bridge owns instance storage and exposes pointers.
K clears regrowth and reports logical lengths. Invalid input has no visible
output. No caller slice survives a call. The Wasm adapter reserves 16 MiB of
word scratch, 128 KiB of output and 16 KiB of input. This is considerably
more committed address space than a small Rust Vec. No allocation parity
claim follows. The original resize-only observation above predates this ABI.

[observed] In [baseline.json](baseline.json) the median of eleven 14,000-call
batches is 367875 ns for optimized shipping Rust, 477500 ns for K and 370666 ns
for the repeated Rust control. The paired K minus Rust median is +108500 ns,
with a distribution-free interval from the second to tenth ordered difference
of -72833 to +168375 ns. The checksum touches the last byte, which is zero on
this sequence. Both implementations have 16384 writable bytes after warming.
No conclusion on integrated timing. Keep shipping Rust.

[inferred] The first optimization trial should size the word loan from actual
block and piece counts. A shared Markdown piece visitor could expose a stable
interface without a syntax change. A private joined table is workable today.
No language change proposed. The lane brief bars reviews, so Astra 6.3, Fable
and Neon remain open. These conclusions are the author's.

## Accounts and replies

[observed] The oracle adds one private test to a scratch copy, leaving
every original body intact. It compiles the account cookie fixture and
records the two states around lowering, including every source factory,
resource decoder and missing and duplicate template hooks. The same
activation can have a raw reply marker before sign-in is declared.
Check the marker even for that case. The original tests exercise the
page fence and malformed manifest paths. A caller supplies the Contract
web_auth and event_streams results, plan rows, quoted resource strings,
access facts and census expressions. K consumes these in order. A plan
delta stores cumulative ends and numeric IDs. Failed drafts are unpublished.
The adapter stores returned rows and converts immutable diagnostics to
the static Rust interface. The binding maps the four exact K literals to static strings after
the runtime selection. No cache or length-based dispatch remains. The lib test and the three assigned binaries passed 4 and
15 cases respectively with the first adapter. This includes the ignored
fixture publisher, offline, with an example origin.

[observed] Joined event functions implement replace_once and hook errors.
The standalone compiler uses the same definitions from events. The base
snapshot owns Base64. A full browser reader module is a new build input
and will change the document bytes. Embedded module equivalence is
behavioral. A malformed activation can leave the Rust caller with some
replacements before refusal. The K writer obeys the web draft protocol
and leaves those changes unpublished. Keep that difference visible.

[inferred] Eleven ordered template edits can repeatedly copy the whole
account script. A single scan of known markers can change behavior if
a quoted value contains a later marker. A trial should separate the five
activation edits from the seven application substitutions, time exact
and short writes, and include a literal marker in the fixture. Keep the
language unchanged until those costs are isolated. No integrated parity
claim. The resize baseline does not measure template processing.

## Build and walk

[observed] WebRequest and WebCompletion cross the native file boundary
by import from types.lsrk. Only scalar and slice values cross the C ABI.
K sequences two directives and either two reference compiler invocations
or one K invocation. Host code resolves OS paths, spawns and returns status.
Reference mode reproduced both directives and the identical 174269-byte
Wasm file. The 219762-byte candidate contains the joined reader and its
dependency closure. The build uses 3 state words, 6 request and 7 reply
u64s and one disposable argument buffer. The larger Wasm artifact is a
size regression. No browser startup or integrated latency parity claim.

[observed] The plan decoder is the unchanged types, entry, reader, layout
and decode set shared with bindings. K marks a range on pop, preserving
root order and avoiding repeated work for shared derives. Operand sets
are sorted during insertion. Reachability expands the initializers of
seed slots too and removes the router last. A tight caller retries with
larger private stack and result loans. A raw instruction costs six u64s.
Two short arrays start at 16 extra code words and 64 output words.
The plan adapter currently marshals every resource at each visit. That
cost and linear scans of visited ranges can dominate a short expression.

[inferred] First measure retaining a per-generation packed graph, then
a range hash table if the remaining scan matters. No syntax change
needed to test either. Explicit completion matching and checked offsets
were straightforward. Multiple outstanding effects would benefit from
a typed owner API, but a new language construct is not justified here.

## Integrated reader measurement rule

Use the complete parse.tsv set, including the 16 KiB document and both
sides of the piece limit. Check every byte before timing. Warm each
module with four passes. Measure eleven alternating pairs of four passes,
including input copies, prepare, parse, size and a last-byte checksum,
plus a repeated Rust control. Report the median paired difference, its
second and tenth ordered samples, binary size and linear memory after
warmup. Both are size-optimized freestanding Wasm modules on the same
Node process. A positive or inconclusive difference retains Rust.
These numbers include the host boundary. Report reserved memory, not
peak resident usage or individual allocation traffic.

## Reader comparison

[observed] The [paired Wasm run](wasm-baseline.json) checks all 91
vectors before timing. The median K minus Rust difference was +454583 ns
per four passes, with ordered bounds -2124125 to +3281375 ns. That interval
does not resolve parity. K used 17170432 bytes of linear memory after
warmup against 1441792 for Rust. The K module measured 219850 bytes and
Rust 174269. The earlier size above came before extracting the forbidden
piece predicate. The unchanged parser's word scratch dominates the K
reservation. These are committed Wasm page counts visible to JavaScript.
They do not measure process RSS.

[inferred] Profile md_init, the style columns and md_flatten together.
A smaller fixed array would need an upper bound for every accepted
16 KiB input. Shrinking it on the observed corpus alone risks turning a
valid parse into a capacity refusal. Retain the current capacity and the
Rust implementation pending that study.

## Handler staging and publication

[observed] Input and output temporaries have different lifetimes. An
identity load does not force a snapshot of a subsequent expression. A
second write to a slot gives the earlier occurrence a suffixed name. K
takes one ID, one fact word and one dependency end per write, plus the
read IDs and guard facts. It publishes one choice word per write and
three decisions for guard, trap and snapshot staging. The adapter
retains the actual lowered expression and stage objects. Reusing the
same serializer for callbacks avoids a second ordering rule in the
host. A missing optional callback still contributes a body end.

[inferred] The nested read check and later-write lookup are quadratic
in many small writes. Benchmark a versioned slot map before changing
the representation. The principal ergonomic cost was the repeated
translation between Rust trees and flat K facts. An immutable expression
handle table would make a better experiment than a language change.
Pending that provider, retain the Rust object owner. No language change
or sub-RFC is proposed for this section.

The account microbenchmark compiles the original private account_script
and replace_once functions verbatim with rustc -O. It first compares
every output byte, then alternates eleven pairs of 1000 calls with a
repeat Rust control. The K writer borrows two 16 KiB buffers across the
batch. Rust allocates and drops its actual String results. The timings
include Rust allocation and the generated K ABI. They exclude the Rust
adapter's growing buffer retries. Report Rust final capacity separately
from K reserved capacity. Neither measures peak temporary allocation.

## Verification limits

[observed] Each target verifies the publication unit with 1117 Lean
approvals and 341 residual checks. The reader has 1349 approvals and
1897 residual checks. Residual checks stay enabled. The seven-group join
uses the lead's assembler, including its handling of identical vendor
definitions. Its static check covers 149 source files. The resulting
unit does not supply an end-to-end page owner.

[observed] The three-arm publication run has 35 account and stream
answers, three action walks, four build payloads and 28 private tests.
The reader has 20 resize cases, 91 parse cases and an edge test. Its
optimized native comparison agreed on all one million generated inputs,
including 550073 accepted and 449927 refused. The generator favors short
fragments. It does not enumerate the maximum-size language. Node ran the
91 parser vectors and 83 publication calls on 42 vectors. One-byte-short
writes are checked separately in publication.mjs. No browser parity
claim follows from running Wasm under Node.

[observed] Twenty-one manually selected faults failed a named test.
The separate [sample](sweep.tsv) ran kmutate with seed 1 and at most
eight faults on every owned production K file. Its final 104 changed
programs failed. Templates had no eligible mutations. Their three byte
strings are checked against the original JavaScript sources. During
development the suite accepted changes to stream names, request edits,
completion widths, page selection, event admission and router reads.
The added tests cover those particular misses. The sampled run is not
exhaustive. A changed template with correct anchors still needs browser
coverage for behavioral guarantees.

[observed] A failed focused adapter compile called len on plan::Timers.
The [compiler output](oracle/timer-adapter-failure.json) records both
failed targets. The forwarding code now counts selected timers through
the iterator. This change leaves K unchanged.

[inferred] Prefer short, independent fact queries in one generation and
a typed, reusable workspace for publication. Holding a read slice across
its next write raised the ownership check. Inlining the bounded loan made
its end unambiguous. Splitting the code-walk loop into visited and extend
helpers made its invariant tractable. The compiler also needed an explicit
return type and separate edit annotations. No proposed language change.
Astra 6.3, Fable and Neon did not review any section. The lane brief
prohibits outside review.

## Account script results

[observed] The [first run](publication-first.json) and
[repeat](publication-baseline.json) agree on the direction of each
difference. Times below are nanoseconds per 1000 calls. Bounds are the
second and tenth ordered paired differences from eleven alternating
pairs. They describe the local run on a shared host. The Rust control
is a second run of the same optimized reference in each pair.

| Script | Run | Rust median | K median | Rust control | Median K minus Rust | Bounds |
|---|---|---:|---:|---:|---:|---|
| Plain | First | 249167 | 186041 | 238708 | -63126 | -128916 to -19416 |
| Plain | Repeat | 238125 | 167958 | 239125 | -78875 | -103125 to -63000 |
| Paginated | First | 5003958 | 146725208 | 4995292 | +135613375 | +100816458 to +167450959 |
| Paginated | Repeat | 5042291 | 133602292 | 5001459 | +122251916 | +109855793 to +143928209 |

K reserves 32768 bytes across its two buffers. The Rust result capacities
were 13155 and 16312 bytes. The paginated Rust path also uses transient
strings. This experiment does not measure their peak. The plain path
benefits from reuse. The paginated K path still scans, verifies unique
markers and copies successive drafts. Profile the searches and byte copies
in the complete publisher before proposing an optimization. Keep Rust.

## Update 6 ownership experiment

[observed] The ABI now accepts an owner with an imported numeric record.
The page index sorts by table, site and field. Each handler points to
adjacent write and read ranges. Replacing a handler changes the ranges
used for the next projection, so the page drops obsolete writes and
unreachable initializers. Projection failure invalidates the view.
Mutable state stays in the instance. Rust retains the expression graph,
derivation guards and helper effects. Earlier dependency bytes and
lowered objects remain allocated until page destruction. Insertion into
the middle shifts the following rows.

[observed] The reply instance keeps sorted 64-bit site and input keys
and typed stream records. Cloning lends a snapshot to a new owner.
Action names resolve in event, open, end order. The validation pass uses
checked slice lengths before publishing any stream. An invalid callback
leaves the previous row visible. A missing optional callback consumes
a body end without issuing an action. Rust still calls the Contract
source map and drives the census action renderer with a mutable turn
scope. The public live scalar is the K decision projected into the
publisher's Rust plan.

[observed] The Rust comparison compiles the same private test twice.
The reference invocation appends the test to the original scratch module
and keeps all original implementations. The linked invocation uses the
K adapter. It compares 48 generated plans with two passes over each
page, including reverse traversal, replacement, input literals, multiple
writes and cold settings. The reply comparison uses 48 manifest variants
and one million generated site selections, lookups and patch results.
Cloning is exercised by the manifest cases. The separate bytecode check
compares instruction locations, opcodes, operands, raw float bits, failure
and exhaustion to exact_plan::bytecode::instructions. Inputs are short
and seeded. This does not prove exhaustive coverage of the whole plan
grammar.

[observed] The test build instruments disposable generated Rust bindings
after the native status check. Checked-in call counts are independent of
the output comparison. On a static page and empty replies, four injected
early returns preserve the answer while deleting a required native call.
The negative controls require all four changes in the trace. They do not
establish call coverage for every possible plan. Originally, six sampled
changes survived in allocation failure, view validity, stream serialization,
callback lengths and missing fetch handling. A one-byte arena exercises
allocation refusal without imposing a capacity on publication. New
malformed inputs and an explicit check of the stream writer result cover
the remaining misses.

### Performance questions

[observed] The index microbenchmark alternates eleven batches of
optimized Rust and release K. Each side constructs keys in the same
permuted order and publishes the same ordered vector. Eight sizes
compare complete vectors before timing. The Rust model isolates BTreeMap
and BTreeSet operations. Both sides omit lowered expression
evaluation. Rust builds input vectors and owned strings while K copies
slices into the session. K pays the generated call cost per operation
and serializes a temporary view. Separate processes record maximum RSS,
which includes the loader and allocator. These differences prevent a
claim about shipping performance. The paired interval is the second
through tenth ordered K-minus-Rust differences, an exact sign-based
98.8 percent interval for a continuous median under independent sampling.
The shared machine and back-to-back batches can violate independence.

[inferred] In a separate integrated pass, sample shifted rows, repeated
key writes, bytes retained after replacement and projection traffic.
Try a bulk append and sort once per view or an open-addressed index
with one ordered output pass. Preserve last-write precedence, deterministic
order, stale-view rejection and the short-buffer retry. Compare complete
publication against equivalent optimized and shipping Rust, including
lowering, helper collection, census effects, wall time and peak RSS.
No adoption until the integrated results and each primary workload
show at least parity with uncertainty accounted for.

### Language questions

[inferred] Prefer the existing checked handle exchange where the
provider can return a value and a list of effects. The remaining
foreign operations and compiler diagnostics are recorded with minimal
reproducers in the lane's BLOCKERS.md. The closed K operation syntax
cannot represent an arbitrary retained host callback. A shared native
K expression provider may resolve the remaining dependency without a
language change. No change to the ownership guarantees is proposed.

### Page index results

[observed] [Samples and memory](store-baseline.json) for each page
size use batch times in nanoseconds.

| Keys | Pages per batch | Rust median | K median | Median paired difference | Bounds |
|---:|---:|---:|---:|---:|---|
| 8 | 500 | 495875 | 634750 | +161250 | +48124 to +436083 |
| 256 | 40 | 1626125 | 8508208 | +6935001 | +6096292 to +8132458 |
| 1024 | 3 | 764750 | 6821125 | +6056375 | +5436167 to +6367958 |

At 2048 keys the isolated process used 3653632 peak resident bytes in
Rust and 3719168 in K. Each measured page size favors Rust. No integrated
performance win or adoption recommendation follows from the account
or reader results.

## Scope of the linked runs

Commit 9f0c0277a records the unchanged Update 6 check. The later full
run uses the revised owners and adapter, with a fresh oracle and an
isolated publication directory. The selected publisher that is ignored
by default ran in the focused command with an example origin. The Cargo
suites run offline with a network fence. The reference failures come
from the lead's separate stock Rust runs. Test and panic site agreement
is weaker than comparing all diagnostic bytes and cannot confer rung 3.

## Full-suite discrepancy

[observed] The revised adapter's full run rejected head+design-mode for
TextColor in the mechanism matrix. The unchanged and stock full runs did
not report this failure. See [the original failures](integration.json)
and [follow-up observations](oracle/matrix-reruns.json). The isolated
case passed on each adapter. Running all ten tests in the revised
binary with either one or two threads also refused dynamic-property
with design-mode. Stock Rust and the earlier adapter passed all ten.

For a smaller comparison I took the original mechanism_matrix.rs prefix
before its first test, appended [the probe](oracle/design-probe.rs) and
ran that separate test in both scratch trees. Both accepted 384 cases.
A disposable diagnostic in the revised scratch tree would have repeated
the style read against the original plan, a clone and then the original
on BadColor. That build passed and the diagnostic never fired. This
does not isolate the cause. No test or provider change was retained.
The difference blocks adoption.

## Update 7 audit follow-up

The standalone reader and publication use the same committed inputs with
and without a Rust source tree. The joint check stages the public provider
implementations separately. The standalone join now checks a digest of
the exact selected bytes. A marker change can no longer change a sliced
function silently.

The failure transcript revealed a difference the audit did not exercise.
On the second missing edit Rust has already replaced the credentials text.
Returning an error and discarding the whole activation lost those bytes.
K now records the last successful length before attempting each edit.
On an error the adapter publishes exactly that prefix. The same transcript
covers missing auth, all five edits, both row hooks and the turn anchor.
A fresh table of at most 16 string ends is now enough to lower accounts.
K resolves the resulting strings against one original string at a time
and remaps new rows before append. The adapter lends only a prefix of
a long original and passes the original length with it. A length over
u32 cannot equal a candidate in the draft. The draft itself, activation
and single input or output fields still have the u32 ABI ceiling. Growth
saturates at that ceiling. The checks do not allocate a 4 GiB string.

For F5, the initial Markdown scratch estimate understates the total.
At 15,000 newline bytes, md_init needs 1,009,096 words. The reader
returned a different result from Rust with a 1,048,576-word local array
on all three arms. md_flatten also reserves 11 times the input byte
count plus three times the block count plus one, all in words, before
text storage. The reduced allocation was discarded. The 12,000-line
K case fits the local test array. The maximum-length native run uses
the same 4,194,304-word loan as the Wasm shim. A useful follow-up
would size piece storage by output actually produced and measure a
smaller growable Wasm memory across many concurrent reader instances.

Both reproducers still fail under Update 7. A retained callable field
fails the parser and an exported callable argument gives LSR0105.
A private K function parameter cannot retain Rust's lowered expressions
or run Census::action_expression against mutable host state. The page
index and stream records stay in the two K owners. Both remaining
partial rows depend on the provider interfaces in [NOTES.md](NOTES.md).

### F6 and reuse of the stock theme table

The [stock failure in pages](../pages/oracle/failures/stock-web.txt)
names the same head+design-mode pair and TextColor as the first active
failure. The [stock rerun](../pages/oracle/stock-matrix-repeat.txt)
passed. For this group [an additional comparison](oracle/matrix-update7.json)
passed the complete mechanism target on both sides. In that comparison
the stock run failed the source shadow edit, which passed when linked.

[The dependency test](oracle/active_theme_probe.rs) calls the stock
PlanBuilder and bridge. It builds a valid plan for each name and
alternates clones, dropping each before taking the next. The first run
found 4,997 incorrect lookups. The committed version reverses the order
after 5,000, checks that the previously cached plan had the same identity
on every stale hit, and asserts structural equality with each fresh
clone. In [the recorded run](oracle/theme-reuse.json), 4,995 of 10,000
lookups returned the other name's table. That gave 2,493 incorrect
matrix.mode lookups and 2,502 incorrect matrix.ink lookups. Every one
produced Style(BadColor { style: TextColor }) when the correct name was
passed to set_plan_style. All 4,995 succeeded on an equal plan cloned
while the original allocation was still live. No K, adapter or web
publisher body runs in this probe.

In plan/kernel-helpers/src/bridge.rs, plan_at keys the cache with the
theme buffer address, row count and string pool identity. Released
buffers can be reused. The tuple alone cannot distinguish generations.
The provider should tie the cache lifetime to the plan or include a
non-reused generation. That change belongs to the plan helpers, outside
this group's ownership. This reproduces the failure mechanism in the
stock dependency. The specific old full-run processes did not record
their keys, so the probe cannot attribute every earlier failure.
The normal comparison still rejects an additional failing matrix.

To reproduce, place oracle/active_theme_probe.rs in web/tests of a
disposable unmodified workspace at the Rust pin. Run
`cargo test --offline --locked -p exact-static-web --test active_theme_probe -- --nocapture`.
The final equality checks zero incorrect answers. It failed with exit
101 here. Counts depend on the allocator. The probe is separate from
the four assigned test files and from the two unmodified full suites.

### Update 7 first comparison

These samples come from the first complete Update 7 run. The current
comparison appears in [the report](REPORT.md). Each row gives milliseconds per batch.
The difference is the median paired K time minus Rust time. Bounds
are the second and tenth ordered differences in eleven pairs.

| Workload | Rust | K | Paired difference | Bounds |
|---|---:|---:|---:|---:|
| 14,000 reader resizes | 0.318 | 0.367 | +0.046 | +0.008 to +0.078 |
| Wasm prepare, parse, size on four passes over 95 inputs | 11.719 | 10.333 | −1.447 | −2.415 to −0.038 |
| 1,000 plain account scripts | 0.256 | 0.186 | −0.085 | −0.163 to −0.034 |
| 1,000 paginated scripts | 4.908 | 112.905 | +106.845 | +100.151 to +112.534 |
| Page index, 500 batches of 8 keys | 0.449 | 0.595 | +0.144 | +0.078 to +0.148 |
| Page index, 40 batches of 256 keys | 1.054 | 5.852 | +4.879 | +4.770 to +6.426 |
| Page index, 3 batches of 1,024 keys | 0.435 | 4.899 | +4.532 | +4.443 to +5.879 |

Raw samples are in [native reader](oracle/first-check/baseline.json), [Wasm reader](oracle/first-check/wasm-baseline.json),
[account](oracle/first-check/publication-baseline.json) and [index](oracle/first-check/store-baseline.json).
Initial Wasm memory was 1,114,112 Rust and 17,170,432 K bytes.
After the batch Rust used 1,441,792 bytes and K was unchanged.
The shipped reader comparison used 174,269 bytes of module code in
Rust and 219,846 bytes in K before base64. Isolated peak RSS at 2,048
keys was 3,555,328 Rust and 3,342,336 K bytes. The equivalent index
microbenchmark omits lowering and script execution. The two favorable
results need reproduction under a quieter load. They do not establish
parity on the other workloads or the integrated publisher. Profile the
full publication before changing the index or script storage.

### First full comparison and paint failure

The [first full check](oracle/first-check/evidence.json) exited 1.
Stock web passed 1,038, failed 46 and ignored 250. Linked web passed
1,037, failed 47 and ignored 250. Both dependent runs passed 85,
failed six and ignored 21. The 52 shared failures had the same panic
locations. The previous matrix failure did not recur. In the linked
library, seeded_short_preparation_drops_an_actual_reader_set reached
web/tests/paint_edits/corpus.rs line 710 and got an error about
node-style records where the test expected Ok(true). See the
[output](oracle/first-check/integration.json) and
[comparison](oracle/first-check/controls.json).

The first comparison also reported an inventory difference. A subprocess
printed its size and visits between the test name and the status. The
revised parser counts the outer test listing by target and name, checks
the ignored flag and requires the total to match Cargo's summary. It
also handles a nested copy of the dimensions test. Replaying the logs
retained the paint failure. The [parser tests](oracle/compare_test.py)
exercise interleaved output and a changed test name.

On direct replay [the single case](oracle/first-check/paint-case.json)
passed 50 times on each side. The stock binary used for isolation also
contained four filtered oracle tests. Three more [paired library runs](oracle/first-check/paired-lib.json)
used identical original test inventories. Every run passed 455, failed
zero and ignored 117. These replays cannot invalidate the original failure.

A [second stock probe](oracle/active_paint_probe.rs) alternates the
two colors from that test, #225588 and #a33528, under its single name
paint.corpus-probe. It compares the returned StyleProps with both
references. On 4,999 of 10,000 lookups Rust returned the other color.
Each wrong plan reused the previous identity tuple and exposed the other
value through theme_table. All 4,999 structurally equal fresh clones
returned the expected style. The [recorded run](oracle/paint-reuse.json)
includes the failed zero-error assertion. To repeat it, follow the
theme probe steps with active_paint_probe as the test and file stem.
This isolates a wrong-color path in the stock dependency. The Cargo
failure did not capture plan identities, so its cause remains open.

### Second full comparison

Stock and linked results matched for all 46 web failures and all six
dependent failures. Both the matrix and paint cases passed. The
[second run](oracle/second-check/evidence.json) still exited 1. In
the stock caltrain-home test, a fixture build wrote "   Compiling"
before "test drawing_regressions::loop_drawer_uses_the_element_type_at_each_checked_list_maximum ... ok"
on the same line. The second parser missed this one test marker in the
1,334 web entries. Both aggregate counts remained correct. The final
parser recognizes the marker after progress output, still compares
the full target, name and ignored status, and still requires an exact
match to the number of reported results. Replaying the original logs
matched 1,334 entries in web and 112 in the dependent. A renamed test
behind that same prefix still fails the guard.

[The second native](oracle/second-check/baseline.json) and
[Wasm](oracle/second-check/wasm-baseline.json) reader intervals both
included zero. For 1,000 [paginated scripts](oracle/second-check/publication-baseline.json)
the median times were 5.093 ms in Rust and 124.275 ms in K. The
paired gap was +119.318 ms with bounds +105.944 to +138.614 ms.
The [index](oracle/second-check/store-baseline.json) at 256 keys took
1.350 ms in Rust and 7.668 ms in K for 40 batches. Isolated peak RSS
at 2,048 keys was 3,555,328 Rust and 3,850,240 K bytes. The Wasm memory
cost and module sizes were unchanged.

### Third full comparison

The final parser [accepted the second run's logs](oracle/second-check/replay.json).
A third [clean export](evidence.json) then exited 1 on an actual
difference. The [comparison](controls.json) found no inventory error.
The dependent results matched. In web, the same 46 failures remained
and each side had one additional failure. Stock Rust lost one publication
to [BadColor](oracle/stock-matrix-update7.txt). The linked matrix
passed. The linked library alone failed the unbound theme test from
paint_edits/proof_plans.rs at line 94. After the red case succeeded,
the test expected two changed styles on the next token and saw zero.
[Isolated runs](oracle/unbound-case.json) passed 50 times on each side.
These runs did not capture the cache identity at failure. The stock
defect therefore remains a candidate explanation. Keep the discrepancy
open and the gate red. Both 384-publication probes passed. The original
failures and actual commands remain in [the Cargo output](integration.json).

The [final samples](REPORT.md) again favor Rust for pagination and
the larger page indexes. They favor K for plain scripts and Wasm in
this run. The resize and smallest index intervals include zero. None
of these isolates establishes whole-publisher parity. After the merge
of 9103dc16d5 the [combined join](oracle/merged.json) grew from 166
to 169 files. All seven staged unit hashes still match the third run.
