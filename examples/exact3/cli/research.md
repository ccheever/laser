# The Exact CLI in Laser K

**Type:** Research

**Status:** Draft

**Systems:** Exact3, Language, Compiler, Interop

**Author:** Codex

**Date:** 2026-12-15

This is the CLI lane's supplement to [LLP 0042](../../../llp/0042-parallel-exact3-port.research.md).
Shipping Rust stays. The lane permits crate-local work only. Astra 6.3,
Fable and Neon seats are open because the brief excludes reviewers and
remote calls. Findings below are the author's own.

## Current assessment

The [lead report](REPORT.md) separates K implementation, input replay
and unmodified Cargo results. Keep shipping Rust. The K port has
reproducible gaps in simulator ranking, runner overhead and HTTP
response construction. The latest watch repeat spans both a speedup
and a slowdown. A measured difference in either direction cannot
stand in for an adoption comparison across the primary workloads.

The [development study](dev/research.md) records the new writer,
watch, simulator, runner and publication comparisons. The dev
controller selects the next effect and retains each generation
through the matching reply. A native web compiler cache, the
TypeScript package traversal and signed platform builds still need
their provider implementations. Live device effects were modeled
in the study. No real signing or GUI launch was exercised.

The next integrated measurement should separate conversion of device
records and per-write crossings from the K selection and response
algorithms. Keep each Rust control on the same input. Retain the
failure schedules, checked ownership and retained-memory measurement
when remeasuring. No parity claim follows from the current results.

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
52 verbs. The revised run is [pin4.json](oracle/pin4.json). Changes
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

## Release comparison through the catalog

[observed] The [second ThinLTO run](oracle/process-catalog.json)
includes the revised parser, manual, catalog and build driver. It
predates the fix adapter and the precomputed diagnostic frames. The
shipping binary was 58,092,624 bytes and the linked binary was
58,455,552 bytes. All 376 invocations matched after replacing only
the receipt clock. Each request below ends in --json. Each row has
15 alternating triples. The times are process medians. The intervals
use 10,000 bootstrap resamples of paired percentage changes. The
control is a second invocation of the same shipping binary.

| Request | Rust ms | K ms | Paired change, % [95% interval] | Control, % [95% interval] | Peak bytes, Rust / K / control |
|---|---:|---:|---:|---:|---:|
| help | 9.50 | 9.75 | +0.5 [-19.8, +30.1] | -3.9 [-10.3, +7.9] | 8,880,128 / 9,207,808 / 8,880,128 |
| help build | 9.30 | 9.59 | +2.7 [-14.4, +17.2] | +1.9 [-16.5, +15.3] | 8,732,672 / 9,207,808 / 8,732,672 |
| --version | 11.45 | 13.69 | +28.8 [-28.2, +45.5] | +5.1 [-10.1, +27.7] | 8,667,136 / 9,011,200 / 8,667,136 |
| hepl | 10.62 | 10.51 | +8.3 [-5.9, +20.3] | +10.6 [-5.1, +21.7] | 8,716,288 / 8,994,816 / 8,699,904 |
| ops help | 9.88 | 10.37 | -0.8 [-11.2, +31.6] | +7.0 [-5.3, +22.6] | 9,240,576 / 9,437,184 / 9,240,576 |
| ops | 25.59 | 26.72 | +5.0 [-25.9, +47.1] | -7.4 [-21.0, +45.9] | 22,216,704 / 17,088,512 / 22,134,784 |
| explain | 13.14 | 13.11 | -5.3 [-19.0, +19.6] | -16.5 [-19.4, +18.4] | 9,109,504 / 9,453,568 / 9,142,272 |
| explain cli.unknown-verb | 14.70 | 13.63 | -3.2 [-20.3, +28.3] | -4.6 [-47.4, +27.6] | 8,962,048 / 9,437,184 / 8,962,048 |

[inferred] All eight intervals include a slowdown. Listing all
operations reduced measured peak RSS by 5,128,192 bytes but took
5.0% longer on the paired median. The reference control also moved
substantially. Retain shipping Rust. Isolate the work within each
handler and repeat the process comparison after the integration changes.

## Cargo reuse between comparison runs

