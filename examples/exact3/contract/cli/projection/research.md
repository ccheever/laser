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

* [Base snapshot 007](vendor/base) supplies scalar decoding, validation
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
approved 669 of 1,156 native lexer sites and 684 of 1,198 sites in
the wasm verifier.

The authored cases cover the 47 step tags and all 24 expression tags,
nested patterns, property forms, numeric exponent boundaries, signed
history and response escaping.

[The three-arm replay](evidence.json) passes 220 tests, including
46 quote cases, 75 JSON pairs, 80 compiled or synthetic plans, 16
alias cases, one dynamic byte comparison test and two dependency checks.
The replay now checks bounds before comparing dynamic needles and
exercises mismatches, empty needles and invalid offsets. Native optimized, forced-check
sanitizers and Pilot agree. Both production builds have 1,432 of 2,518
sites approved by Lean. The other 1,086 sites retain runtime checks.
Large fixed arrays in the test-only replay helper failed a separate
Lean cutpoint experiment. The wasm runner invokes the certified
production ABI directly. It checks 3,405 calls, including misshapen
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

The [supplementary run](oracle/bench.json) compares 40 cases around
320 alias hops, 64 levels and 65,536 derive charges. The first 20
cases in an earlier run lacked a positive witness for the depth cutoff.
An initial K depth test returned zero even below the limit. The owner
had no visible frame. Keep the ownerless inputs and add 14 with a
visible owner. Six further cases end in a non-prop leaf to exercise
63, 64 and 65 levels without a component argument. Check exact and excessive depth in both modes. The
[limits tests](oracle/limits.lsrk) also build binary trees of 65,535,
65,536 and 65,537 derives for settled and unsettled bodies on all
three K builds. These tests run separately from the vector replay.

The [audit response](AUDIT-RESPONSE.md) describes guards that the
first sample missed, including the one-element subject rule, slot
regions and empty name suffixes. Direct comparisons now cover a
million generated ASTs per writer. The adapter must publish K's answer
even if the Rust answer would have the same bytes.

The first mutation sample exposed weak checks for aliases, locals,
names with a single colon and insufficient output space. The added
vectors and direct calls refuse those changes. The audited sweep retained
the pinned 50 changes for the five writer sources with unchanged
writer vectors. [That record](oracle/writer-sweep.json) includes the
SHA-256 of each source and both sets of writer vectors. The expanded
sweep samples 20 changes per affected module. The first pass found
five additional non-equivalent survivors. The new tests exercise a
wrong constructor, invalid views, stale argument reuse, missing type
rows and malformed component references. See the [survivor ledger](mutation-survivors.tsv).
On compiler 3214567e, the rerun rejected 18 of 20 alias changes,
19 of 20 evaluator changes and all 20 resolver changes. On compiler
335a4d45, 49 of the 50 writer changes were rejected. All four
survivors preserve the result under the documented preconditions.
Eight separately rebuilt faults, including the six audit survivors,
failed by producing an answer different from the control.

All 16 individual zero-result bypasses break a wasm assertion. A private native build with the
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
| Login, integrated | 3.075 | 1.368–7.154 | 1.004 | 2,646 / 11,239 |
| Badge, integrated | 1.648 | 0.915–4.715 | 1.004 | 3,042 / 7,176 |
| Login, prepared | 1.776 | 0.262–16.715 | 0.999 | 2,646 / 1,331 |
| Badge, prepared | 0.998 | 0.955–3.494 | 0.990 | 2,706 / 5,254 |

The [full driver](evidence.json) measured integrated medians of 3.060
and 1.618 on the same code. The two runs overlapped on a shared host.
The Rust control spread for integrated login reached 0.193–4.178 in
the repeat. The prepared Badge result excludes conversion. Both
integrated paths copy and pack their input. The harness records each
successful native writer destination in thread-local storage, including
during timing. The independent second comparison is outside the timed
regions.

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

This is the author's assessment. The coordinator supplied the independent
audit addressed here. The lane brief bars convening additional reviewers
and running remote commands. Astra 6.3, Fable and Neon seats remain open.
No adoption or independent review of these changes is claimed.

