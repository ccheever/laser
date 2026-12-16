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
should measure that case. Keep raw rows separately from slots so the
last reading of either kind remains available. Reclaim both together.

[observed] The other 97 stock examples exercise path triggers, early
target digests, validity, effective rows, counts, ordering and exact
time bits. On both example sets the production Wasm entry points ran
directly without host imports. The seeded native comparison ran one
million inputs per entry for decode, parse, paths, conflicts, prefix and
provisional. It compared 649,434 successful decodes, 492,930 accepted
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
computes artifact observations and unit membership, lends names, owns
Dispatch and the projected Rust objects, and interacts with Work and
the OS. The load and audit entry points need a shared owner for
commands, limits, diagnostics and storage across the missing groups.
The public Timing and Evidence derives still serve other Rust callers.
K does the JSON work inside the substituted bodies. Shorter limits
than a Rust Vec, debug-based selection of checked sums, and a callback
that receives buffered starts after the scan constrain this experiment.
It does not establish equivalence for a panicking or reentrant callback.

## Method and failures

[observed] With an unindexed overlay two original tests failed before
calling K. See [the output](oracle/unindexed.log). A disposable checkout
with a local index fixes the fixture precondition. The original tests
stay unchanged. The parent check fails at duplicate inventory ledger
rows, before invoking replay. See [the combined log](oracle/combined.log).
The reference workspace contains 203 packages and no real dependent.

[observed] The first mutation run exposed an infinite completion loop
under a changed comparison and two unobserved boundaries. The progress
guard and new inputs address those faults. The second exposed the last
prerequisite credit. See [history](oracle/history) and the
[equivalence arguments](mutation-survivors.tsv). Other sampled escapes
are retested individually with extra output assertions. If an operator
appears several times on a reported line, replay every occurrence.
Refusing a changed output differs from merely failing to compile a
mutant. The twelve named faults require a runtime assertion. The
separate adapter checks trap one binding at a time. They establish
reachability but cannot prove all Rust work has been removed.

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

The sweep sampled 40 faults in simulation and five in each of eleven
other fragments. Of 95, the initial probes rejected 79. Fourteen more
were rejected after adding assertions for the missed outputs. Equality
is unreachable at the two remaining sites. One completion always
retires at least one row. Before appending the JSON tail, the previous
guard reserves more room than even the largest JSON number can use.
The ledger of equivalent edits names the exact operators. Sampled
mutations cannot establish exhaustive branch coverage.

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
