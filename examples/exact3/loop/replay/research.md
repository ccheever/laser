# Hourly replay experiment

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Verification
**Author:** Codex
**Date:** 2026-12-15

This is the replay group's port study for LLP 0042. The lane prohibits
reviewers, so the Astra 6.3, Fable and Neon seats remain open. Rust stays
in production. See [ownership](README.md), [coverage](coverage.csv)
and [evidence](evidence.json).

## Admission and accounting

[observed] One state byte per row and stable candidate and active lists
preserve the Rust ordering. Compilation starts first. Each scan charges
the waiting job, then each prerequisite visited, then scheduler probes.
A denied visit counts. Output retains starts already committed before
deadlock or refusal. The projection caps rows at u32::MAX / 9 and edges
at u32::MAX. Twice rows times (rows plus edges) and the next visit fit
u64. The simulator never needs the reference saturation branch on
these inputs.

[observed] Locations and simulation gave 175 observations including
88 distinct calls. The largest plan had 617 rows. Full traces include
binary64 start and finish bits, result or failure, row order and work.
Additional probes exercise signed zero, a prerequisite that spends the
last credit, slot overflow, short loans and cancellation. The startup
check of each generated K test requires a complete entry and each
individual result, on O3, ASan/UBSan and Pilot. Both native and Wasm
release builds used Lean. Residual checks remain active.

## Timings and layout

[observed] Snapshot 007 supplies JSON pull, string quoting, numbers,
UTF-8 and SHA-256. The group implements Timing schema and the
split-terminator, ordered index, branch overlap and provisional writers.
None sorts before an empty preparation. The sorted slot table does
binary search but moves its suffix on insertion. Reverse-sorted unique
keys require quadratic moves. A future bulk sort or balanced index
should measure that case. During parsing, raw
rows and slots remain separate. Once parsing succeeds, K stages each
effective reading in an arena of LoTiming and compacts the payloads
before publication. The original code only exposes effective readings.

[observed] The other 97 stock examples exercise path triggers, early
target digests, validity, effective rows, counts, ordering and exact
time bits. On both example sets the production Wasm entry points ran
directly without host imports. The seeded native comparison ran one
million inputs per entry for decode, parse, paths, conflicts, prefix,
provisional, compact, assign, members, directories, compilation, views
and durations. It compared 649,434 successful decodes, 492,930 accepted
records, 313,428 reported conflicts and 125,000 changed prefixes. It
also rejected 38,779 invalid UTF-8 inputs in both JSON entries. It
checks conflict counts, with separate examples for ordered triples.
Generated schema errors compare acceptance and line charges. The
adapter's fallback diagnostic for schema errors 40–48 loses serde's
specific field or type explanation. Do not claim error-text parity.

[observed] Job construction consumes the lead's catalog, schedule and
tree digest interfaces. No separate unported Exact3 dependency was
copied. The policy overlay runs five selected tests with the published
K replay bounds parser and refuses disabling it. The main adapter
isolates replay by retaining the stock upstream calls. Rust still
computes artifact observations, lends names, owns
Dispatch and the projected Rust objects, and interacts with Work and
the OS. The load and audit entry points need a shared owner for
commands, limits, diagnostics and storage across the missing groups.
The public Timing and Evidence derives still serve other Rust callers.
K does the JSON work inside the substituted bodies. A packed loan
cannot cover every Rust Vec. The catalog also limits units to 65,535.
The callback receives buffered starts after the scan.
It does not establish equivalence for a panicking or reentrant callback.

## Method and failures

[observed] With an unindexed overlay two original tests failed before
calling K. See [the output](oracle/unindexed.log). A disposable checkout
with a local index fixes the fixture precondition. The original tests
stay unchanged. The parent check fails at duplicate inventory ledger
rows, before invoking replay. See [the combined log](oracle/combined.log).
The reference workspace contains 203 packages and no real dependent.

[observed] The first full capture after the changes returned 40 of 41
passes. Git reported an invalid argument creating a temporary object for
recorded.jsonl. All 172 observed calls belonged to the saved vector set.
The [isolated case](oracle/history/steer-fixture.log) recovered exactly
the three missing calls. The comparison still requires an independent
full capture of all 175 observations.

[observed] The first mutation run exposed an infinite completion loop
under a changed comparison and two unobserved boundaries. The progress
guard and new inputs address those faults. The second exposed the last
prerequisite credit. See [history](oracle/history) and the
[equivalence arguments](mutation-survivors.tsv). Other sampled escapes
are retested individually with extra output assertions. If an operator
appears several times on a reported line, replay every occurrence.
Refusing a changed output differs from merely failing to compile a
mutant. The twelve named faults require a runtime assertion. The
adapter checks trap each generated binding on entry and then run a
second control changing the result after a successful K call. The
result control would stay green if the Rust path ignored that output.
The harness requires both controls to fail. Direct ABI contracts cover
entries outside these tests. This does not prove that every overlapping
Rust calculation is absent or compare a complete Rust substitution for
every entry.

## Authoring