[observed] The first repeat of the release run at 91ed8193 failed
before producing a sample. The copied CLI build.rs was the original
stock source from December 14. Its timestamp preceded the December
15 build script executable left by the previous adapter run. Cargo
ran that executable for the stock tree and it requested the adapter's
table compiler.

    thread 'main' panicked at cli/build.rs:6:80
    called Result::unwrap() on an Err value: Os { code: 2, kind: NotFound, message: "No such file or directory" }

The private workspace now refreshes the mtimes of the build script
and library and binary roots after checking their bytes against the
originals and ruling out links to them. Only the adapter receives
XCLI_BUILD. A previously compiled adapter cannot use this variable
to link an archive during the stock run. No test or source bytes in
the stock copy change. The original Rust checkout remains read-only.

## Library comparisons on 91ed8193

[observed] All four benchmarks finished. Each workload has 15
paired trials. The table gives independent medians in milliseconds,
paired percentage changes with a bootstrap 95% interval and the
largest process RSS in bytes. The control repeats the Rust run.
The samples include scheduling delays on a shared machine.
Read the [manual](oracle/bench.json), [parser](parse/oracle/bench.json),
[catalog](catalog/oracle/bench.json) and [fix](fix/oracle/bench.json)
data for every timing. The manual includes projection and a separate
prepared-table variant. The row comparison includes projection into
the K loan. Its envelope comparison covers five typed functions over
decided edits and excludes disk I/O.

| Work | Rust / K ms | K change in % | Control in % | Peak bytes, Rust / K / control |
|---|---:|---:|---:|---:|
| Help, prepared | 10.809 / 2.835 | -74.4 [-77.9, -59.1] | -4.4 [-39.5, +6.8] | 9,404,416 / 8,994,816 / 9,388,032 |
| Help, project | 10.809 / 6.036 | -54.7 [-65.2, -39.5] | -4.4 [-39.5, +6.8] | 9,404,416 / 9,109,504 / 9,388,032 |
| Parser, prepared | 1.204 / 1.076 | -8.6 [-15.2, +4.4] | -1.8 [-12.7, +14.0] | 9,666,560 / 9,732,096 / 9,650,176 |
| Parser, project | 1.204 / 1.382 | -11.4 [-14.3, +50.9] | -1.8 [-12.7, +14.0] | 9,666,560 / 9,928,704 / 9,650,176 |
| Catalog, version | 0.605 / 0.991 | +62.3 [+35.6, +68.7] | +1.1 [-20.2, +5.2] | 30,277,632 / 30,179,328 / 30,277,632 |
| Catalog, help | 2.036 / 6.237 | +167.0 [+63.1, +465.1] | -2.5 [-3.9, +46.7] | 30,179,328 / 30,343,168 / 30,113,792 |
| Catalog, input | 1.465 / 3.669 | +152.5 [+94.1, +214.3] | +11.6 [-16.1, +27.5] | 30,162,944 / 30,179,328 / 30,294,016 |
| Catalog, output | 13.252 / 83.381 | +444.6 [+181.6, +626.5] | +90.8 [-29.3, +201.3] | 30,097,408 / 30,441,472 / 30,261,248 |
| Catalog, ops | 19.943 / 28.645 | +41.0 [+5.0, +89.6] | -5.2 [-28.2, +4.0] | 30,392,320 / 30,736,384 / 30,474,240 |
| Catalog, explain | 1.619 / 3.998 | +152.0 [+139.8, +173.7] | +0.2 [-19.5, +25.2] | 30,375,936 / 30,310,400 / 30,179,328 |
| Fix, rows | 1.833 / 6.637 | +118.2 [+57.6, +512.2] | +39.0 [-34.5, +249.1] | 3,096,576 / 3,686,400 / 3,080,192 |
| Fix, envelope | 85.366 / 106.945 | -9.7 [-33.4, +95.1] | -15.2 [-22.0, +23.2] | 4,063,232 / 4,210,688 / 4,079,616 |

[observed] The optimized two-pass Rust help control took 1.047 ms
and used 9,011,200 bytes at peak. The K variants were 153.16%
[128.36, 175.65] and 253.77% [144.31, 785.31] slower than that
implementation on the paired samples.

