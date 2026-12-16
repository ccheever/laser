# Experimental comparison

The first slice uses caller storage and no heap in K. The native harness
links the unmodified crate and the generated ABI. The linker executables
came from the Rust toolchain via a local PATH entry. Clang initially
reported `invalid linker name in argument '-fuse-ld=lld'` and then
`unable to execute command: posix_spawn failed: No such file or directory`
for the versioned Wasm linker. The script supplies that alias under scratch.

Baseline rule chosen before measurement. Compare repeated matched calls on
resident input, one optimized pair, retaining both samples
and checking output. Report process peak RSS and elapsed time without a
production parity claim. No host callbacks in this comparison.
The direct dash test matched 7168 inputs. Lean approved 14 of 14 sites on both widths. Baseline workload is validating one encoded path with dashes. Direct u32_to_f32 failed with pilot=Err("Trap(Unsupported(\"binary operand type mismatch\"))") and both native arms returned false. Explicit widening through f64 fixed it.

## Vector replay

The vendored base text snapshot is identified by its original commit
in vendor/base/snapshot. It replaces local UTF-8 validation. Its Unicode
tables increase the Wasm size, and its two tests contribute to the totals.
The harvest includes only operations listed in evidence.json. Rust test
helpers run against the stock implementation. This initial run predates the integration adapter.
Harness bring-up failures included `expected item after doc comment`,
`cannot find struct, variant or union type Row`, `use of undeclared type Dynamic`
and `requires panic strategy abort`. Trimming at a declaration boundary,
importing the two types and matching the release panic strategy fixed them.
The path mutation helper now replays 162 Rust results. The test-only K rewrite walks UTF-8 bytes and locates arc flags even without a separator. All three mutation variants were detected.

Compiler update dc92ac9b permits importing flat integer records in native
code. The join still serves Wasm and functions passing records between
files. There are no duplicate declarations to remove.

The second check matched 520 vectors including six catalogues from real
fixtures and two refusals. Rust supplies lowered records. K constructs
catalogue bytes and indices, expands compact paths, estimates lengths
and handles wire I/O. The 16 mutants each failed a replay or private test.
Serde and detailed diagnostic payloads remain Rust.

The integrated check at dc92ac9b passed 33 vector tests (two ignored)
and 17 SDUI host tests with the Rust record functions and catalogue
builder replaced. Six additional refused encodings compare byte-exact
messages. The three-arm replay now runs 526 vectors and rejects 17
mutations. The overflow vectors omit unused tails following counts.
The adapter materializes record tapes on both sides. It proves the
forwarding boundary and makes no integrated performance claim.

The base decimal code is vendored unmodified from the same tree as
base/text. SVG numeric tokens are parsed directly into single precision.
The private helpers for view box, aspect, length and dashes are extracted
verbatim from the Rust source by prepare.py for harvesting.

The lowering slice now compares 602 string inputs plus eight numeric
casts. The Rust adapter passed all active crate and host tests. As with
the rest of lower.rs, the plan traversal supplying these values remains
an open dependency. The base number test contributes to the 105 tests.

The corpus now includes both workspace-boundary test files. The host
executes Cargo and filesystem queries. The harvester intercepts the
typed package lists, paths, graph IDs and filesystem observations,
normalizes the workspace prefix and numbers the package IDs. The normal
edge flag is extracted from the Cargo dep_kinds array. K checks the
closures, direct dependencies and path predicates. This is test support.
Linking the host serde_json artifact first failed with "Can't find section
.llvmbc". The harness now selects the optimized target artifact.
The first replay failed 104/107 with pilot=Ok(0) on vectors 1128,
1140 and 1152. A two-string reduction showed variable-needle eq_at
gave true for exact-vector vs exact-kernel. Using base_compare fixed
all five individual failures. Details in the lane's BLOCKERS.md.

