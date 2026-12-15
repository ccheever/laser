# The Exact command manual in K

**Type:** Research  
**Status:** Draft  
**Systems:** Exact3, Language, Compiler, Interop  
**Author:** Codex  
**Date:** 2026-12-15  

This is the CLI lane's supplement to [LLP 0042](../../../llp/0042-parallel-exact3-port.research.md).
Shipping Rust stays. The lane permits crate-local work only. Astra 6.3,
Fable and Neon seats are open because the brief excludes reviewers and
remote calls. Findings below are the author's own.

## Method fixed before measuring

[observed] The table budget and reference test in cli/tests/table.rs
use all operations. Profile two primary workloads on that same table.
Render all verbs to fresh UTF-8 strings, first on a prepared grammar,
then charging the adapter's projection per row. Compare bytes before
timing. Each timed call owns and drops its output. Use release Rust
with LTO off for linking and Lean-checked release K. Alternate which
runs first, retain the raw pairs and a repeated Rust control. Report
the median paired K/Rust change with a seeded 95% bootstrap interval
and peak resident memory. A win requires an interval strictly below
zero and larger than control noise on both paths. A noisy tie, a loss
or an unresolved shipping comparison keeps the experiment out of
production. Profile the integrated path separately after baseline.

## Boundaries

[observed] The declaring file is imported by name. No second declaration
of a grammar row is needed. Private writer helpers still compile together.
The grammar adapter projects immutable typed Rust fields, including
string lengths, as read-only bytes. K chooses the spellings and the
output positions. An invalid word tag returns length zero. A short
loan returns the full required count, with no published bytes. The
caller drops or retries using fresh space. No OS operation, cancellation
or destructive commit occurs in this group.

[observed] The unmodified debug CLI suite failed its push.evolution-refused
fixture. Two downstream Notes cases also failed on the stock binary.
Neither suite is eligible for rung 3 on this run.

## Full manual baseline

[observed] All 52 operation rows and 32 seeded synthetic rows agree on
writes, usage and complete help bytes in the native, forced-check and
Pilot runs. The reference page matches the committed Rust fixture.
No local substitutes for Exact3 functions were needed. The adapter reads
only fields of the Rust Id and Handler types. JSON formatting uses the
six unchanged dependencies from base 006. The spec and help code never
reads arbitrary argv bytes. Its strings enter as typed Rust str or
validated constants.

[observed] The first 15 pairs in oracle/bench.json gave median changes
of −73.97% on prepared rows and −38.83% including the typed projection.
This is an optimized Rust library comparison, with application LTO
disabled. It says nothing yet about an installed CLI invocation, or
about the cost of integrating the other groups.

## Integrated cost and follow-up

[observed] In the first runs the median for 5,200 calls was 2,571,041 ns
on prepared inputs and 6,426,459 ns including projection. Inspection of
Loan::table showed that the adapter rebuilt all global rows per call,
including unused parser diagnostic names. The revised adapter projects
just one typed row and reserves 2 KiB initially, growing as required.
The global flags come directly from the K grammar constant checked
against the Rust input loan. The earlier pairs are in oracle/baseline.json.

[inferred] A matched two-pass Rust writer could remove much of the apparent
win against the source formatter. Add this independent timing control
in oracle/matched.rs to the same workload and apply the same timing rule
against both baselines. The Rust control borrows native typed rows.
It receives no K timings or precomputed text.

## Comparison and disposition

[observed] Each sample renders 4,207,700 bytes across 100 passes over
52 verbs. The revised run is [bench.json](oracle/bench.json). Changes
use within-round ratios. Interval endpoints are percentiles of 10,000
median resamples, seed 20261215. RSS is the maximum child process high
water mark over 15 runs. It includes startup, the 92,102-byte grammar
and checking the expected outputs before the timer starts.

| Path | Median ns | Peak RSS bytes | Paired change vs current Rust (95%) | Paired change vs two-pass Rust (95%) |
|---|---:|---:|---:|---:|
| Current Rust code | 10,674,000 | 9,420,800 | reference | |
| Rust noise control | 10,147,875 | 9,388,032 | +0.03% [−21.31, +5.56] | |
| Two-pass Rust | 1,061,292 | 8,945,664 | −90.19% [−92.19, −87.00] | reference |
| K with prepared rows | 3,080,084 | 8,978,432 | −72.96% [−76.62, −61.13] | +150.98% [+135.35, +402.90] |
| K with projection | 3,739,209 | 9,175,040 | −64.37% [−72.19, −61.25] | +252.80% [+126.72, +273.34] |

[inferred] Keep shipping Rust. The two-pass Rust control is substantially
faster on both comparisons. K pays for packed offset reads and checked
calls. The control can borrow Rust structs directly. The runs do not
isolate the cost of those differences. They share a busy host, include
outliers and omit application ThinLTO, real terminal I/O and process
launch. Peak RSS does not measure allocations in isolation. A faster
projection alone cannot close the gap on prepared input.

## Language reassessment

[observed] XcliOp and XcliArg imports remove duplicate record declarations.
A typed numeric field carries an offset, requiring a companion byte loan.
The runtime adapter holds borrowed input and lends initialized output.
K controls publication by length. A second call writes into an exact
loan. The full page uses a separate reusable tape and byte buffer,
returning −1 on insufficient scratch and −2 on invalid JSON. No static
pre-rendered answer is used by the adapter.

[inferred] Keep the current syntax and library for this trial. The
repetitive cursor plumbing matches the existing [writer study](../../../llp/0037-writing-k.research.md).
There is no new language proposal or independent evidence for an RFC.
A future comparison could isolate typed row reads and byte copying in
the K library. Any change still needs short-output and refusal tests.

## Coverage and negative controls

[observed] The portable suite matches all 118,591 bytes of the page.
The 46,287 help bytes include the top level. The budget is 46,327.
All 104 tests passed with forced checks, release optimization and Pilot.
The same Rust answers supplied 267 Wasm calls. With RUST_TREE unset,
the K-only command also completed. Lean approved 617 of 1,065 sites,
leaving 448 checked. These counts include the imported base graph.

[observed] The [native generator](oracle/adapter/generated.rs) exercises
one million further typed rows, including empty names, combining marks,
multibyte text and NUL. The [run](oracle/generated.json) compared the
predicate and 852,505,854 bytes of usage and verb text. The adapter
probe detected eight skipped entry points. The 24 directed faults are
distinct from the [kmutate sample](oracle/kmutate.tsv). Of 138 automatic
faults, 135 were rejected. Three preserve observable behavior, as
[documented](mutation-survivors.tsv). The automatic sample is capped
at 40 per source. The grammar constant is checked byte for byte against
the unchanged Rust projection.

[observed] The first adapter run used a longer temporary directory than
the control. It yielded 152 passed and 15 failed in the CLI and 9 passed,
17 failed, 7 ignored downstream. Affected runs included the OS error
"path must be shorter than SUN_LEN". Using the same shorter temporary
path for both made the argument suite pass 8 of 8. The integrated rerun
is reported separately, including failures.