[inferred] Retain shipping Rust. The source formatter alone
overstates the benefit of the K writer. Both parser variants and the
fix envelope have wide intervals that include a slowdown. The median
paired change for the latter shifts sign across runs. Every catalog
handler still shows a regression. Profile the integrated path before
choosing a rewrite.

## Release processes on 91ed8193

[observed] The [earlier run](oracle/process-91ed8193.json) used workspace ThinLTO
for Rust and linked the K manual, parser, catalog including precomputed
diagnostic frames and build driver, and fix model. It predates the new
file controllers. Rust occupied 58,092,624 bytes on disk and the adapter
58,438,928. Each request used --json. All 376 invocations agreed in
status, stderr and stdout after replacing the receipt clock. As before,
15 alternating triples per request include an independent Rust control
and the change intervals use 10,000 paired bootstrap resamples.

| Request | Rust ms | K ms | Paired change, % [95% interval] | Control, % [95% interval] | Peak bytes, Rust / K / control |
|---|---:|---:|---:|---:|---:|
| help | 12.63 | 9.84 | -0.8 [-15.1, +24.2] | -16.3 [-40.7, +18.2] | 8,912,896 / 9,158,656 / 8,912,896 |
| help build | 9.05 | 9.50 | -0.9 [-12.4, +10.6] | -2.8 [-53.7, +10.0] | 8,749,056 / 9,142,272 / 8,781,824 |
| --version | 10.76 | 9.10 | -8.3 [-21.6, +2.3] | +6.5 [-6.7, +31.1] | 8,667,136 / 8,978,432 / 8,667,136 |
| hepl | 10.06 | 11.85 | -0.0 [-37.5, +79.1] | -10.9 [-50.2, +3.9] | 8,781,824 / 8,962,048 / 8,732,672 |
| ops help | 14.90 | 17.63 | +17.3 [-1.6, +83.9] | +3.3 [-23.8, +27.7] | 9,306,112 / 9,469,952 / 9,256,960 |
| ops | 24.26 | 25.84 | +13.9 [-17.2, +21.9] | -12.2 [-29.3, +19.7] | 22,446,080 / 17,203,200 / 22,429,696 |
| explain | 12.78 | 15.99 | +24.3 [-9.7, +54.5] | -11.8 [-25.1, +11.2] | 9,142,272 / 9,306,112 / 9,158,656 |
| explain cli.unknown-verb | 8.86 | 12.88 | +45.6 [+31.8, +69.7] | +1.9 [-6.4, +4.7] | 8,962,048 / 9,322,496 / 8,994,816 |

[inferred] The single-id explanation is slower even at the low end
of the interval. Seven other intervals include regressions, including
the operation listing despite lower peak RSS. Keep Rust. The explanation
still reconstructs the diagnostic graph in each fresh process. Profile
that work alongside process startup and projection before changing the
format of the frozen frames.

## Edit scheduling and host effects

[observed] The [fix comparisons](fix/research.md) now cover the
replacement primitive, the file controller and ordered file decisions.
Thirty replacement traces, 48 file traces and 50 order and path cases
passed on all three arms. The operation traversal uses the three
unchanged modules in fix/vendor/op. The local base_emit forwards the
private name to the same snapshot's exported base_encode_scalar.
The adapter still reads and validates records and serializes the typed
forest. The combined file benchmarks establish no parity.

## Input comparison and integration

[observed] The combined comparison on 91ed8193 matched all 200 named
outcomes and returned failure on the same three tests. See
[evidence.json](evidence.json) for the Cargo comparison through the
file controllers. The newer schedule and input reader have separate
[handler evidence](fix/input-comparison.json). The latter agreed on
84 examples and on a million generated selections. The diagnostic
record decoder still crosses the Rust boundary. Keep shipping Rust.

## Reading the diagnostic forest

[observed] The [typed decoder](fix/research.md) matched one million
generated inputs, then the full handler on 84 cases. The original
selected bytes can feed the operation visitor after the diagnostic
reader approves them. The remaining boundary is serde's alternate
forms, duplicate keys and exact failures. Keep this section partial.