After merging c1d03708 the libraries build separately from any harness
input. The path reader is vendored from svg-parse d24040ac. It supplies
the parser, numeric lexer, affine math, colour primitives and cubic
conversion. The two predicates in vendor/svg/predicates.lsrk are copied
verbatim from svg-parse/color.lsrk so this subset needs no generated
role table. Base snapshot 002 replaces the unnumbered text and number
files. Its three regression tests stay in oracle/base.lsrk.

An audit for WORKAROUNDS.md issue 01 found an earlier variable needle
in vector_contains. The original Swift negative control was too short
to detect it. New controls replace each individual guard with the same
number of underscores. A same-length negative input also runs in Pilot.
An intermediate template build reported "LSR0002 expected parameter
name" for out. The parameter is now dest. An in-progress check failed
with "unexpected EOF while looking for matching" when its shell script
changed under it. The complete rerun uses the new script.

The initial px mutation matched an earlier vendored SVG length helper
after the join order changed. All 111 tests passed that mutant. The
new mutation identifies the full suffix condition in vector_length.
The rerun rejected all 30 mutations on the 1,189-vector version.
New code uses the private Rust geometry method unchanged in a probe
with the same length and property maps. The method was extracted via
declaration boundaries. An initial K build reported “vector_shape
mutates points” because the wire decoder used that name already.
The new entry point is vector_lower_shape.

## Verification and sample at dc92ac9b

The final joined check compared 1,356 vectors in 125 tests on each of
native, sanitizer, Pilot and Wasm. Each width had 2,849 Lean approvals
and 760 residual sites. The 38 mutations all failed. The ABI run checked
7,168 dash budgets, 20,000 altered wire buffers and 12,278 successful
canonical re-encodings plus the Swift source checks. The original 33
active vector tests and 17 exact-sdui-host tests passed. One ignored
test needs CoreGraphics. The other prints sites for an external harness.
The shape suite includes the twelve arc inputs from the lowering tests
and the compact unit ellipse. It does not replay every plan limit.
Independent library builds also passed without the reference tree.

The plan snapshot in this checkout supplies byte readers, entry checks
and a string pool. This port uses no K plan traversal yet. Contract
compilation, expression evaluation, theme lookup, inherited paints,
region reasons and the dynamic row map remain upstream of the K
catalogue call. The adapter keeps the Serialize derives. No serde
replacement or end-to-end closure over the build pipeline is claimed.

One run of `./check.sh bench` validated one resident encoded dashed path.
The two processes each asserted 100,000 successful calls. The RSS figures
are process peaks and include runtime costs. This single sample on a
shared host does not estimate a stable ratio.

```
Validate one dashed vector path
rust 100000 calls 25098618 ns
rust peak RSS 2656 KiB
k 100000 calls 20197826 ns
k peak RSS 2700 KiB
```

A branch-wide whitespace check reported “new blank line at EOF” for
vendor/svg/common.lsrk, named.lsrk and syntax.lsrk. All three match
svg-parse/vendor/color at d24040ac byte for byte. They retain those
lines to satisfy the unchanged snapshot rule. The rest of the diff
passes the whitespace check.

## Compiler 378c10b8 and plan inputs

The former variable-needle failure now passes its small reproducer.
The Swift guard uses eq_at with a checked offset and a parameter as the
needle. The 84 Swift vectors include byte substitutions at every position,
an invalid UTF-8 suffix and empty input. A separate ABI check reads the real
Swift source. The 37 sampled Swift changes and one UTF-8 change were refused.
The joined module checks for duplicate names before compiler invocation.

plan.lsrk supplies a local exact-plan subset using its literal instruction
tags, Return and the SVG node tag. Nothing is extracted at library build
time. The original traversal still supplies region ancestry, theme and
binding lookup, inherited values, custom seeds and diagnostic messages.
The first stable sibling sort failed Lean cutpoint checking in vector_sort.
Splitting the pass, merge and output copy kept the same site ordering and
allowed verification on both widths. Eight actual plan tables and 1,287
expression inputs exercise the new path. The row test covers reuse, three
independent channels, last legal index and a single published refusal.

