# Region case study

## Division

The lead's numeric settlement path runs with a fresh K arena for one
18-turn trace. The input is the last original component in expressions.rs.
Rust compiles, encodes, decodes and admits it. The harness records both
roots, both write locations and the derived value or the refused derive id
after each action. The linked reader supplies a separate text column.
The portable replay makes no text claim. A probe that accidentally reused
a pre-retry expectation failed with status 4 on all three arms. It exposed
the difference between a refusal at divisor 2 and one at divisor 4.
The final check derives each observation from the live Rust session.

The trace uses the lead's published session join. The replay takes the
reachable K declarations in that order. It releases the arena at function
return. The comparison checks refusal, storage, last writes and retry.
The first timing workload applied the provider's retained-number rule
to the same bit patterns in both languages. Record nine alternating pairs
after one warmup. Compare every output word. Keep the raw durations and
input plus destination bytes. This isolates the value rule from graph work.

## Retained numbers

For the second slice, ce_held_bits comes unchanged from the evaluator in
the lead's vendor tree. It receives u64 payloads before any conversion to
a K float. Rust calls the real exact_core_eval::held_bits. The 256 values
include both signs of zero, subnormal and normal edges, infinity, signaling
and quiet NaNs and 232 deterministic draws. A changed infinity boundary
and a dropped sign bit each failed under laser test. The checks compare
canonical, retained payloads exactly. The trap observer compares a newly
computed arithmetic NaN by class until the test asks for retention.

Each timed pair visits 8,388,608 words over 128 repetitions. Each side
uses two borrowed arrays of 65,536 eight-byte words, or 1,048,576 bytes.
The benchmark shares the input and keeps both output arrays to check
all results. The three arrays total 1,572,864 bytes, excluding allocator,
stack and process costs. K adds no heap storage in the loop. The host
calls K once per batch. Rust inlines its scalar helper. A shared machine
makes wall times highly variable. No replacement or speed claim follows.

## Native replay

The stock and linked shadow runs each captured 73 cases. Both copies
keep the original assertions active. A separate Cargo run uses original
files with byte checks on all seven paths. The observer expands the
fixture through its test and records 287 runs, including 44 refused
mounts. It saw 477 calls with source text, 934 plan snapshots, 163
admission replies, 669,245 evaluator calls, 2,275 equality observations
and 2,285 boolean observations. Repeated plans can differ after a test
edits a table. Keep those repetitions and their order. For the repeated
binary tree the observer records depth and leaf instead of expanding
millions of equal values. The arithmetic comparison follows traps.rs
for NaNs. The distinct retention tests compare u64 bits.

Keep the observations gzip-compressed. Each case starts with @case.
Each @steps row records the first lowering for a byte string. Check
every repeated lowering for equality while harvesting. The 282 bodies
yielded 2,275 instructions, at most 67 in one body. The portable K
replay calls the provider's ce_lower with the actual bytes and checks
each count, pc and operand. Native tests cover substituted handlers
and verify the fault position after execution. A step comparison alone
cannot prove the selected handler or its behavior.

## Joining providers

The evaluator's module order, extra route sources and oracle facade
come from the core-eval and core-route ports. See vendor/eval. All
other K providers come from the lead's pinned snapshots and the
session, index, native and catalogue groups. This test group adds no
production fragment, replacement for libm or private base implementation.
The linked run compiles these providers in scratch, with separate
native symbol prefixes for the evaluator and redirects. The first
join warned about duplicate definitions of ce_roster and base_scalar.
Matching variant names did not make the evaluator's local ValueError
the same Rust type. Re-exporting the original enum fixed E0308.

An observed copy initially shadowed the assert macro in a private
child module. Its compile-time assertion then tried to print, causing
E0015. The observer now renames only the macros used in tests.rs.
A Cargo trial with a different package selection recompiled the graph.
Resolve dependency paths and executables from the same two-package
invocation throughout the debug runs.

