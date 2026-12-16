# Contract projection in Laser K

| Type | Status | Systems | Author | Date |
|---|---|---|---|---|
| Research | Draft | Exact3, contract CLI | Codex | 2026-12-15 |

This group contributes to [the parallel port study](../../../../../llp/0042-parallel-exact3-port.research.md).
The experiment asks whether a K reader can replace the mounted-use
resolver and produce both driver JSON formats from a borrowed syntax
store. Keep shipping Rust. The differential results support the three
source rows and replay of the test file. The full integration suite
fails. Both integrated median times are higher in K.

## Ownership and ergonomics

K owns the order of mounted uses, the caller and declaration arm walk,
the alias and constructor stack, constant evaluation, selection of test
IDs, output byte order and all string and number formatting. Each call
has a single publication point. K chooses the logical allocation within
the loans. The caller grows backing on request. The adapter converts
plan and syntax representations, lends source locations and reboxes
published values. A Rust iterator over the packed output is eager about
resolution. Rust's original iterator builds its index lazily and keeps
it across calls. Measure that difference on repeated enumerations.

The CLI schema provides CliUseFrame, CliEnclosingArm and CliStoreRow
through native record imports. A shared type is declared once. The
private evaluator saves a nested CeFrame and lends its arena to the
walk. The [join](oracle/join.py) keeps those helpers in one module.
The two variable-size view types use slice arguments and a flat
recording at the host boundary. The site ID returned by K selects
the path and spans from the existing source map.

The following dependencies are unchanged copies.

* [Base snapshot 006](vendor/base) supplies scalar decoding, validation
  and decimal display. The local JSON string writer has separate driver
  and response escape conventions. A test regenerates the [loader
  Unicode table](vendor/loader/unicode.lsrk) with the pinned rustc.
* [The syntax schema](vendor/syntax/shared.lsrk) fixes tag and field
  order for the writer. [The CLI schema](../shared.lsrk) fixes the
  store envelope. The adapter maps variants field by field. The K
  layouts choose all labels, omission, quoting and formatting.
* The [syntax lexer](vendor/syntax/lex) and its adapter are copied
  from the syntax group. Base radix supplies number conversion.
  The [combined build](oracle/joint.py) includes base only once.
  This dependency serves the test file and earns no source rows here.
* [The core evaluator](vendor/core_eval) supplies bytecode decoding,
  lowering, expression operations, decimal helpers and value traversal.
  The join takes ce_frame and CE_WORDS from lib and CE_CALLBACK_WORDS
  from callback. The local scope denies state and service reads,
  permits only ToString calls, slices frames and charges derive budgets.
  No platform transcendental function is required.

## Correctness

[The vectors](oracle) capture all 41 declaration tests, including
173 parser calls. Of those, 59 yield declarations for both writers.
The other 114 fail before projection. Each raw source now runs through
the K lexer. Compare its raw and cooked token stream to Rust, including
decoded bytes, numeric bits, spans and errors. Run the unchanged Rust
grammar on that stream, then compare either the launch and test trees
or every diagnostic in order with ID, message and location. This covers
the declaration inputs without claiming the [step parser](../../syntax/GROUPS.tsv).
All 173 lexer tests passed on three builds. The wasm checker accepted
all 173 recordings and rejected each corrupted token extent. Lean
approved 668 of 1,156 native lexer sites and 683 of 1,198 sites in
the wasm verifier.

The authored cases cover the 47 step tags and all 24 expression tags,
nested patterns, property forms, numeric exponent boundaries, signed
history and response escaping.

[The three-arm replay](evidence.json) passes 209 tests, including
46 quote cases, 75 JSON pairs, 74 compiled or synthetic plans, 11
alias cases, one dynamic byte comparison test and two dependency checks.
The replay now checks bounds before comparing dynamic needles and
exercises mismatches, empty needles and invalid offsets. Native optimized, forced-check
sanitizers and Pilot agree. Both production builds have 1,430 of 2,518
sites approved by Lean. The other 1,088 sites retain runtime checks.
Large fixed arrays in the test-only replay helper failed a separate
Lean cutpoint experiment. The wasm runner invokes the certified
production ABI directly. It checks 3,134 calls, including misshapen
records, exact and short buffers, invalid text and wrong use IDs.