With rustc 1.100.1, 2,735 vectors ran in 242 tests on each native arm
and Wasm. Lean approved 4,298 sites with 818 residual per width including
the harness. All 42 named faults failed tests. The integrated totals
remain 33 active tests plus 17 dependent tests with two ignored. The
bench samples above predate this compiler and concern the unchanged
dash validation path.

## Archive audit with compiler 378c10b8

The shared implementation in vendor/libm comes from base/libm at
95645d51d. The vector length accumulator now calls base_hypotf. The
local SVG bridge and arc conversion use the matching binary64 calls.
The prior platform vectors failed geometry replay. Two answers changed
when the pinned Rust reference switched to libm 0.2.16. On this host,
25 of 2,860 scalar results differed from std, each by one ULP. Per-call
counts and maximum distances are recorded in evidence.json. Numeric
NaNs compare by class, while raw wire bytes retain their payloads.
The reference build first failed with E0277 when a checked conversion
enclosed a range. It now checks the upper bound before iteration.

The sampler includes all 14 local implementation and data files, with
166 faults, 129 refusals, 37 survivors and no timeouts across the
recorded development runs. The private tests cover token splitting,
whitespace, Boolean bytecode, plan storage, wire and catalogue
refusals, size precedence, exact coordinate limits, short geometry
prefixes, SVG radius scaling and angle clamps. The complete shape
capacity test is selected by running oracle/mutate.py with just
the shape family. The combined family sweep remains in the sample
table. See mutation-survivors.tsv for the redundant assignments,
extra merge passes and equivalent shape refusal.

A focused replay exposed a missing boundary in the initial follow-up.
With 27 destination words a missing capacity guard still produced
the expected refusal from the next call. With eight words the mutated
program attempts to slice at 27. The new case catches it. A shared
loan held across an edit in the compact geometry test gave LSR1003.
Limiting each borrow to one call fixed it. The scaled arc test checks
the intermediate radius as well as the number of segments. A first
attempt to repeat a seed mutation replaced letters inside vector_utf8.
Replacing the operator alone produced a test failure.

The final archive at 3e37beb67 ran all 2,735 Rust vectors in 254 tests
per native arm and on Wasm. Lean approved 4,561 sites with 854 residual
on each width. All 42 named mutations produced test failures. The 33
active vector tests and 17 host tests passed with two original ignores.
For the new sample set, 30 focused mutations failed tests after adding
the missing cases. The remaining polyline refusal has the same published
result and is documented in mutation-survivors.tsv. The counts in
oracle/kmutate.tsv describe the sampled runs before follow-up.

## Independent audit follow-up on 2f0700f0

The reference plan generator used a release build of the lowering
test to locate libraries. Its dev dependencies included the core engine.
Requesting the three libraries directly and reading Cargo messages
reduced the reference dev build to 1 min 32 s in an empty Linux target
directory. The original lowering and engine-dependent tests still run
in the separate overlay. The test-profile build of exact-vector took
1 min 36 s. These are observations on a shared machine.

The dynamic row count is wider than a row index. A check at 65,535
cannot distinguish a masked comparison. Exercising 65,536 checks both
the first failure and its repeated form and guards against publishing a
slot on either one. Width and miter neighbors are now in the Rust
harvest, so the rejection tests run in K before the native generator.
Swift guard searches compare bounded slices. Shared base and libm files
match snapshot 006 in both build modes.

The generated wire run compared one million inputs and produced 474,900
canonical re-encodings. Seven grammar readers each ran another million
cases. The original module supplies private reference readers and the
SVG parser supplies matrix and path results. A supplemental comparison
runs in the overlay at the private string-length entry, at template
successes and failures and through record decoding. Requiring separate
witnesses for the two vector_length call sites prevents the shape caller
from concealing a skipped string conversion. The 22 locations are
pinned to the scratch overlay of this Rust revision.