[inferred] Indexed parent and sibling links permit iteration with
bounded control stack. A schema-directed transfer still needs an
explicit length for every list and repeated code checks in the typed
consumer. The main cost to revisit is reparsing the same bytes for
ordering. A view over the validated diagnostic pool could serve the
operation visitor if both dependency owners support that representation.
No compiler change is necessary for correctness. Malformed input regressed
and the other intervals include a slowdown. Keep shipping Rust.

[observed] The next integrated comparison replaced the handler's
reader and scheduler, preserving the legacy field decoder. All ten
fix tests and the single cross-file scenario passed. The 167 CLI
and 33 verifier outcomes agreed, including the three stock failures
listed in REPORT.md. The comparison retained the original Rust tests
and the same compiler pin. The typed decoder has separate evidence.

## Formatter checks and writes

[observed] The [formatter study](admission/research.md) covers a
million spans and 96 real invocations. K supplies the bounded diagnostic
span through a local stand-in for Contract's span_byte_range. Replace
the helper when its dependency lands. Actual formatting still requires
Contract's format_source_at. The final Rust operation also receives a
materialized JSON value, so this file stays partial.

[inferred] Sharing the prepared source and error paths with the check
controller would avoid encoding spans twice. The separate writer has
a shorter sequence than fix and no final revision guard. Keep that
difference and the original sync semantics. The paired intervals leave
both workloads unresolved. Keep Rust.

## Concurrent command checks

[observed] A full comparison can span more than one integration
interval. Cargo releases its lock between the stock CLI, downstream,
adapter CLI and downstream commands. A second invocation could replace
the workspace or binary between these commands. The comparison now
holds one advisory lock across all four, starting before workspace
creation and ending after the named outcomes are read. The compiler
work and private group workspaces remain independent.

## Editor input and overlays

[observed] The bounded reader, flag precedence, diagnostic name and
buffer installation tests are in [admission](admission/research.md).
The local reader reuses base_validate and the original edit command's
path functions. The JSON decoder uses base_pull and base_unquote.
Contract's session still supplies canonical path lookup and storage.
Its errors on invalid serialized input are supplied by Rust serde.
The editor and formatter replays together passed all 275 cases on
three builds and 9,775 Wasm calls. The typed buffer comparison and
mutation names are in [editor evidence](admission/editor-comparison.json).

[inferred] The two calls around each duplicate check let K decide
whether a host write can proceed. A future K session can take the
same tentative overlay and publish only on final success. Measuring
an isolated read cannot establish command parity. That comparison
also needs compilation, diagnostics and the session lifetime.

## Admission diagnostics

[observed] The lead vendored the core-plan list advice verbatim.
The CLI selects the host or binding repair, formats the count,
recognizes matching iOS style sites and orders the displayed ranges.
See the [host study](admission/research.md) for the bounds and space
failures and the passing comparisons. Rust still resolves plan nodes
and source metadata. No timing or adoption claim follows from a
passing replay. The diagnostic loan keeps file storage live through
the sort and the host moves ranges only on a complete result.

## Cost of checking editor input

[observed] The [paired handler baseline](admission/research.md)
found median slowdowns of 982.38% in the bounded UTF-8 reader and
398.08% rejecting a buffer set with trailing bytes. Peak process RSS
rose by 393,216 and 835,584 bytes respectively. The other four paired
intervals include slowdowns. Keep Rust for every workload. Revisit
validation and the second parse in an integrated profiling pass.

## Module creation and inspection

[observed] The [module study](admission/research.md) covers the
manifest transform, five generated files, publication guard, structured
release, output and failure handling. Native and Wasm approved 4,841
sites with 2,795 residual. Rust retains provider inspection and typed
release projection. Large changes between the two Rust controls make
the handler comparisons inconclusive. No adoption is proposed.

[observed] The compiler changed to 335a4d45 during the comparison.
An equality assertion stopped the report from combining runs across
pins. The native library, Rust pair, generated probe and cost samples
were rebuilt under the new pin. All 13 shared records passed edits
through an import while their original values remained in a borrowed
arena. A direct slice view of that record arena still fails with
LSR0107. Indexed reads work. The existing scalar status interface
lets the caller retain a request across independent host invocations.

## Check result costs