## Integration

The adapter run of tests/it attempted 1,413 cases before and including
the small-stack abort. The continuation attempted the other 515.
The sets were disjoint and their union matched the 1,928 names from
Cargo's list. Both runs have the same inventory. A follow-up check on
the two logs also refused a copy missing the expected-panic case. The
driver now enforces this check when it resumes an aborted binary.
The 41 declaration tests also passed in two focused runs. The
[combined binary](oracle/joint.json) linked laser_cs_lex, laser_cs_scan_raw
and both K JSON writers. Its build passed Lean with 1,899 of 3,291
sites approved. The seven separate limits tests passed on all three
builds, including two dependency tests shared with the replay.
Do not add focused counts to the full total. The compiled-components target
passed 32. On 80 plans the native harness tried 790 node/use pairs and
read 263 mounted test ID results. It compared 474 known values and 55
unknown results on the bindings.

The development library of exact-core-engine passed 94 with four
ignored. Its full suite fails to compile the unchanged body.expr
fixture at line 1. E0063 reports the missing clipboard field in Links.
The field appears in engine/core-plan/src/lib.rs at line 122. The
fixture is identical in the original and scratch workspaces. A byte
comparison covered all 382 files under contract/cli/tests and 68 files
under engine/core-link/tests in the staged workspace. The
declaration executable linked three K writer symbols, the engine
library test linked seven view symbols, and the original tests/it
executable linked no projection symbols.

The complete adapter run recorded 2,274 passes and 117 named
failures. Unchanged Rust had 2,275 passes and 116 named failures.
Each had two ignored tests and one abort in
`stack_depth::deep_whens_fit_a_small_stack`. Removing only
`compile_cost` from the adapter's list gives the control's ordered
failure list, including 34 failures after resumption. Five targets
failed on both trees. The it binary overflowed its small stack,
llp1248_wave1 reported a syntax error in the Shop module, pages
reported a wire hash mismatch, ported reported plan and omission
differences, and vnext reported style refusals and formatting drift.
An early combined run emitted E0463 during doctests. The final driver
serializes Cargo invocations and both doctest targets completed.

### Notes instruction budget

The full adapter run printed `34293422 instructions exceed 33762858`
for apps/notes/app.contract. The control passed. Both builds use
the original test and threshold. I reran the two executables from
Cargo's logs with `--test-threads=1 --exact compile_cost --nocapture`,
alternating which went first. Each cell below gives the minimum of
the test's five warm, single-compilation instruction counts.

| Round | First | Adapter workspace | Rust control |
|---|---|---:|---:|
| 1 | Adapter | 34,734,413 | 34,176,410 |
| 2 | Rust | 34,627,600 | 33,635,349 |
| 3 | Adapter | 35,021,089 | 34,127,469 |
| 4 | Rust | 34,541,229 | 34,660,953 |
| 5 | Adapter | 34,031,506 | 34,025,533 |
| 6 | Rust | 34,869,010 | 33,443,128 |

The adapter workspace exceeded the limit in all six repeats. Rust
exceeded it in four. Neither compile_cost executable contained a
`laser_cli_` text symbol in the nm listing. The builds also use
different workspace paths. These runs cannot isolate the cause of
the difference. Keep the adapter-only failure in the full driver
result. Rung 3 remains blocked. Full logs live in the scratch directory
named in the README, including cost-audit.json for these repeats.

The repository check passed the budgets, cap tests and issue format,
then printed `LLP references and metadata:
spawnSync python3 ETIMEDOUT` and `Gate exceeded its 60-second budget.`
Running each component separately passed all seven budget categories,
22 cap tests, issue formatting and reference validation (337 docs,
2,288 references, zero errors or unchecked references).

The unmodified direct dependent exact-agent-mcp passed all 19 tests.
The separate full check retains the failing exits for both contract
runs, their continuations and the full engine build. The full check
and bench used the same production K sources and committed corpus. No shared source
or reference test changed.