A single sample of 100,000 dashed-path validations took 14,042,721 ns in
Rust and 11,202,119 ns in K. The process peaks were 11,896 and 11,920 KiB.

## Audit F1–F4 and compiler update 5

The size-only integration test passed when all four coordinates of
a line were zeroed. The new verifier, given that witness alone, refused
the run with UNDETECTED BYPASS. The reference geometry for the new
input was Move(1.25, -2.5) then Line(37.0, 8.75). The comparison passed
on the original overlay and failed by name with exit 101 when the
line conversion returned zero. All 23 skips had named failures. The
original tests caught 19. The four supplemental witnesses cover the
line, runtime decoder and two template entries. The earlier trace-only
claim for the shape conversion was too strong.

The segment guard now runs on actual Rust encoding results for
65,534 through 65,537 segments. Three more mutations required tests
of a bad verb, invalid label bytes and the final u32 size boundary.
The last case uses the writer's actual size check with a synthetic
counter. There was no 4 GiB allocation. Repeating the sample rejected
all 12 encoder mutations. The new region diagnostic vectors cover
five argument tests and three folding budget cases. The tests reuse
the compiler and the original operand descriptions. Engine and style
snapshots remain outside this K graph.

The SVG subset is from 49a000de2 and supplies the trigonometry used
by arc conversion. The platform math comparison found a maximum of
one ULP with no class mismatches. Compiler update 5 approved 4,760
of 5,647 sites on both widths. The other checks run at runtime.
All 269 tests passed on the native arms and Wasm with 2,873 vectors.
The 51 named mutations each produced an actual failed test.
The repeated workspace comparison uses independent files and verifies
old bytes before reuse. The dev libraries and release artifacts still
come from Cargo messages.

For 100,000 dashed-path checks, Rust took 21,239,765 ns and K took
11,156,226 ns. Peak process RSS was 11,952 KiB for Rust and 11,816
KiB for K. This is a single shared-host sample.

## Update 6 on 335a4d45

K sorts indices over typed rows, collapses duplicate bindings to the
last declaration, retains source order for region reasons and locates
equal ranges by binary search. The encoder accepts a typed header and
paint rows. K packs the label, formats failures and assembles the
catalogue from source and diagnostic headers. The host still traverses
the plan, evaluates styles and implements generic serde dispatch.

The comparison adds one million bit-preserving binding rows and
geometry numbers, including both zeros, infinities, NaN and subnormals.
It checks 31,250 stable and last-wins indices against BTreeMap. Four
live snapshots feed the first K replay of the style oracle. The tests
also cover 128 site and paint witnesses, five over-limit diagnostics,
486 accepted folds across 23 families and a missing-family control.
The first integration attempt exposed a missing shared borrow for the
generated header and a stale map type in the line probe. The new probe
loads the same fixture into the K index.

A clean source archive at 59c711ff9 passed 3,057 Rust vectors,
288 tests on the three native arms and Wasm, and 61 named mutations.
Lean approved 5,107 sites on each width and retained 1,014 checks.
The integrated tests passed 33 original cases, 2 supplemental
cases and 17 dependent cases. All 28 instrumented bypasses failed
a test, including 5 that required a supplemental comparison.
The file sampler refused 181 of 188 changes with 7 documented
equivalences and zero timeouts. Per-file pins are in oracle/kmutate.tsv.
A plus sign marks a sample spanning the Update 4 to Update 5 switch.

Platform math differed from the libm reference on 65,364 of 7,621,857
scalar outputs with a maximum of 1 ULP and 0 class mismatches.
For 100,000 dashed-path validations, Rust took 26,464,976 ns at 12,044 KiB peak RSS
and K took 17,124,775 ns at 11,992 KiB. This is one shared Linux host
sample and covers only the named operation.