[observed] The [report comparison](admission/research.md) matched
the original Rust result assembly, ranges, repairs and messages on
a million generated inputs. The paired 128-call projection samples
regressed by 53.21% for one diagnostic and 101.79% for 64 diagnostics.
Peak RSS rose by 65,536 and 212,992 bytes. Keep the experimental
version separate. Profile result conversion with the compiler and
host policy before changing allocation or making an adoption claim.

## Relative paths and schema vocabulary

[observed] K now resolves label prefixes, requests canonicalization
only on mismatch, and looks up the style and property ids in the
unchanged [kernel schema](../kernel/schema/README.md). The original
Rust plan still supplies node and binding sources. See the
[path study](admission/research.md) for prefix edge cases, generated
coverage and the 51.03% path and 640.82% lookup regressions. The
separate command profiling pass should measure schema traversal.

## Replay commands

[observed] K reads both claim groups and rolls back an entire group
on an unreplayable command. The [replay study](release/research.md)
matched Rust and found a 23.48% slowdown on individual commands and
323.29% on result conversion. Peak RSS for the latter rose 245,760
bytes. Keep the Rust implementation and profile the conversion when
the session path is integrated.

## Updating a toolchain

[observed] K now selects the read-only catalog operation and its
anchor, separates checks from updates and formats the failure and
warning paths. The [update study](release/research.md) records the
costs with an empty origin and deterministic provider responses.
The observed median times increased 87.38% and 87.65%. The provider
ports have no joined client or catalog yet. Rust supplies those
operations and projects successful results. Retain shipping Rust.

## Build explanation

[observed] The [revision and display comparison](release/research.md)
retains the first empty-subject trap and the corrected, passing
comparisons. Explicit length guards are required on eq_at. K uses
the original toolchain storage hash, session build display and web
refusal. Retain Rust. The smallest timing increase was 110.94% for
revision selection. Even a comparison charging Rust for owned route
outputs regressed by 493.96%. The typed receipt is a candidate for
the planned integrated profile.

## Release admission and symbolication

[observed] The [release study](release/research.md) covers toolchain
selection, receipt compatibility and fault resolution. All three
share the same typed read boundary. The CLI owns ordering, error
priority and presentation. The adapters still obtain platform facts
and decode input rows. Reusing Delivery and the schema provider keeps
their comparisons in K. The profile and symbol resolution batches
regressed. Keep Rust and measure repeated parsing and archive lookup
separately in the integrated profile.

## Migration

[observed] The [migration comparison](release/research.md) uses
the K inventory and OS policy with Contract's workspace, manifest
diagnostics and migration services. K controls the walk, truncation
and result. The typed Rust service boundary remains open. Recheck
the Contract port before replacing it. The inventory and general
checklist batch regressed and the walk timing is unresolved.

## Shared admission context and source storage

[observed] The [admission study](admission/research.md) uses the
unmodified provider bytecode helpers and the CLI's public context and
range rows. On 335a4d45, seven sibling tests pass under optimized native,
sanitizers, Pilot and a release Wasm client. The consumer matched 264
Rust cases with admission capture. Its eight skipped or replaced answers
produced detectable changes. Both shared modules rejected 40 seeded
mutations each. See [context evidence](admission/context-comparison.json).

[ergonomics] A single context can now be returned across an import,
edited with a stated precondition and passed directly to a lookup.
The route and call selection remain explicit. Named predicates cover
the three opcode families. The source index and range set have separate
K arena lifetimes. No user of the context redeclares the provider's
instruction or borrows the container after the call. The language
accepted the required record and edit forms. Matching a private sum
keeps the choice of opcode predicate exhaustive.

[performance] The projection cost is part of the comparison. On the
binding fixture the adapter used 11.605 µs and Rust 1.120 µs per
query. On the drawing fixture it used 1.361 µs and Rust 0.401 µs.
Three file-heavy comparisons are unresolved. Treat the timing and RSS
intervals in the admission study as the baseline for integrated profiling.
No shipping change follows.

[proposal for experiment] In a separate performance pass borrow the
plan once per report and expose a single indexed source loan to all keys
in it. Attribute time separately to projection, lookup, canonicalization
and rendering. Test duplicate paths and invalid spans before rerunning
the five paired comparisons and the CLI process runs. This is an API
experiment within the supported K subset. It needs no language change.

