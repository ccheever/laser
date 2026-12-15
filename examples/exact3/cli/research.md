# The Exact command manual and parser in K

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

[observed] All 52 operation rows and 34 synthetic rows agree on
writes, usage and complete help bytes in the native, forced-check and
Pilot runs. The reference page matches the committed Rust fixture.
No local substitutes for Exact3 functions were needed. The adapter reads
only fields of the Rust Id and Handler types. JSON formatting uses the
six unchanged dependencies from base 006. The spec and help code never
reads arbitrary argv bytes. Its strings enter as typed Rust str or
validated constants.

[observed] The first 15 pairs in oracle/baseline.json gave median changes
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

## Record layout follow-up

[observed] Extending the automatic fault sample across every offset
exposed 12 accepted spec mutations. Several shifted fields do not
change the help string. One byte to the left can also turn a Boolean
1 into 256 while preserving its truth value. A private test now checks
the exact values of every decoded field against Rust's packed loan.
XcliTarget has one decoder shared by help and usage. Their old required
field reads were both susceptible to this test gap.

[observed] Two more help mutations survived on the original vectors.
An all-empty name column distinguishes the initial width 0 from 1.
A multibyte flag with a 128-byte help string places 0x80 immediately
after its final name byte. That catches a character counter reading
one byte late. Both rows were harvested from Rust. No mismatch with
Rust occurred in the unmodified K.

[observed] The [earlier paired run](oracle/before-layout.json) measured
2.51 times the matched Rust time on prepared grammar and 3.53 times
with projection. The table below repeats the comparison after the
field decoder change. Host load varied between runs. Do not attribute
the difference in ratios to that change.

## Comparison and disposition

[observed] Each sample renders 4,207,700 bytes across 100 passes over
52 verbs. The revised run is [bench.json](oracle/bench.json). Changes
use within-round ratios. Interval endpoints are percentiles of 10,000
median resamples, seed 20261215. RSS is the maximum child process high
water mark over 15 runs. It includes startup, the 92,102-byte grammar
and checking the expected outputs before the timer starts.

| Path | Median ns | Peak RSS bytes | Paired change vs current Rust (95%) | Paired change vs two-pass Rust (95%) |
|---|---:|---:|---:|---:|
| Current Rust code | 9,803,334 | 9,355,264 | reference | |
| Rust noise control | 9,722,542 | 9,289,728 | −1.65% [−8.25, +0.85] | |
| Two-pass Rust | 1,055,666 | 8,945,664 | −89.19% [−89.44, −88.23] | reference |
| K with prepared rows | 2,487,417 | 8,978,432 | −74.66% [−75.73, −73.94] | +130.02% [+115.07, +144.36] |
| K with projection | 3,670,333 | 9,011,200 | −63.34% [−65.49, −62.06] | +228.80% [+216.79, +251.62] |

[inferred] Keep shipping Rust. The two-pass Rust control is substantially
faster on both comparisons. K pays for packed offset reads and checked
calls. The control can borrow Rust structs directly. The runs do not
isolate the cost of those differences. They share a busy host, include
outliers and omit application ThinLTO, real terminal I/O and process
launch. Peak RSS does not measure allocations in isolation. A faster
projection alone cannot close the gap on prepared input.

## Language reassessment

[observed] XcliOp, XcliArg and XcliTarget imports remove duplicate record declarations.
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
All 108 tests passed with forced checks, release optimization and Pilot.
The same Rust answers supplied 273 Wasm calls. With RUST_TREE unset,
the K-only command also completed. Lean approved 619 of 1,063 sites,
leaving 444 checked. These counts include the imported base graph.

[observed] The [native generator](oracle/adapter/generated.rs) exercises
one million further typed rows, including empty names, combining marks,
multibyte text and NUL. The [run](oracle/generated.json) compared the
predicate and 852,505,854 bytes of usage and verb text. The adapter
probe detected eight skipped entry points. The 25 directed faults are
separate from the [automatic audit](oracle/kmutate.tsv). The initial
40-per-file sample refused 135 of 138. The [uncapped run before the
changes](oracle/kmutate-before.tsv) refused 289 of 310. After adding
record checks and the two width vectors, the audit refused 300 of 306.
The set changed when two target reads became one decoder. The six
[remaining changes](mutation-survivors.tsv) leave the same result.
They change an assignment on equality, private counting storage or
the handling of a JSON length the writer cannot return. There were
no timeouts. The grammar literal offered no automatic mutation
sites. The driver checks it byte for byte against the unchanged Rust
projection. The page tests distinguish a short tape and a short JSON
buffer from a malformed schema by replacing the first byte with an
exclamation mark in a private loan. The tests verify that one byte
too little output still returns the full length and a retry succeeds.

[observed] The first adapter run used a longer temporary directory than
the control. It yielded 152 passed and 15 failed in the CLI and 9 passed,
17 failed, 7 ignored downstream. Affected runs included the OS error
"path must be shorter than SUN_LEN". Using the same shorter temporary
path for both made the argument suite pass 8 of 8. The integrated rerun
is reported separately, including failures.