The standalone evaluator adapter read routes on entry to every body.
That read marks a row key as dependent on outside state. A key reading
only its item consequently failed at delivered.rs:262. The test join
now requests route data from inside the K call branch, after checking
the operand stack. The adapter supplies the loan and retries the pure
interval through the evaluator's existing rebase mechanism. A single
padding byte distinguishes absent routes from an unanswered request.
This changes only the disposable join. See oracle/adapter/providers.py.

## Initial mutation sample

The initial kmutate run accepted removal of the last-write comparison.
Every expected pc was correct, so a checker with that branch removed
still passed. The generator now corrupts one expected field at a time
and requires the specific mismatch code. This exercises status, answer,
root value, pc, number bits, length and lowered operands. The unchanged
nan trial first failed to locate its provider outside the copied oracle.
The runner now accepts the provider root separately. With seed 1 and
a maximum of four per test fragment, all 12 sampled mutations failed
and none timed out. The audit below supersedes the division and lowering sample.
The gate also changes the actual K implementations in scratch and tests
the linked adapter with individual returns bypassed.

The 280 family runs cover 224 programs and 56 further plans changed
by another_kind before boot. The test counts 104 kept, 120 non-finite
refusals and 56 type refusals. There are also six key precedence cases
and a single initializer refusal. The observer saves both compile and
pre-boot plans so the type edits are visible.

## Standalone build

With RUST_TREE unset, check.sh build verified and ran 24 tests on all
three arms and wasm32. They comprise twelve division, two retained-number
and ten lowering tests. Eight seeded provider edits failed. Both
native verification and wasm32 builds reported the same Lean totals.

| Graph | Approved | Residual |
|---|---:|---:|
| Division | 300 | 403 |
| Retained bits | 14 | 5 |
| Lowering | 90 | 49 |
| Native evaluator | 2491 | 1556 |
| Native redirects | 2217 | 338 |
| Native mounted regions | 71 | 25 |
| Native catalogue with selection | 721 | 380 |

The four native owner builds use Lean but print no site counts. Do
not sum graphs as unique sites. Provider code occurs in more than one.

## Initial integration

[The initial run](trial.json) passed the 73 assigned cases in both
trees. The five direct bypass controls each caused the expected failure.
Stock plan passed 457 cases and failed the census. Stock cost passed
35 and ignored 17. The initial linked trial passed 437 plan tests and
failed 21 including the census. Cost passed 34, failed one and ignored
17. Both doc targets reported E0463 during a second build using the
same linked target. The full gate uses separate targets for its two
trees and waits for Cargo before requesting the artifacts again.

The first one-row measurement with logging enabled was 156096 bytes.
Repeating that exact test binary without logging gave 155184, over the
155000 limit. The original measured 149552. Limit tracing to assigned
test names, preserve the failing test and compare the next full run.

All 34 files under vendor/eval matched the core-eval snapshot at the
integration head, including the extra EOF blank lines in its nested
location codec and model. The ordinary diff check therefore flags just
these two legacy lines. Leave the vendor byte-identical.

## Timing and memory limits

For retained bits the first nine-pair series had median times of
2,201,042 ns in Rust and 11,135,583 ns in K. The check.sh bench run
measured 2,402,458 and 1,231,791 ns respectively. The direction reversed
on this loaded host. See the raw pairs, not just the medians. The
first-revision test measures live allocations at presentation. The
list work tests instead count allocations during particular edits.
The evaluator's test bridge allocates 36,864 bytes across its seven
initial scratch vectors per execution before growth, value handles
or plan bytes. One such allocation set exceeds the entire 32,768
byte one-cell allowance. A reusable provider workspace and value
loans across the evaluator boundary need work by the provider owners.
This does not explain the retained-memory delta after execution.

## Pre-audit gate