## Contract session consumer

The [admission study](admission/research.md) records typed store
and request ownership, the compiler limitations, control results
and paired time and memory. The Contract declaration is vendored
unchanged. The CLI does not publish its own version. Both stream
comparisons regressed. The compiler mirror and graph work are open.

## Shared receipt storage

See the [release study](release/research.md) for the document error
ordering fix, four ownership controls, 29 replay packets, paired timings
and peak RSS. Rust still supplies serde and the typed foreign decoders.
The new CLI record holds a tag and length. K copies the successful
payload into the caller loan and pairs only two compatible records.
This removes the CLI enum from the adapter. It does not free another
source file or establish performance parity.

## Host pack selection

See the [release study](release/research.md) for the isolated
comparison of the two Rust functions, the K state record and
failure paths. The installed part and manifest still come from
the provider. All 128 answers and traces depended on K. Timing
uncertainty leaves parity unresolved. The source remains partial.

## Build options

The [release study](release/research.md) records build decision and
request ownership, the LSR0107 workaround and the original test
replays. Both controller workloads regressed. Native packaging
remains outside the measured work.

## Progress writer

The [release study](release/research.md) records the callback
comparison, the failed exact-size test, the manually stopped zero
increment and the time and memory regression. The named predicate
keeps optional field selection within K. The host retains the stream.
Only the CLI cursor is published.

## Signing callback and compiler Update 7

See [the release study](release/research.md) for the four controls,
the real packet length probe and the timing interval. The cargo tests
use the generated library. Only the focused differential uses a process
recorder. Update 7 lifted the imported numeric scratch row restriction
seen during the session experiments. The existing loans remain valid.

The 15:40 Pacific merge brought in 3214567e. At 15:50 no new group
or request for shared changes was present. The shared, layout and
replay drivers each pass one file per invocation. Each now requires a
complete version 2 entry for that path, no entry errors, matching test
counts and a successful verdict on positive runs. The replay driver
allows one hour per native suite. Every replay entry in the completed
Update 7 combined logs was complete. No Lean approval count fell when
the same session tree was rebuilt.

## Android staging

See [release/research.md](release/research.md) for the packet and
effect comparisons, request controls, survivor analysis and paired
timing. The release row stays partial while other providers still
retain typed data. No Android installation was required to exercise
the request protocol. The diagnostic tail is a separate seam.

## Builder diagnostics

[Release results](release/research.md) compare the exact Rust suffix
expression, two controls and the staged packet integration. The
switch to a borrowed byte interval avoids building a vector of lines.

The next payload in SEAMS.tsv is owned by exact-delivery. The checked
faults.lsrk and oracle/adapter/fault_packet.rs copies still match
their owner byte for byte. Its README retains payloads in Rust slots.
Keep that seam open in NEEDS.md and use the unchanged provider for
table selection and resolution until the decoded rows are available.

## Migration list

See [release/research.md](release/research.md) for all 48 commands,
the controls and mutation rerun. The new storage interval belongs
to the command. WorkspacePolicy and CompileSession remain with
contract. The inventory regression persists outside the file walk.

## Admission site map

See [the admission study](admission/research.md) for the map controls,
generated collections, retained precondition checks and the two
regressions. The 16:25 Pacific sync found the same compiler, host
protocols and group assignments. No new shared request was present.

## Guidance selection

See [the admission study](admission/research.md) for the complete
host table, order checks and regressions. No table copy is maintained
by hand in the CLI. The native implementation comes from host/macos.

## Fix file storage

The [fix study](fix/research.md) compares both the row projections
and the complete handler. The copied name survives canonicalization
and remains distinct from the identity used for grouping. A 16 MiB
Wasm case now checks a byte that ordinary path lengths never set.

## Requested edits

K retains the original edit ordinals and binds each path once.
The [paired measurements](fix/research.md) show a scheduling
regression. The other three comparisons remain unresolved.

## Edit results

K checks the number of edit results against the fully bound list
and indexes each outcome for projection. The [five workloads](fix/research.md)
remain unresolved, including a large row slowdown at the median.

## Fix model completion