Three native generators each run one million trials.

* Seed 51dea571 exercises both writers, quote modes and bytecode.
  It includes 124,944 malformed UTF-8 inputs and 351,948 unknown
  literals. Compare calculated NaNs by class and all other values
  byte for byte.
* Seed bb7b5482 exercises mounted programs, direct arguments, both
  alias lookups and test IDs. There are 173,628 alias hits.
* Seed 832875cc composes declaration fragments including malformed
  text. The two lexers agreed, including on 736,083 errors. This
  generator compares lexers. Full parser comparisons use the 173
  original inputs.

The [supplementary run](oracle/bench.json) compares 34 cases around
320 alias hops, 64 levels and 65,536 derive charges. The first 20
cases in an earlier run lacked a positive witness for the depth cutoff.
An initial K depth test returned zero even below the limit. The owner
had no visible frame. Keep the ownerless inputs and add 14 with a
visible owner. Check exact and excessive depth in both modes. The
[limits tests](oracle/limits.lsrk) also build binary trees of 65,535,
65,536 and 65,537 derives for settled and unsettled bodies on all
three K builds. These tests run separately from the vector replay.

The first mutation sample exposed weak checks for aliases, locals,
names with a single colon and insufficient output space. The added
vectors and direct calls refuse those changes. Ten mutations per local
implementation file with seed 1 give 78 refusals and two equivalent
[survivors](mutation-survivors.tsv). All 16 individual zero-result
bypasses break a wasm assertion. A private native build with the
same 16 early returns fails separately for every entry when enabled.
Its control passes with all bypasses disabled. This is a sample. It cannot establish
coverage of every possible fault or every dependency branch.

Two errors in early trials concerned the boundary between representations.
Opcode tags for Unit, None, List and Record differ from plan data tags.
K rewrites only the published value range. The plan data loader would
also reject IEEE infinities after a valid division. The adapter now
reconstructs the evaluator result without applying the data loader's
admission policy. The division case stays in the vectors.

## Timing and memory

The named comparisons use the login declaration and two Badge mounts.
Both baselines call the shipping Rust functions, with the same optimized
library and inputs as the oracle. Cargo release disables LTO on both
sides for standalone linking. K uses release O3. Each paired sample
times 512 owned outputs and drops after two warmups. Reverse the order
of the Rust controls around K on alternating samples. The interval is
the observed central 16 of 20 paired ratios. It describes spread on a
shared host and gives no statistical confidence bound.

[The first samples](oracle/baseline.txt) gave median integrated K/Rust
of 4.60 for login and 1.79 for Badge. The writer adapter now estimates
its first destination from the input store. Requested bytes for login
fell from 11,772 to 11,239. The timing change includes machine noise and
other port revisions. [The repeat](oracle/bench.json) separates reuse
of already packed inputs from conversion on each call.

| Workload | K/Rust median | Middle 80% | Rust control median | Requested bytes Rust / K |
|---|---:|---:|---:|---:|
| Login, integrated | 2.933 | 2.851–2.995 | 1.007 | 2,646 / 11,239 |
| Badge, integrated | 1.560 | 1.497–2.608 | 0.983 | 3,042 / 7,176 |
| Login, prepared | 1.725 | 0.619–3.564 | 0.901 | 2,646 / 1,331 |
| Badge, prepared | 0.962 | 0.928–0.996 | 1.002 | 2,706 / 5,254 |

The [full run](evidence.json) yielded integrated medians of 3.258 for
login and 1.613 for Badge. The prepared Badge comparison in that run
had a median of 0.966 and a central range of 0.702–1.017.
The prepared Badge result excludes conversion. The adapter still needs
the input copied and packed on both integrated paths. The control
spread for the second Rust run was 0.856–2.757 on integrated Badge
and 0.271–1.567 on prepared login. Contention affects both baselines.