The on-demand route loan and scoped logging reduced the linked unit
failures from 20 to four. The row-key and delivered-list cases that
reported a read beyond the item passed. Both doc targets passed when
the linked build kept its target through rustdoc. The original test
files had the same hashes in both trees. The 73 original cases passed
and the second-pass observations matched byte for byte. All five
native return bypasses failed the intended tests. See evidence.json
for the exact cases and successful K calls. The only case without a
runtime return checks the ROLES constant emitted by the catalogue.

The stock and linked candidates agree byte for byte, including the
83-app header that differs from the pinned ledger. The final gate
raised `ValueError: linked Cargo results or census differ from the original`
because the result sets differ. `same_census` is true. BLOCKERS.md gives
the remaining four plan and one dependent allocation diagnostics.
Without return tracing all four linked plan failures reproduced,
including the difference in allocation counts for a conditional row.
Changing the label from 8 to 2048 bytes increased the measured work
by 16296 bytes across eight rows, above the allowed increase of 512.

The first three repository checks ran out of the 60-second budget.
Their output included `spawnSync python3 ETIMEDOUT` and
`Gate exceeded its 60-second budget.` All four component commands
passed individually. A subsequent unchanged npm run check passed
in 27.65 seconds with 22/22 cap tests, issue format and 2305 references
in 337 LLP documents checked with no errors or unchecked references.

## Audit

The update 7 executable and K_PIN agreed on 3214567e. The Rust version
matched the reference's rust-toolchain.toml. SILENT-FINDINGS lists
seven false alarms for core-plan and zero real, unchecked or void
cases. These three checker fragments have no f32 arithmetic.
The base inventory file was absent. Comparing files directly showed
that all 26 shared base K files in use match the latest published
snapshot, 007. Each check now discovers the latest number and records
the file digests.

The first archive reproduced the pre-audit results with unchanged
observation hashes. The earlier check rewrote its proof. The revised
runner writes to Cargo scratch when a proof already exists. It checks
the test files against physical newline counts and byte hashes. Only
this group has coverage rows for these seven paths. The Cargo gate
compares the named outcomes, including ignored tests, and the census
bytes. It rejects incomplete runs and any difference in outcome.
A failure shared with stock remains in the report.

### Boundary cases

The K replay now refuses malformed instructions, invalid roster ids,
unsupported calls, overflowing send operands, backward jumps and
misaligned jump targets. Short capacity tests distinguish a missing
operand from insufficient workspace. A later decode error takes
precedence over an earlier invalid jump. The largest fitted step array
takes 256 pc and operand pairs. The native stress driver checks Rust's
answer for 256 and 257 instructions and verifies the K workspace
response separately. The K provider exposes a retry status for short
scratch. Rust's public lower function has a growable result.

The division replay adds invalid initial bits, the last u32 derive
identifier and its successor, a store outside the arena and a store
inside it without a declaration. Check refusal before publication and
both roots' values and write positions. Negative vectors change just
one expected field. These probes supplement the original turns.
No guard was deleted. The evaluator's scratch facade caps doubling
at the ABI bound. A request beyond the full representable allocation
is outside this group's verified domain. This is not evidence of
multi-gigabyte value streaming.

### Faults

The checker mutations use the same module joins and the committed
vectors. The new runner builds a wasm32 module per fault and executes
all generated K tests in Node. The first expanded sweep accepted a
511-word steps array and skipped comparisons on the second root. It
also accepted missing derive input and extra declared writes. The
boundary vectors above made those changes observable. The generator's
first draft named a local out, which failed with LSR0002. Renaming
that binding to lowered fixed the syntax.

The new sweeps refused 78 of 79 division mutations and 41 of 42
lowering mutations. The two survivors add unused capacity. See
mutation-survivors.tsv. The NaN suite and its vectors were unchanged.
Its joined source was checked against the original compiler run and
the original sample of four rejections was kept. No timeout occurred.
See oracle/mutations.tsv for individual outcomes and mutation-evidence.json
for the source, vector, vendor and compiler identities. No provider
implementation is assigned to this test group.