The [fix study](fix/research.md) covers the item and outcome stores,
reason and revision bytes, row views, counters and Value constructor
stream. All seven projections agree on the generated inputs. K uses
the unchanged base JSON reader and the existing CLI byte writers.
The model adapter maps constructors and typed loans. The separate
input controller still relies on Rust for serde compatibility. The
envelope benchmark regressed. No adoption or language proposal follows.

## Diagnostic compatibility

The [fix comparison](fix/research.md) records the decoded-key scan,
positional records, error formatting and the cost of the fallback.
The invalid-record handler regresses. The two other timing intervals
cross zero. No adoption or performance parity is claimed.

## Release processes with invocation on 3214567e

[observed] The [paired run](oracle/process.json) covers all eight
requests on both workspace release binaries with ThinLTO. It includes
the new process controller and fix code. The binary launcher itself
was still Rust. The stock binary is 58,092,624 bytes. The adapter is
59,120,272 bytes. Each request includes --json. Exit status, stderr
and stdout agreed in all 376 executions after replacing only elapsed
milliseconds. Each request includes 15 alternating triples with an
independent Rust control and 10,000 paired bootstrap resamples.

| Request | Rust ms | K ms | Paired change, % [95% interval] | Control, % [95% interval] | Peak bytes, Rust / K / control |
|---|---:|---:|---:|---:|---:|
| help | 8.68 | 15.13 | +15.6 [+2.8, +92.0] | +2.6 [-15.4, +9.9] | 8,912,896 / 9,289,728 / 8,912,896 |
| help build | 15.15 | 16.80 | -6.6 [-24.7, +43.7] | -0.9 [-34.1, +53.3] | 8,765,440 / 9,289,728 / 8,749,056 |
| --version | 8.85 | 9.38 | +7.1 [-3.0, +15.7] | +2.0 [-7.6, +11.7] | 8,699,904 / 9,043,968 / 8,667,136 |
| hepl | 22.67 | 23.09 | -2.3 [-19.3, +34.9] | -16.0 [-39.5, -7.0] | 8,732,672 / 9,076,736 / 8,732,672 |
| ops help | 29.19 | 26.88 | +0.2 [-21.1, +69.8] | +3.6 [-41.1, +87.1] | 9,240,576 / 9,617,408 / 9,224,192 |
| ops | 45.67 | 56.32 | +29.8 [-22.6, +46.5] | +0.8 [-22.1, +56.1] | 22,085,632 / 18,219,008 / 22,134,784 |
| explain | 26.67 | 33.27 | +33.4 [+0.6, +64.9] | +8.8 [-21.5, +87.4] | 9,142,272 / 9,551,872 / 9,093,120 |
| explain cli.unknown-verb | 37.55 | 29.20 | -13.7 [-47.5, +57.0] | -22.3 [-58.4, +43.3] | 8,994,816 / 9,437,184 / 8,978,432 |

[inferred] The help and general explanation intervals indicate
regressions. The other six do not establish parity. In particular the
second Rust process for the misspelling was faster than the first,
and the workload order and concurrent builds could affect the result.
Keep Rust and measure again under controlled load before adoption.
The full operation listing lowers peak RSS while its timing is unresolved.

## Launch

The [launch comparison](launch/research.md) covers process entry,
session startup, tool search and static web. The isolated oracle uses
a session double, a test executable and an installer double. The joined
Cargo build uses the actual providers. Static web parsing regresses.
Startup and session timings are inconclusive. Keep shipping Rust.

## Feedback

The [redaction study](feedback/research.md) includes all shared
fixture inputs. The isolated K adapter was faster on this mix.
No result yet establishes end-to-end performance for the handler.

The [structural summary](feedback/research.md) still borrows the
Rust Contract parser's component counts. The K syntax checkout
does not export the full cs_parse entry. The end-to-end summary
time regressed. Both isolated measurements include the adapter.

The [workspace study](feedback/research.md) shows a digest regression
against sha2. K now owns the configuration codec and map.

[Session measurements](feedback/research.md) show faster UTC
formatting. The complete rolling log update is inconclusive and
does not establish parity.

