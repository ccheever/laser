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
The first timing workload will apply the provider's retained-number rule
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

## Mutation sample

The initial kmutate run accepted removal of the last-write comparison.
Every expected pc was correct, so a checker with that branch removed
still passed. The generator now corrupts one expected field at a time
and requires the specific mismatch code. This exercises status, answer,
root value, pc, number bits, length and lowered operands. The unchanged
nan trial first failed to locate its provider outside the copied oracle.
The runner now accepts the provider root separately. With seed 1 and
a maximum of four per test fragment, all 12 sampled mutations failed
and none timed out. See oracle/mutations.tsv. This samples the checker.
The gate also changes the actual K implementations in scratch and tests
the linked adapter with individual returns bypassed.

The 280 family runs cover 224 programs and 56 further plans changed
by another_kind before boot. The test counts 104 kept, 120 non-finite
refusals and 56 type refusals. There are also six key precedence cases
and a single initializer refusal. The observer saves both compile and
pre-boot plans so the type edits are visible.

## Standalone build

With RUST_TREE unset, check.sh build verified and ran 15 tests on all
three arms and wasm32. They comprise five division, two retained-number
and eight lowering tests. Eight seeded provider edits failed. Both
native verification and wasm32 builds reported the same Lean totals.

| Graph | Approved | Residual |
|---|---:|---:|
| Division | 293 | 403 |
| Retained bits | 14 | 5 |
| Lowering | 51 | 43 |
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

## Final gate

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