The audit benchmark used the same nine-pair workload. The median was
994041 ns for Rust and 780792 ns for K before merging the new session.
On the new join the medians were 2234167 and 2255500 ns. The
ordering changed between runs. No speed claim follows.

### Integration merge and runtime checks

The earlier archive at 11c1dbb8 passed the 73 cases in both trees and
the two observer streams matched. The bindings logged 2,197 distinct
test and entry pairs across 72 tests. Only the ROLES constant check
had no runtime call. The first 92 early returns all failed their
chosen Rust test. The first trace probe allocated on an unrelated
component test. It reported 5984 allocations for a dormant fill and
5970 without it. Running that same binary without CP_CASE_TRACE
passed this test. Four other allocation failures remained. Reading
the environment variable copied the list of selected names. The
corrected probe first compares the borrowed thread name with a
static list from the case inventory. An intermediate build placed
the filter outside ffi and failed with E0425. The filter now lives
in the generated ffi and host modules in scratch.

After the merge at aa4e82d684, the inventory under vendor and
region_cases/vendor gained eleven files and three existing files
changed. Reconstructing the full joined K from the merged checkout
gave identical hashes for all three test programs. The source and
vector digests matched as well. The original sweep counts retain
their compiler and input identities. The new standalone build used
the merged session source.

The new run covers the generated bindings used by the assigned tests,
excluding lifecycle functions and status conversion. A successful
call emits its entry name once per test thread. The 92 recorded
entry and test pairs must recur. Each newly observed entry also
gets a control in a fresh process. Five controls inject a default
result. The others return a binding error before K. A separate
check removes just one receipt from a successful trace to test
the case where the answer still matches. This latter check is
synthetic. It cannot detect an adapter that calls K and discards
the answer in favor of an equal Rust computation. No production
function is credited for reaching a binding.

The wire stress driver compared a million generated inputs to each
of the three operations with every first byte represented. Checks
include the reader position and operands, lowering count, pcs and
operands, and linked text including public errors. Rust accepted
197137 lowerings. The K refusal totals were 492057 malformed
instructions, 47279 invalid roster ids, 1938 unsupported calls,
93747 invalid sends, 56330 backward jumps and 111512 invalid
targets. The last word of a 512-word buffer fits the 256th pair.
The 257th instruction requests more workspace at pc 256.

### Ledger

The seven paths appear exactly once in 762 coverage ledgers under
examples/exact3 at the merge. The unchanged parent ledger script
accepted this group and the index in an isolated directory using
the shared inventory and assignments. The all-group invocation
stopped at clocks/coverage.csv. Its reference to session/live_store.lsrk
resolves as clocks/session/live_store.lsrk. This group's rows use
only local K paths. There is no change to another writer's ledger.

### Merged checkout

The archive of 8f58d8e7ba reached seven more session entries for the
before step, hook commit and mode, state borrow and layout, and view
copy and step. There were 2,289 distinct case and entry pairs across
99 entries. Use the same selected case for each new entry in the
committed witness table. The first 92 remain required.

The component test now passes in the full run. Without CP_CASE_TRACE
and CP_CASE_SKIP the four remaining unit failures reproduced in the
same linked binary. Work counters and both tab allocation pairs
matched the full run. The dependent held 155184 bytes for one row
and 81683268 for 10,000 rows. Stock held 149552 and 81677636. Both
add 8153 bytes per row. Stock and linked census candidates both start
with 83 apps and match byte for byte. The expected ledger has 81.
The repository check completed in 30.72 seconds with 22 cap tests,
seven budget categories, issue formatting and 2371 references in
337 LLP documents. The full core-plan gate remains blocked by
the allocation differences detailed in BLOCKERS.md.

All 73 assigned tests passed and the observer streams matched exactly.
All 99 early returns produced exit 101 for the selected original test.
All 99 successful traces failed validation with the selected receipt
removed. After freezing the seven new witnesses, the final table
matched every command and receipt in evidence.json. Validation against
that table also rejected each individual deletion. The pre-run and
post-run archive manifests were identical for 68,812 paths.