The [audit and action study](feedback/research.md) includes the file
and Git costs in the audit. The action microbenchmark isolates only
selection. Its terminal stand-ins cannot evaluate handler speed.
Actions and the command exit hook matched all isolated traces.

## Feedback integration and language questions

[The feedback study](feedback/research.md) covers the owned state,
the synthetic host, individual regressions and the fresh paired
comparisons after outcome formatting. A K effect loop using an
outstanding request caught stale completions. Repeated string
projection in the adapter still obscures the cost of command logic.
A direct buffer comparison without those copies would answer a
different question. Keep allocation and conversion on the primary
path. A second pass should profile parsing, hashing and projection
in the integrated executable and repeat the same inputs under
shipping optimization. The branch does not establish parity.

### Sub-RFC for typed effect results at the ABI

Question for the compiler team. Can generated adapters expose a
checked discriminant and its associated response fields together?
The feedback controller currently asks Rust to keep the operation
and payload loans synchronized across integer return codes. Local
settings and submission each need a guard for a completion from a
different action. Preserve those runtime guards across ABI calls.
Try a generated enum view on the same buffer with no allocation,
exhaustive handling and explicit short-output errors. Reject the
change if a view can survive a second write to the loan or add a
copy. Compare optimized command dispatch, binary size and retained
memory before proposing adoption. This is a local draft. The lane
excludes reviewers, so no panel has evaluated it.

## Catalog join with the 007 TOML reader

The joined native build initially stopped at base_toml_position.
Lean could not certify no_alloc across the text import. As for the
reader, oracle/diag_reader.py now assembles the reachable private
callees in the scratch renderer. It leaves the shared source,
vendored copies and certification clauses intact. The pre-dev join
passed with 10,350 approved and 5,356 residual sites on each target.

## Optional catalog fields

In the first joined 007 run the Rust table had 23 engine verbs.
The adapter reported 52. session_rows_take_the_hosts_they_list
failed at hosts.rs:90 and the fixture comparison additionally
reported cli.host-unsupported. The new reader stores the root child
count at event word 8. The inherited emitter read that count for
absent boolean fields. The temporary joint driver used a K default
for required, positional, engine and host_optional. Catalog now
handles absent children in xcli_bg_bit. On integration of 2eb275736a
I removed the rewrite and its local helper. The assembled K source
was byte-identical before and after removal.

Both Unix and non-Unix table declarations now match the complete
Rust captures, 126,177 and 126,323 bytes with 23 engine verbs each.
The integration driver now checks both before running Cargo against
the adapter. This comparison does not cover every invalid TOML input.

## Dev server request path

[The dev study](dev/research.md) records the repeated-capture difference
in the vendored location provider, file and HTTP comparisons, mutations
and paired timings. The file mix is inconclusive and the writer remains
slower. The call to the static web builder still needs an Exact3
provider. The adapter tests a Unix host. Keep Rust in place.

## Development command

The [dev study](dev/research.md) now includes the interactive and
single-run controllers, the bundle reader and simulator selection.
The device ranker comes from apple/tool/devices. Selection through
the framed ABI is slower than the Rust call on four devices.

## Provider joins

The [dev study](dev/research.md) describes the Apple device modules
now active in the CLI adapter and a separate four-case web handoff.
The real web publication controller can consume a prepared table
but lacks a producer for that table at the CLI boundary. Live web
builds still use Rust. The Mac build and watch list are also Rust
providers. No imitation of a successful device build is installed
in the CLI.

## Admission transfer review

The admission group asked for the values between compilation, engine
linking and the host refusal callbacks. A plan alone cannot describe
which link policy ran or whether missing bindings had already been
reported. The three companion records in shared/cli_transfers.lsrk
retain the original plan layout. The compiler still owns all graph
and source handles. Check owns the link policy and borrows the sorted
missing counts or the error. It captures engine acceptance and the
finding prefix before host callbacks. The platform codes in EXPORTS.md
now distinguish the four tuple-producing cases from strict checks
without a host and independent web validation.

These declarations give a consumer field names, widths and lifetimes.
The import probe tests every field through two modules. The probe
cannot verify that a provider publishes a real graph or that admission
uses one. SEAMS.tsv keeps those contracts published until a consumer
lands. No file moves up the ladder on a declaration alone.