The meter counts Rust allocator requests including reallocations.
K's inline arena storage (1,024 bytes per live arena), any C allocation
and peak resident memory are outside this counter. The prepared runs
exclude packing. The Badge run also reuses Rust's initialized index.
Neither comparison establishes parity. A separate profiling pass
should examine input copying, the cost of reconstructing each view,
per-binding scratch and repeated dispatch in the byte writer. An
upstream K store could avoid conversion. Test those ideas with the
same outputs, checks and lifetimes before changing the implementation.

## Language assessment

A bounded array served the constructor stack. Flat record imports
removed schema duplication. An arena reused across nodes avoided an
ownership error for loop-local allocation. Naming the editable tail
explicitly kept mutable borrows clear. The numeric layout bytecode
is harder to review than a Rust enum match. A library of typed field
layouts and validated shared rows is worth testing before a language
change. The present measurements do not isolate a compiler cost.
Update 6 supports shared nested records, some edit loans and private
function parameters. The production join also shares private constants
and helpers with the vendored evaluator. Keeping that join preserves
the shared schema and the caller-owned input lifetimes.
No language change or sub-RFC recommended in this pass.

This is the author's assessment. The lane brief prohibits independent
review and remote commands. Astra 6.3, Fable and Neon seats remain open.
No adoption or independent review is claimed.

## Integration

The adapter run of tests/it attempted 1,413 cases before and including
the small-stack abort. The continuation attempted the other 515.
The sets were disjoint and their union matched the 1,928 names from
Cargo's list. Both runs have the same inventory. A follow-up check on
the two logs also refused a copy missing the expected-panic case. The
driver now enforces this check when it resumes an aborted binary.
The 41 declaration tests also passed in two focused runs. The
[combined binary](oracle/joint.json) linked laser_cs_lex, laser_cs_scan_raw
and both K JSON writers. Its build passed Lean with 1,897 of 3,291
sites approved. The five separate limits tests passed on all three
builds, including two dependency tests shared with the replay.
Do not add focused counts to the full total. The compiled-components target
passed 32. On 74 plans the native harness tried 726 node/use pairs and
read 247 mounted test ID results. It compared 445 known values and 52
unknown results on the bindings.

The development library of exact-core-engine passed 94 with four
ignored. Its full suite fails to compile the unchanged body.expr
fixture at line 1. E0063 reports the missing clipboard field in Links.
The field appears in engine/core-plan/src/lib.rs at line 122. The
fixture is identical in the original and scratch workspaces. The
declaration executable linked three K writer symbols, the engine
library test linked seven view symbols, and the original tests/it
executable linked no projection symbols.

An early combined Rust run also emitted E0463 for contract_lower and
exact_plan_kernel_helpers during doctests. The final driver serializes
Cargo invocations. The separate Notes cost control printed
`33969710 instructions exceed 33762858`. The full adapter run printed
`34897241 instructions exceed 33762858`. Preserve the threshold and
the unmodified tests.

The complete adapter and control runs each recorded 2,274 passes,
117 named failures, two ignored and one abort in
`stack_depth::deep_whens_fit_a_small_stack`. The ordered failure lists
match, including 34 failures after resumption. Six targets fail on
both trees. compile_cost exceeds the Notes limit (the final unmodified
control measured 34,810,489 instructions), it aborts on a small stack,
llp1248_wave1 reports a syntax error in the Shop module, pages reports
a wire hash mismatch, ported reports plan and omission differences,
and vnext reports style refusals and formatting drift. The final
doctests completed on both sides. Full logs live under the scratch
directory named in the README. The evidence includes both commands
and the names of failing tests. Equal failure sets do not meet rung 3.

The latest repository check printed `LLP references and metadata:
spawnSync python3 ETIMEDOUT` and `Gate exceeded its 60-second budget.`
Running each component separately passed all seven budget categories,
22 cap tests, issue formatting and reference validation (328 docs,
2,169 references, zero errors or unchecked references).

The unmodified direct dependent exact-agent-mcp passed all 19 tests.
The separate full check retains the failing exits for both contract
runs, their continuations and the full engine build. The full check
and bench used the same production K sources and committed corpus. No shared source
or reference test changed.