## Independent audit response

The following measurements supersede the earlier joins above.
[The response](AUDIT-RESPONSE.md) maps all five findings and the
large-output limit to code and tests. On 31a620780c the old join
failed LSR0105 at 1602. Keeping internal blank lines preserved
ce_dec_inverse. The unmodified Rust oracle still yields 18 actions,
256 retained-bit inputs and 282 distinct lowered bodies.

### Guard coverage and faults

The candidate finiteness refusal is reachable after a host writes
infinity directly. Retrying with max finite succeeds. The first
sweep over the new test exposed assertions whose deletion was
invisible. Feed all twelve observations to the checker as data and
change each expected field separately. This made all 40 sampled
division faults fail. An earlier search probe accepted failure to
reset the lower bound after the first jump. Using a second jump to
an earlier valid byte exposed that stale search state.

The final changed sweeps with two jobs and 40 faults each refused
118 of 120. The unpaired step word and comparison after equality
have equivalence arguments in mutation-survivors.tsv. NaN retains
its four original rejections. Each wasm run uses the same joined K
and committed answers as the corresponding portable test. The
recorded Node-first sweeps passed on the unchanged copies. The
linked check also exercises 12 specific provider mutations.

### Rebuilt evidence

| Graph | Approved | Residual |
|---|---:|---:|
| Division and pending | 644 | 836 |
| Retention | 14 | 5 |
| Paged jump lookup | 51 | 21 |
| Lowering | 92 | 51 |
| Native evaluator including paging | 2550 | 1593 |
| Native redirects | 2569 | 457 |
| Native mounted regions | 71 | 25 |
| Native catalogue with selection | 721 | 380 |

The first four graphs have these counts on both native and wasm32.
The four owner libraries build with Lean and publish no numeric
totals. All 39 portable tests passed in the archive with RUST_TREE
unset. The nine alternating retained-bit pairs measured medians
of 1522500 ns for Rust and 1164709 ns for K with 1048576 bytes
of input and output per arm. Run order and load still matter.

The paged path holds three u64 words per instruction before the
caller assembles its output. Each K loan spans up to 4096 steps.
K requests global PCs one at a time only for unresolved jumps.
All syntax, roster and range failures precede relocation. Linked
source and public errors preserve wide offsets. The synthetic high
base does not measure peak memory at 2^31 instructions. Pages
remove the two-word slice limit and still require host memory
proportional to the result.

The parent ledger accepts all 115 paths. Each group test path
appeared exactly once across 775 coverage ledgers. Base 007
matched all 26 files. The new route prefix uses unchanged location
sources. Its input.lsrk includes the extra EOF line flagged by
git diff --check. It remains byte-identical to 4eb6bba6cd.


### Native controls after the merge

At c8db06e090 the observers agreed but the previous witness table
correctly failed the gate. The merged session overlay removed three
calls and added sixteen. The 33 original witness tests and source
edits account for those changes. The first attempt at changing the
send response after the call wrote a zero status where success
already returned zero. The message contents had been set by K and
that case passed. The challenge now flips a bit of the returned
status. The four plan allocation failures reproduced in the
linked binary without tracing. The three list diagnostics and both
tab counts matched with and without CP_CASE_TRACE.

The repository check passed all seven budget categories, 22 cap tests,
issue formatting and 2475 references in 337 LLP documents.

The c4783ede15 archive verified 112 early returns and 112 changes
after K returned. All 224 runs failed only their named witness with
exit 101. With the original Rust one_nan substituted after the K
return, both the normal receipt and the challenged receipt came
from passing tests. The gate detects that loss of dependence.
The assigned original tests all passed in both trees. The observers
matched byte for byte and the 76867-path archive was unchanged.
See evidence.json for the five additional failures that keep the
Cargo comparison red.