## Integrated results

[observed] The short-path rerun used the same input workspace, scratch
parent and toolchain for both builds. All 167 CLI and 33 downstream
case names and outcomes matched, including seven ignored downstream.
The 44 table cases passed with the adapter, including the help budget
and reference page assertions. Only those two assertions directly test
this group's rendering. The other cases exercise Rust-owned behavior.
No test file receives replay credit. The [report](REPORT.md) records
the three failing cases and diagnostic output.

[observed] The native runtime adapter replaces the four word methods,
writes, usage, four help functions and page in an isolated copy. It
adds a module declaration and native linkage. The table test executable
has all eight laser_xcli_ symbols. The CLI binary has the six reachable
from the command path. All 24 Rust test files
and the downstream test match the original bytes. The Rust release
handler, app contract, diagnostic fixture and verifier stay untouched.

[inferred] Identical case outcomes support equivalence for the exercised
paths. They do not meet the passing integration requirement. Recheck
after the pin's fixture and Notes discrepancies are resolved and after
the other writers' bodies are joined. Keep the shipping implementation.


## Shared types and the parser

[observed] Every one of the 13 shared records crosses modules by value
in both directions. The [probe](oracle/records.py) exercises 67 fields
in a second module. Public functions can use these types without a
source join. The single generated binding still requires exported
bodies in the root file. Private helpers stay in the same module.
[PLAN.md](PLAN.md) gives the staged import and join order.

[observed] The second implementation uses the same grammar, with a
fresh loan for custom tables. The [parser study](parse/research.md)
records the two comparisons. Caching the static grammar lowered the
warm adapter median from 8,326,000 to 1,072,541 ns for 760 commands.
The paired time change against Rust was −4.67% [−7.72, +13.09].
The interval includes a slowdown. Integrated CLI startup is still
unmeasured. Keep the shipping parser.

[observed] The combined native adapter also replaces parse.rs and
both helpers in ops/mod.rs while retaining the original parser tests.
A binding lookup assumed manual.rs even for the joined entry file,
which produced FileNotFoundError for combined/abi/manual.rs. Copying
the generated joined.rs to the bridge's include path fixed that failure.
The next run matched all 200 named outcomes with both groups active.
All three stock failures remain. The platform-only refusal is also
checked in isolation by lifting both private function bodies unchanged
from the original source. Its native comparison on macOS does not
constitute a non-Unix system test.

[observed] A new oracle executable named ops made a generated pathname
exist. Stock and K still agreed but the count of accepted commands rose
by 78. The probe now uses an empty private directory. The counts returned
to 86,014 requests and 913,986 refusals with the same seed.

## Process comparison design

[proposed] Use the unmodified release binary and an isolated copy with
the joined parser and manual, both with the workspace release profile
including ThinLTO. Run help, help build, --version and the misspelling
hepl in JSON mode from an empty directory. Keep exit status, stderr and
the full stdout except for the clock value in receipt.elapsed_ms.
Check each result before accepting a time. Start a new process per
observation with warm filesystem caches, so grammar initialization,
dispatch, rendering, process startup and teardown are charged. Use
15 alternating rounds with a second Rust control, process peak RSS
and the original paired interval rule. This is a whole-program cost
comparison for the two sections. Other operations still require
separate coverage and measurement.

## Manual and parser in the shipping process

[observed] The [raw release comparison](oracle/process-baseline.json)
was built from the manual and parser at b4d2fe947. It predates the
later support for editing public command-line fields. No catalog
handlers were redirected in this pair. Each call ran the complete
binary. All 188 outcomes including the two preflight calls per workload
agreed after normalizing elapsed_ms. The misspelling exited 2 and
the other requests exited 0. The binaries used 58,092,624 bytes
for stock and 58,323,456 bytes with K linked.

| Arguments before --json | Rust / adapter median ms | Rust / adapter peak RSS in bytes | Paired time change with 95% interval | Repeated Rust control |
|---|---:|---:|---:|---:|
| help | 43.97 / 27.25 | 8,880,128 / 8,978,432 | −17.11% [−46.71, +1.90] | −39.68% [−45.86, +21.79] |
| help build | 30.03 / 25.52 | 8,781,824 / 8,863,744 | −16.63% [−27.32, +89.13] | −5.04% [−33.53, +28.02] |
| --version | 31.11 / 30.39 | 8,634,368 / 8,978,432 | −14.17% [−48.02, +10.59] | −17.26% [−52.75, +2.26] |
| hepl | 20.81 / 18.60 | 8,732,672 / 8,945,664 | +4.03% [−46.11, +63.28] | +12.53% [−39.27, +74.65] |

[inferred] Every interval includes slowdowns. The second Rust control
often varies as much as the adapter. Startup and host scheduling can
obscure a change to a short handler. These 15 pairs do not establish
parity or a speedup. Keep shipping Rust. Additional handlers and
the revised parser require a new pair of release builds.