[observed] Repeating edit on both mutable loans resolved an ambiguous
grouped declaration. Splitting candidate collection and completion
from the loop let Lean find the cutpoints. Fixed-width fields and
borrowed tables work well for a bounded replay, although seeing packed
span validation repeated at each boundary suggests keeping typed
tables alive across calls. See [the conversion proposal](conversion.rfc.md)
for the only language change proposed here. No compiler edits.

## Optimized baseline

[observed] The serial64 workload runs 63 one-second jobs after one
compilation, with an exclusive name serializing the readers. Both
paths build an ordered trace and count visits. Exact inputs, outputs
and counts are compared before timing. The stock side extracts the
pinned functions and uses a local counted Work. Shipping Rust omits
that counter. The K side includes the adapter, packing and publication.
The benchmark does not isolate the K kernel or measure the complete
shipping dispatch path. Location-only calls have unequal return
payloads and support no speed claim.

| Batch | Median Rust µs | Median K µs | Median repeat Rust µs | Median paired K/Rust | Range |
|---|---:|---:|---:|---:|---:|
| [Initial pairs on this build](oracle/serial.csv) | 34.02 | 61.78 | 33.95 | 1.81 | 0.18–2.11 |
| [Clean bench rerun](oracle/bench-rerun.csv) | 33.99 | 61.98 | 34.10 | 1.82 | 0.18–7.77 |

Each batch has 11 alternating pairs of 50 calls and a Rust repeat.
The broad ranges include contention on the shared machine. The allocator
counted 2,768 Rust bytes and 17,392 K-with-adapter bytes requested per
call, including output. Peak resident memory was not measured.
The no-allocation scan borrows 41 bytes per row plus 32 progress bytes
and keeps three local scheduler words. Reusing names, plan and scratch
across warm and cold runs is the first optimization to measure after
integration. The current comparison fails to establish parity.

[observed] The [updated pairs](oracle/bench-steer.csv) gave a
33.92 µs median for Rust, 61.96 µs for K and 33.95 µs for the Rust
repeat. The paired median ratio was 1.82, range 1.70–3.25. Resampling
the eleven pairs with replacement 10,000 times (Python Random seed
0xd109) gave a descriptive 95% interval of 1.76–1.85 for the median.
The requested bytes were unchanged. This is a regression on this
fixture. The host was shared, and the interval omits between-machine
and between-run variation.

## Update 7 findings

[observed] The new selection oracle calls stock jobs_with_timings,
unit_for, compilation_job and Projection::from_record inside the pinned
crate. It supplies repeated and unordered unit names and compares
ordered resource IDs, representative IDs, duplicate indices, priorities,
both duration arrays and writer counts. K walks the typed unit catalog,
produces the membership ranges, and uses the same representative for
artifact queries. The compilation loan preserves duplicates. Private
names enter the K index separately from workspace and pool names.

[observed] Two LoProjection records fit in a local fixed array. A
helper takes a read-only slice and publishes both views. A LoRefusal
arena holds missing IDs in encounter order across both hosts. The
generated Rust binding cannot retain the LoTiming arena across calls.
The adapter still projects borrowed results into owned Rust values.
Changing the number of columns requires changes to both packing and
validation. Shared record slices reduce that cost inside K.

[observed] The first [float failure](oracle/history/nan.log) lost
payload 0x42 in a timestamp. Keeping the clock as bits and checking
NaN operands before addition preserved the observed sign and payload.
The profile test compares 49 pairs on each of the four combinations of
Rust debug assertions and overflow checks. It covers positive and
negative zero, infinities, a quiet NaN, a subnormal and one. The test
also catches slot overflow and a panicking observer, comparing result,
prefix and counts. A non-finite aggregate is outside the parsed timing
domain. The fixtures do not certify all possible NaN operations or
architectures.

[observed] The original [pre-edit run](oracle/history/before-steer.json)
had 95 sampled mutations. Its 50 samples on ten untouched fragments
still count. The current run replaces both changed samples and adds
three files. The five files contribute 62 more edits. No fault earns
credit merely for timing out. The number of complete jobs must agree
with the time array even when an extra partial job trails it. A peak
below one second can owe one whole second of growth. The added vectors
refuse both escaped conditions and replay both occurrences of the
ambiguous disjunction. Every completion loses its selected minimum,
and the JSON tail has more room than its largest number. Those two
edits are equivalent. See [initial arguments](mutation-survivors.tsv)
and [arithmetic follow-up](oracle/changes/arithmetic.tsv).

## Integration evidence

The two unchanged modules passed 39 of 39 in stock and adapted form.
All 28 hourly_timings cases and 10 of 11 replay_tests cases reached K.
The prepared harness goes from commands_for to run_one without invoking
this group. [Binding log](oracle/calls.tsv) records the observed calls.
One serial run failed in a fixture's git add before reaching K.
[The failure and isolated rerun](oracle/history/fixture.log) precede
the clean two-thread comparison. An independent three-group probe
exercised 503 fields and 89 records on all arms. It does not remove
the [parent inventory failure](oracle/combined.log). A repository check
also hit its 60-second deadline during reference validation. The
standalone validator passed with 337 documents and 2,477 references.
