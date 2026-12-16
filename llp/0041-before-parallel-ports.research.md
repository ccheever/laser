# LLP 0041 — What to fix before parallel Exact3 ports

**Type:** Research
**Status:** Draft
**Systems:** Language, Compiler, Verification, Exact3, Interop
**Author:** Codex
**Date:** 2026-12-14
**Related:** LLP 0034, LLP 0035, LLP 0036, LLP 0037, LLP 0038, LLP 0039, LLP 0040

## Decision

[confirmed] On December 14, 2026 Charlie Cheever asked for a synthesis
of the porting work and reviewed, tested changes to K before the next
coordinated effort. Faster authoring, faster builds, native speed and
verifiability all matter. Shipping a replacement still requires evidence
of at least parity with optimized Rust on each primary workload.

[inferred] An unchecked assumption can silently change an answer
in every port. Fix the [cross-target width mismatch](0041.003-portable-width.rfc.md)
alongside the integer checks. This priority reflects risk.
No tuned Rust comparison in the shared box, Drift and music examples
below establishes replacement parity across all primary workloads. Start
with [constant evaluation](0041.000-constant-checks.rfc.md).
Then try [typed floating constants](0041.001-floating-constants.rfc.md)
and [import diagnostics](0041.002-sibling-diagnostics.rfc.md).
Each has a small reproducer, a narrow compiler boundary and a way to
disprove its value. Leave the host in place while work is experimental.
Do not call entire Rust modules ported on the strength of their kernels.

## What the ports taught us

[observed] [The inventory](0040-exact3-port.research.md#scope) at
d446a92f8d spans 7,269 Rust files, 2,773,725 physical lines and 308
nearest manifest directories. Five files are outside those directories.
A syntax walk found 100,542 bodies, including 24,840 plain tests.
Only 920 matched a conservative simple scalar signature filter.
The filter misses useful code. It also illustrates why counting
translated leaf functions cannot measure replacement progress.

[observed] [Fragment release](0035-exact3-release-port.research.md)
had to reserve the queue entry before retiring the last reference.
Reacquiring before drain, releasing a child during a callback and
canceling work all mattered. [Flex](0040-exact3-port.research.md#flex-distribution)
added a second constraint. Previously attempted work consumes
credits even if a later item fails. Reading an edited cursor after
a native trap disagreed with Pilot. The revised batch reports ordinary
rejections and overflow as values, reads progress on ordinary return
and discards unpublished storage on failure. An unexpected trap still
loses the exact charge.

[inferred] Write down who can publish, who can drop, which step spends
a credit, and which results survive refusal before splitting a subsystem.
A narrow borrowed view works for synchronous work. Keep owners and
generation checks with the caller across a yield. An owned arena of
destructible children, a persistent borrowed pointer or a zero-copy
script view across suspension requires separate lifetime evidence.
The [resource model](0034.001-resource-effects.rfc.md) and
[script boundary](0034.002-typed-ibex-modules.rfc.md) are relevant
to Ibex3 and Expose as well as Exact3.

[observed] [Graphemes](0036-exact3-graphemes.research.md) and
[writer ergonomics](0037-writing-k.research.md) exposed different
empty results, a terminator even for empty text, and refusal following
partial writes. [Verification trials](0039-verifying-k.research.md#results-on-2026-12-13)
found incorrect final cells and queue changes through direct tests.
The isolated stricter mode rejected seven additional cases.
A checked bound does not prove which values were written or whether
a scheduler will observe the right contents. The [mutable contents
study](0039.005-proving-mutable-contents.research.md) keeps those
questions separate.

[inferred] Keep Lean and forced-check runs, direct value oracles,
misuse tests, refusal and cancellation traces, and real host comparisons.
Check count, order, offsets, old data, references and errors, including
retries after failure. A reviewed proof of portable K cannot certify
native instructions, host resource accounting or ABI layout.
This matters especially for the low-level OS target.

[observed] [Shared box runs](0038-exact3-line-breaking.research.md#shared-box-runs)
cut the nested case by 11% versus shipping Rust in the longer repeat.
No comparison against tuned Rust cleared in either run. Small budgets
limited batching. The more recent [framework studies](0040-exact3-port.research.md)
found similar reversals in layout units, CSS parsing, grid masks, motion
and spring. Packing data or replacing a search often helps both
languages. Copying a row or issuing one call per item can dominate.
A caller-visible change to progress or error order invalidates a win.

[observed] In the [game](0040.001-game-workspace.research.md) the
repeated integrated Drift measurements regressed about 24% and 30%
even with faster standalone trigonometry. The frozen streaming music
experiment cut scheduler time by 58.52% against shipping Rust and
measured +13.74% against improved Rust with an interval spanning zero.
The 96 Wasm audio blocks matched. Android and x86 execution cannot be
inferred from those checks. The [decimal port](0040-exact3-port.research.md#decimal-input)
exchanged long-input heap activity for larger stack frames. The stock
long-input time fell, yet the Rust standard parser was much faster.
The original Rust package also optimizes Wasm footprint.

[inferred] Compare the equivalent algorithm in both languages, including
allocation, code size, stack, charge and integrated tail cost. Keep
assembly inspection, explicit layout and specialized library algorithms
available. Neither a general optimizer project nor a new multiply-high
intrinsic follows from these comparisons. The reciprocal ladder is one
credible demand for constant tables. First measure a generated helper
and the exact same arithmetic in Rust. More vector operations need an
actual shared hot loop and matching exceptional inputs.

## Authoring evidence

[observed] In the pre-music K example snapshot 157 declarations begin
with const. The [geometry](../examples/game/geometry.lsrk) and
[turn](../examples/game/turn.lsrk) files together have 30 local let
bindings annotated with a floating type and a numeric initializer.
These are text counts. A typed local is often the best home for a
single-use number. A named scale, limit or coefficient used by several
functions should not need repeated local declarations.

[observed] The pre-change K CLI accepted constants written as a u8
literal 256, a bool initialized by 7, a u32 initialized by −1 and a
checked maximum u32 plus one. The old evaluator in elaborate_expr.rs
masked every intermediate. A u32 constant shift used a six-bit count
mask while Pilot and C use five. The same compiler rejected
`const SCALE: f32=0.01` with LSR0114. See the single-return probes
in Laser-Exact3.ANQppM/language/{probe.sh,before}.

[observed] The [sibling module experiment](0040.001.000-native-record-imports.rfc.md)
tried to share GameSip. A public function inaccessible to K because
of its record signature was reported as missing. The scalar facade
was sufficient for the experiment. Importing a record by matching its
name to a local definition would lose nominal identity.

[inferred] Stable private helpers, explicit statuses and accurate
feedback make parallel work cheaper to correct. Preserve the existing
scalar and slice module surface for now. A new record ABI, generalized
ownership syntax, implicit row copy elision, broader claims about
verification and mandatory strict mode each need evidence outside
this study. Several callers construct wide records by hand. Try ordinary
constructors and measure materialization before designing field
projection syntax. A small change here must protect the
[subsecond incremental goal](0034-k-systems-architecture.research.md).
Test one-module edits and dependent builds separately. No existing
sample establishes a full Exact3 build time or a human productivity
advantage over Rust.

[observed] A second count found 11 zeroes, eight ones, three halves
and three twos among those 30 local bindings. Their names do not
justify a language change by themselves. A text scan of the Rust pin
found 471 one-line floating constants. Of these, 322 had a simple
decimal initializer. Excluding the four spellings above, 150 had at
least two other occurrences of their name in the same file, across
101 files. A name occurrence is not necessarily a use. See
Laser-Exact3.ANQppM/language/{stock.py,float.json}, including
FIELD in game/fixtures/greybox/src/lib.rs and CELL in
game/trials/compare/src/forest/grove.rs. The case for a trial rests on
those domain parameters and the direct port failure. Neither count
establishes authoring throughput.

[observed] The native pre-change probes in language/before.values
returned zero for u8 256, maximum u32 plus one and the width shift.
A boolean initialized by 7 returned true and u32 −1 yielded all ones.
All returned success. No overflow site reached the verifier for the
constant addition. No previous published performance result has been
attributed to this bug.

## Parallel handoff

[inferred] Pin one source snapshot and compiler. Partition by ownership
of state and publication, with one writer per shared interface.
A useful handoff includes an invocable adapter, the remaining Rust
responsibilities, the reference case that would catch the worst
mistake, and the measured cost. A scheduler and a codec can proceed
independently when the buffer lifetime, charge and failure convention
are explicit. Reconcile revisions before adding any results together.
Keep progress on implementation distinct from production adoption.

## Cross-target follow-up

[observed] A review of the usize assumption led to an executed
[width counterexample](0041.003-portable-width.rfc.md). This takes
priority alongside the integer check. The former constant-only
restriction would leave dynamic calls open to disagreement.

[inferred] Adapt existing differential examples for each subsystem. For instance the flex test must
compare each return, remaining charges, reference balance, previous
publication and retry. An unexpected trap aborts that unpublished
job. Exact work on that failed call is unknown, so do not resume
or claim accounting parity. A streaming decoder instead compares
samples, errors, queue state and clock advances. Neither oracle can
substitute for the other. Preserve paired timings against tuned Rust
at both boundaries and publish the outstanding cases with each port.

## Review and decisions

[confirmed] On 2026-12-14 Charlie Cheever selected Laser K for new
work and requested publication to GitHub. The port trials remain
experimental. This decision selects the language direction.

[observed] Each round used the same packet independently for Astra
6.3, Fable through Claude CLI and Neon through OpenRouter. The records
include the input digests. The last round included the new width RFC
after the earlier reviews challenged the constant-only approach.

| Scope | Astra 6.3 | Fable | Neon |
|---|---|---|---|
| Research and first three proposals | [Review](reviews/0041-language142.astra.md) | [Review](reviews/0041-language142.fable.md) | [Review](reviews/0041-language142.neon.md) |
| Revised rules and evidence | [Review](reviews/0041-language143.astra.md) | [Review](reviews/0041-language143.fable.md) | [Review](reviews/0041-language143.neon.md) |
| All four, including native widths | [Review](reviews/0041-language144.astra.md) | [Review](reviews/0041-language144.fable.md) | [Review](reviews/0041-language144.neon.md) |

[inferred] These are author decisions after testing. The RFCs remain Draft.

| Change | Decision and evidence |
|---|---|
| [Integer constants](0041.000-constant-checks.rfc.md) | Keep. Correct silent truncation and require explicit wrapping. All 157 existing declarations replayed unchanged. |
| [Floating constants](0041.001-floating-constants.rfc.md) | Revise and keep finite named literals with a rounding check. The same bits on two targets and fewer edit sites justify the limited feature. |
| [Import errors](0041.002-sibling-diagnostics.rfc.md) | Keep. Identify the failing argument or result of a visible function. Private names still appear absent. |
| [Width choice](0041.003-portable-width.rfc.md) | Keep fixed widths by default and the [checked adapter](../examples/counts/README.md). Withdraw the constants-only workaround. |
| [Target-sized integers](0041.004-target-sized-integers.rfc.md) | Revise and keep for standalone modules with an explicit target. Portable byte counts stay u64. Check each supported width separately. |

[inferred] Neon favored postponing named floats. Astra and Fable
raised conditions on spelling, rounding and use. Reading the original
decimal, rejecting disagreement and testing repeated domain parameters
addresses the observed problem within existing syntax. The trial has
no evidence of a general productivity win. The panel also challenged
the costs of crossing the boundary. Prioritize complete calls with
real ownership and compare to improved Rust before expanding the ABI.

## Build cost

[observed] A release executable with twelve sibling imports had twelve
paired measurements per case after a warmup, with shuffled order and
checked output. Both compilers rebuilt the executable. The edit changed
one provider's constant. Times include the native link. The ranges are
the third through tenth ordered pairwise changes, with negative values
favoring the revised compiler. See Laser-Exact3.ANQppM/language/modules.py.

| Case | Before ms, median | Revised ms, median | Paired median change | Range |
|---|---:|---:|---:|---:|
| Empty cache | 438.10 | 440.24 | +0.8% | −1.3% to +5.5% |
| Warm | 292.03 | 281.39 | −3.7% | −7.6% to +3.8% |
| One edit | 294.22 | 277.34 | −3.6% | −10.0% to +0.8% |

[observed] This compared the package of changes before a final duplicate
diagnostic cleanup. All three ranges include zero. A small local build
cannot establish the Exact3 incremental goal or a comparison with Rust.

## Starting point for the next coordinator

[observed] The compiler suite at 2dfbe18 passed 292 tests, with seven
ignored. The [combined framework overlay](../examples/exact3/README.md)
on Exact3 `d446a92f8d1c2ada8818030356a47d1a8decef19` passed 1,075
checks with 38 ignored. The additional unit_throughout audit failed
with the same five findings as stock Rust. The [game checkpoint](../examples/game/README.md)
is separate. A fresh native spatial replay matched 300,000 transformed
boxes and 100,000 mixed queries, including the signed-zero cases.
The game release layout assertion still fails in both builds. Sixteen
game Rust files have partial experiments, one has an adapter and 2,069
are untouched. No whole Rust crate has been replaced.

[inferred] Pin the K commit and the Exact3 revision above. Reproduce
one integrated comparison before splitting new work. Assign complete
ownership boundaries. Keep the placement extension separate until
failure accounting is resolved. Refresh spring and column costs after
their revisions. Start game profiling with the grid and predicate calls.
Keep the Rust path available until every primary comparison clears
parity, including uncertainty and memory cost. Further experimental
ports can proceed after correctness, ownership and baseline measurements.

## Language priorities for the next ports

[inferred] Begin independent experiments on one pinned compiler. The
[width trial](0041.004-target-sized-integers.rfc.md) removes the silent
mismatch for the supported cases. Keep ordinary shared interfaces
fixed-width. Have the first team that actually needs a continuing writer
try the [record import design](0040.001.000-native-record-imports.rfc.md)
with an opaque state and checked constructors. Measure how much packing,
reconstruction or repeated work this saves. Keep scalars or a local
helper when they suffice.

[inferred] Prioritize recoverable failure for stateful owners. Return
ordinary refusal, progress and remaining credit together. Test cancellation
and retry with the original Rust owner. Throw away unpublished work after
an unexpected trap. [Flex](0040.002-editable-records.rfc.md#trial-disposition)
shows why reading mutated state on that path is unreliable. Keep a single
owner for release, publication and cleanup until a particular port
demonstrates equivalent lifetimes. These questions can be addressed on
the affected subsystems while other teams port independent work.

## Native port repairs

[observed] On 2026-12-15 the plan/schema probe from port 4c2a6677
pushed a u64 into a one-byte arena in both C builds at c0cffe59.
Pilot refused. After filling 128 slots in a 1032-byte arena, C refused
slot 129 and Pilot accepted it. The inline capacity ignored the budget
and heap growth charged the entire doubling. Constrain the capacity in
both places, counting complete aligned elements. Keep zero unlimited
and leave the length and contents intact on refusal. Pilot checks
multiplication and reserves fallibly. The fast path still compares
length with capacity. See the [runtime](../crates/laser-emit-c/src/rt_h.rs)
and [driver regressions](../crates/laser-cli/tests/outcomes/native.rs).

[observed] Apple ar rejected the D flag. Two native archives made
with rcs and ZERO_AR_DATE=1 from the same object dated 2007 then 2012
were byte-identical and linked. The [native driver](../crates/laser-emit-c/src/cc_driver.rs)
uses that combination on macOS. The ThinLTO path retains its explicit
llvm-ar requirement. Repeating the base/order release build with
/usr/bin/ar also gave byte-identical archives.

[observed] The C type fallback for i64 and bool slices selected a
read-only byte pointer. In a scratch copy of base/order at 4c2a6677,
using i64 keys directly, removing the unsigned casts and adding a
negative key below i32 minimum passed three tests in Pilot, both
native modes and Wasm. The lane's Rust driver passed 3,000 permutations
and 9,000 searches with direct signed slices. The regression also calls
the generated Rust wrapper with i64::MIN and checks neighboring slots
of editable i64 and bool slices. These are correctness results only.

## Counted field bounds

[observed] At the same port revision, deleting four explicit width
locals from plan/schema rows reduced Lean approvals from 900 to 272
of 935 sites. The [checker](../lean/LaserCheck/LaserCheck/Checker.lean)
requires a stable, exactly linearizable upper bound. A direct field
read becomes opaque in the witness. [Field lowering](../crates/laser-ir/src/field_reads.rs)
now captures a direct u32 end field of an eligible copy record on
entry, reusing a surviving guard if possible. Existing guards get
proof slots first. A write invalidates reuse. The body can still
change the record, and while conditions still read it on each test.

[observed] The direct form recovered 900 approvals with 35 residuals.
The one-field sum probe retained its overflow check and failed
no_trap as expected. Exhausting the proof slots still rejected the
cutpoint. The generator compiled for native and Wasm. With a real
32-byte arena in place of the 124-cell preload, the six table tests
against Exact3 fa6a2bcc passed in Pilot and both native modes. Changing
the wire stride, iterator, row count or cell store broke respectively
four, three, five and four tests. The unpatched compiler failed the
rollback test. No production change follows from these results.

## Exact3 correctness reports

[observed] The [port report at 4c2a6677](https://github.com/ccheever/laser/blob/4c2a66775011eb1ac34a64e0082efbec87f74ba0/examples/exact3/feedback/COMPILER-REQUESTS.md)
groups 55 lanes into 43 requests. On c0cffe59 the isolated comparison
and eight in-range forms in 01 passed all three execution modes. The
three invalid forms reported LSR0102, LSR0105 and LSR0106. The two
short windows in that file expect false. [Checked windows](0041.005-byte-windows-and-calls.rfc.md#checked-windows)
instead require a bounds trap, which all modes produced. Check,
verify, build and test rejected both undefined functions, the unknown
method in 02 and a reference to an unimported sibling function.
On 378c10b the C host in 05 returned −5 with the typed slice and
all five budgets in 06 matched explicit integer expectations.

[observed] The [additional driver cases](../crates/laser-cli/tests/outcomes/reports.rs)
cover the following repairs on 2026-12-15.

- For 03 the C emitter prints f32 literals with a float suffix.
  With no outer numeric context a left floating literal takes the
  width of its typed peer. Check the half-ulp tie at one and the next
  representable increment, in both operand orders, keeping f64 separate.
  All four reduced comparisons passed in native, Pilot and Wasm.
  Pilot also implements eager boolean bitwise operations (28).
- For 04 the Wasm link places the stack first. Clang rejects an
  optimized frame larger than the configured stack, by default 65536
  bytes. This is a per-frame diagnostic. It does not establish total
  stack use. The 65552-byte frame failed at default size. With 131072
  or 1048576 bytes and host memory grown to provide an output slot,
  it returned 49. Both separate and inline linker arguments work.
  Unknown Wasm build flags now fail (30).
- For 05 the Rust generator omits both declarations and wrappers
  when no matching type exists. This removes formerly emitted
  signatures using u64 in place of arena and fixed-array storage.
  The C API remains available. Existing one-word frame handles retain
  the unsafe Rust interface.
- For 07 the name table diagnoses both declaration sites before
  elaborating bodies. For 08 record and sum member recovery consumes
  an unexpected keyword. The port's field input terminated with
  LSR0002 under a bounded runner.
- For 19 the freestanding Wasm u64 product uses 32-bit halves.
  Two nonzero high halves imply overflow. Otherwise at most one
  cross term survives. Adding the low carry fits u64. Check that
  high word before writing the result. The linked module has no
  imports. Compare valid products, refusal status and prior output
  against BigInt just below and above the limit in both orders.
- For 32 the native object key now includes function visibility and
  export status. A caller linked after adding the export, failed
  after removal and linked again after a warm restoration.

[observed] A scratch game/math build at 4c2a6677 used Exact3 fa6a2bcc.
All 15 suite tests passed across Pilot and both native modes. The Rust
oracle agreed on 103,512 native and 103,512 Wasm cases, 16,384 downstream
sampling cases, four record schemas, 20,480 codec windows, array checks
and two overflow refusals. The build retained 139 checks of 743.
Evidence lives under Laser-Exact3.ANQppM/compiler-next/finish.EAPQkP/report,
including game6.log, critical6.log, wasm6.log and published/check.log.
These tests establish neither performance parity nor adoption.

## Counted loop expressions

[observed] Request 11 of the [port report](https://github.com/ccheever/laser/blob/4c2a66775011eb1ac34a64e0082efbec87f74ba0/examples/exact3/feedback/COMPILER-REQUESTS.md)
covered 31 lanes. The [loop lowering](../crates/laser-ir/src/elaborate_stmt.rs)
captures a u32 end that is hard to linearize or that the body can
change. It evaluates a checked start before the end, including when
the end calls a helper that edits the start variable. The [write
walk](../crates/laser-ir/src/loop_writes.rs) also drives the verifier.
Simple stable linear forms retain their original guards. A captured
end, including an ordinary call result, gets a spare proof slot after
user values, contract results and field snapshots. A full pack can
still require a named local or a smaller function.

[observed] On the four original sources, replay now accepts both
spellings of the five ranges with seven of seven approvals each.
For the repeated length and pop example, all three sites pass.
The upper bound after a successful index check can mention length
on both sides. Its coefficients cancel. The [Lean checker](../lean/LaserCheck/LaserCheck/Checker.lean)
still drops that hypothesis on a subsequent edit. Recording the
cancelled names in the [producer](../crates/laser-verify/src/farkas.rs)
keeps later certificate indices aligned. Rust callers should build
linear inequalities with LinIneq::from_terms. The internal occurrence
information is now required as well as the normalized coefficients.

[observed] On the two loops over count + 1, the [witness builder](../crates/laser-verify/src/witness_stmt.rs)
restores the declared range after a successful assignment, including
a constant offset. The subtraction passes. Addition overflow and
both fixed array accesses retain runtime checks. The [driver tests](../crates/laser-cli/tests/outcomes/loops.rs)
exercise count 19, 20 and u32::MAX through the native wrapper. Editing
an arena can change the validity of a later read even when the loop
extent is stable. A clear and partial refill traps. Growth does not
extend the trip count. The [negative certification cases](../crates/laser-cli/tests/outcomes/loops.rs)
retain the shrinking call and the full proof pack. No checker rule
changed.

[observed] The standalone native and Wasm build diagnostics now use
the K declaration and loop lines and name failed callees. A verdict
covers a whole function. The [reporter](../crates/laser-cli/src/feedback.rs)
lists the possible loops and distinguishes a failed callee without
asserting that the caller would pass independently. Native multi-file
builds retain the module and add function names.

[observed] In scratch copies of eight assembled inputs from Exact3
310118ca, removing 61 one-use bound locals produced 267 certification
failures including callers on c3e1cbf. The inputs were location, color,
engine/core/eval, game/audio, game/core/base, game/data, game/input
and the vendor color copy in motion. The direct forms went from
3,949 to 7,679 approved sites out of 11,107 with zero certification
failures. The 21 unmodified comparison inputs retained 11,723 of
15,768 approvals. These are overlapping inputs. These counts measure
proof coverage and say nothing about runtime parity.

## Module graph targets

[observed] Request 10 of the [port report](https://github.com/ccheever/laser/blob/4c2a66775011eb1ac34a64e0082efbec87f74ba0/examples/exact3/feedback/COMPILER-REQUESTS.md)
combined several limits. A complete K record, sum or constant now
suffices for a [declaration file](../crates/laser-syntax/src/compact/mod.rs).
A private type still cannot be imported. A blank file, bare import
or incomplete declaration is still an error.

[observed] A K or Beam entry can select the matching native target or
Wasm32 for a graph of portable modules. [Graph builds](../crates/laser-cli/src/build_cmd/wasm_graph.rs)
use native discovery and existing proof replay across every module.
For Wasm the [driver](../crates/laser-emit-c/src/wasm.rs) gives Clang
one C translation unit per module and places any shim in the entry
unit. Private names stay local. No native object cache is consulted
for Wasm output. The build reports aggregate check counts. The
[CLI tests](../crates/laser-cli/tests/outcomes/targets.rs) cover
duplicate private names, explicit exports, a custom section, calls
through another module, and refusal of a failed private proof after
a successful build. The old Wasm output survives that failure.

[inferred] Keep the [target-sized integer](0041.004-target-sized-integers.rfc.md)
trial separate. Cross-file usize needs a width decision for every
module, interface and witness, including batch replay. The current
graph loader rejects it. Entry-file selection does not change the
surface available to scripts or add K imports from the standard library.

[observed] On port revision [3980f2a7](https://github.com/ccheever/laser/tree/3980f2a7436f7793ce6b18b751389655d471979f/examples/exact3),
six entry graphs built with Lean on native64 and Wasm32. The inputs
were block band edges, grid names, render schedule projection, depth
fit, builders and contract frames. Each trial placed the original
shared declarations and text provider next to the importing files,
without changing the sources. The Wasm modules required zero imports.
Node checked 2,048 calls each for the signed band packer, grid line
encoding, tile bounds in two graphs and frame capacity, plus both
scheduled pass constructors. The capacity comparison used next
power of two and the declared maximum. No adoption or performance
claim follows from these checks.

## Invariants on dynamic loops

[observed] [Requests 44 and 45](https://github.com/ccheever/laser/blob/ff3c572c6e5741613aaaebf9c3cf221f6aa1b16e/examples/exact3/feedback/COMPILER-REQUESTS.md)
arrived while testing 966e659. The earlier closed-call fix diagnosed
the displaced clause as an unknown function. With 966e659 the
[frontend](../crates/laser-syntax/src/compact/statements.rs) leaves the
whole condition of a loop with clauses for Beam to lower. This keeps the
clauses at the head of the loop. Misplaced clauses now have a placement
error. Unknown identifiers in K contracts get normal name lookup.
Requires, ensures and invariants require boolean conditions.

[observed] A loop header containing a call or index can produce a
sequence of statements ending in a conditional exit. Pilot must execute
that guard before checking the invariant on each entered iteration.
The IR carries the length of that prefix, maintained during drop
insertion and field capture. This adds guard_len to the Rust While
variant. The [tests](../crates/laser-cli/tests/outcomes/loops.rs)
cover zero iterations, short circuits, continue, comments, two clauses,
entry failure and preservation failure. A proof obligation still applies
at the loop head. Invariants are proof inputs and Pilot assertions.
An unproved invariant does not automatically create a native assertion
or fail a build that makes no certification claim.

[observed] At Exact3 port 3980f2a7 the route oracle join and device
sources.order produce 2,339 and 2,983 lines. Both pass check, verify,
native and Wasm builds with the original loop spellings. Respectively
1,644/1,896 and 1,183/2,663 sites passed Lean replay. The remaining
checks stay live. One route test and eleven device tests passed all
three execution arms. Replacing depth <= 128 with depth > 0 in
rtJson produced LEAN_CUTPOINT_FAIL at the loop on line 513. Other
unproved clauses, including rtQuoted, gd_replay and gd_sessions,
remain visible. Request 45 was fixed separately in c3e1cbf by giving
the writable row test a separate executable.

[observed] The updated port report also identifies the formula behind
request 03. Using the original sw_compose before 9fe613e08, with only
entry visibility changed, a new sweep compared the script x coordinate
for 300 point sizes (6 through 80.75 by quarters) and 601 widths
(0 through 600 divided by 9) cycling tags 7, 8 and 9. The Rust
calculation was width + max(pt * 0.14, 1.5) * 0.35 at f32 precision.
The 378c10b8-era compiler differed on 8,868 of 180,300 coordinates
on each of native and Wasm. The fix on the compiler branch yielded
zero differences on both. This is a separate grid from the lane's
5,335 mismatches. It checks one coordinate, not full formula layouts.

## Writeback for edit arguments

[observed] At 966e659 a call to bump(edit n: pair.left) passed check
and updated a temporary. Both native and Pilot left pair.left at 4
after a successful increment. The same caller could edit an immutable
input, a let binding and the index of a counted loop. This can hide
a port defect even when every execution arm agrees.

[observed] The [argument checker](../crates/laser-ir/src/elaborate_stmt.rs)
initially required a writable variable or edit parameter in K. It rejected
a value expression, temporary, field, loop index or read-only binding
with LSR1003. The original workaround for an individual field was to
copy it to a var, edit that local, then assign it back. Writable slices
and row views mutate the borrowed contents, so an immutable descriptor
still works. That change preserved Beam call rules.

[observed] The [tests](../crates/laser-cli/tests/outcomes/edits.rs)
exercise local and imported functions including repeated builds,
forwarding, explicit writeback and borrowed slice updates. The same
21 assembled Exact3 inputs used for loop comparisons plus route and
device passed check with no diagnostics. The later
[field argument trial](0043.030.001-field-arguments.rfc.md#commit)
adds checked writeback on normal return in K. See also
[saved views](0041.005-byte-windows-and-calls.rfc.md#lowering-for-inspection)
for the Beam diagnostic.

## Wasm storage

[observed] [Request 09](https://github.com/ccheever/laser/blob/ff3c572c6e5741613aaaebf9c3cf221f6aa1b16e/examples/exact3/feedback/COMPILER-REQUESTS.md)
blocks 17 lanes. The [storage trial](0041.006-wasm-container-storage.rfc.md)
keeps the K owners inside the instance and lets hosts reserve their
own pages. The two reported programs now run without imports. All six
plan/table checks including the original 32-byte rollback pass in Node.
The trial retains Rust for production.

## Scalar operators

[observed] On 9a3ef77 the K expression let n:u32=-1 yielded
4294967295 in both native arms. Pilot reported overflow. A dynamic
unsigned negation had no check site. Mixed float widths, numeric
operators on booleans and a u64 counted-loop limit also passed check.

[observed] The [expression checker](../crates/laser-ir/src/elaborate_expr.rs)
now diagnoses negative unsigned literals and unsupported scalar
combinations. For a computed unsigned value it lowers negation to
checked subtraction from zero. This reuses the subtraction proof,
status and trace in bodies and predicates. A counted loop requires
two u32 bounds. The [tests](../crates/laser-cli/tests/outcomes/operators.rs)
cover u8, u32, u64, a proved zero guard, the reversed guard, native
and Wasm overflow and preservation of the result on error. All 23
assembled Exact3 inputs from the edit check still pass.

## Pilot test costs

[observed] [Request 13](https://github.com/ccheever/laser/blob/ff3c572c6e5741613aaaebf9c3cf221f6aa1b16e/examples/exact3/feedback/COMPILER-REQUESTS.md)
reports twelve lanes splitting tests or reducing Pilot coverage. The
[test command](../crates/laser-cli/src/main.rs) now accepts
--pilot-fuel N or --pilot-fuel=N. Each case receives that many steps.
The default remains 5,000,000. JSON includes pilot_fuel and the number
of cases with fuel_exhausted. Native arms and proof checks are unchanged.

[observed] [Slice views](../crates/laser-pilot/src/slice_views.rs)
hold a range in a shared buffer. They detach before writes. Direct
stores propagate a single element along the existing mutable alias
chain. An edit call can write any part of its view. The caller-facing
Pilot API still takes and returns owned values. The interpreter's new
Val::View variant needs a case in exhaustive Rust matches on Val.

[observed] For local calls the [interpreter](../crates/laser-pilot/src/eval_builtins.rs)
lends a whole container or edited slice to a nested frame after all
argument expressions have run. The caller waits. A repeated argument
gets a separate value. The interpreter restores the loan after checking
postconditions. It never lends caller-owned inputs at the outermost
entry. An ensures failure previously wrote edit parameters back before
reporting a trap. The interpreter now withholds those edits as for
other traps. A host calling native code must still discard its job
on a checked error. No native rollback guarantee follows from this.

[observed] The reported 2 MiB array and 2,048 calls passed in all
three arms in 0.81 seconds versus 46.05 before. Peak RSS fell from
173 MB to 73 MB. The 33,554,432 increment case exhausts the default
and passes with --pilot-fuel 40000000. The Rust-derived game/spatial
replay from [the Wasm trial](0041.006-wasm-container-storage.rfc.md)
passed its two groups of 76 and 75 tests including the graph case
in both. Wall times were 58 and 29 seconds versus 334 and 381.
Peak RSS on the new runs was 280 and 273 MB. These are individual
three-arm runs under varying host load. They include compiler and
native costs. They measure test turnaround only. Regression coverage
includes [fuel limits and aliases](../crates/laser-cli/tests/outcomes/pilot.rs),
a pointer identity check, postcondition refusal and traced edits.

## Record slice input

[observed] The [nested row trial](0040.002.000-nested-row-slices.rfc.md)
implements the record slice part of request 18. K now accepts both
ordinary read parameters and initialized edit parameters on nested
numeric records. The other parts of request 18 concern fixed arrays
and larger scratch. The layout measurement matched Rust, while small
edits regressed. Keep the trial experimental.

## Operand order

[observed] Testing [arena byte loans](0041.007-arena-byte-loans.rfc.md)
exposed an independent lowering error. With an empty arena, the call
before(a.len, a.push(1)) passed 1 as the first argument on both native
builds and Pilot. The [left-to-right evaluation rule](0001.002-fire-language.spec.md#15-determinism)
requires 0. A later operand contributed statements to the enclosing
block before a deferred read of the earlier operand.

[observed] [K lowering](../crates/laser-ir/src/sequence.rs) now binds
affected earlier copy values before such statements. Keep actual
places for moves and edits. Cover calls, constructors, eager binary
operators, indices and fill counts. A checked arithmetic expression
can also trap before the later operand. The short-circuit path stays
separate. [Tests](../crates/laser-cli/tests/outcomes/loans.rs) check
the source answers on native, Pilot and Wasm. Agreement between these
backends alone could not detect this bug.

[observed] In the first workspace run, saving the checked index at+2
before a load in [fragment_batch](../examples/fragment_batch.lsrk)
cost a proof. The verifier omitted the temporary and Lean approved
68/69 sites. Allocate temporary integer bindings only from remaining
slots after lengths, named locals, results, fields and loop ends.
The original test again proves 69/69 and rejects the shortened rows
and weakened guard. No change to the 32-slot limit or Lean rules.

## Feedback on filenames and test output

[observed] On 2cd94a8, request 33 at port/exact3 dafe3507f still
failed in Clang before comparing the byte constant. Request 43
reported a failing count with no name or per-arm results. While
exercising the driver I found its fallback allocated u32 for
both i64 and u8 and it formatted u64 as signed. The
[CLI regression](../crates/laser-cli/tests/outcomes/reports.rs)
uses both widths, full u64 maximum, a false test, a constant
needle and four filenames including a dash and a leading digit.

[inferred] Keep the raw filename for display and file output.
In generated C separate escaped header guards and byte constants
from the conventional names. Encode invalid components as hex
bytes after a distinct marker. Use the same mapping for consumers.
Existing named-module restrictions on experimental routes still
apply. Use the actual integer representation in the test caller
and prototype. Reject unsupported test result types. Report failed
test names and all three answers, including process success, in
a failures list alongside the existing counts. Keep the human
diagnostic. A passing result still requires a true bool or zero
integer and agreement of the three arms.

## Missing fields and literal lengths

[observed] During the local array negative controls I found that
on 2cd94a8 a function returning n.missing with n of type u32
passes check and build --release --lean. Both native test arms
compare the result equal to zero. Pilot reports an unsupported
operand. In a second case the generated C compares zero with
three for b"abc".len == 3. The [field branch](../crates/laser-ir/src/elaborate_expr.rs)
could return a recovery hole with the expected type, with no
diagnostic. A length from a byte literal lacked a lowering case.
Integer casts from a slice also passed the front end.

[inferred] Reject unknown fields in K even in unobserved bindings,
entry guards and postconditions. Require any K expression recovered
as a hole to be accompanied by a compilation error. Compute byte
literal length from decoded bytes, including interior zeros. Permit
the integer inputs and ordinary boolean conversions that both
execution paths implement. Reject aggregate, floating and boolean
sign-extension operands to these integer operations. Leave dedicated
float conversions unchanged. The [regression](../crates/laser-cli/tests/outcomes/operators.rs)
exercises all test arms, native and Wasm builds, warm invalidation
and re-entry after a failed build.

## Array values in argument order

[observed] While testing request 18 on 9d7587d, a by-value
FixedArray argument read a later argument's edit. With a[0]
initially 11, before(a:, x: change(edit a:)) returned 79.
change stores 77 and returns 2. before returns its first
element plus x. The [operand order](#operand-order) requires
13. The same experiment with a direct set, a call through a
mutable slice and a short-circuited set each read 77 instead
of 11 in Pilot and both native builds. An explicit let copy
before the edit returned the expected value.

[observed] [Operand sequencing](../crates/laser-ir/src/sequence.rs)
omitted scalar fixed arrays from eligible Copy inputs. The
loop write visitor deliberately ignores element stores because
they preserve lengths. Its new operand mode visits field writes,
element stores and writable loans inside conditional paths too.
The [regression](../crates/laser-cli/tests/outcomes/loans.rs)
checks arrays on both sides of the 16-byte private argument
threshold in Pilot, both native builds and Wasm. An optimized
Rust caller agrees for 4096 inputs using a by-value Rust array
followed by a mutable borrow.

[inferred] Keep. Bind the affected input before later effects,
leave edit places intact and keep the proof visitor's usual
length rules. An affected array can require another temporary
until optimization. Recheck large argument workloads before
claiming a cost or stack bound.

## Storage read indices

[observed] On 750edac the following test checked, built with
Lean and returned true in both native arms. Pilot stopped at
the read with "expected int, got Float(1.5)". In the generated
C the bounds comparison converted the float to uint64_t and
the read converted it to size_t. The same issue was visible
while trying an array inside an owner for request 18.

```k
pub fn from_array(i:f64) -> u8:
  var a: FixedArray[u8,3]=fixed_new()
  a[1]=71
  return a[i]
pub fn test_fraction() -> bool:
  return from_array(i:1.5)==71
```

[inferred] Keep the existing u32 requirement and lossless byte
read indices. An expected type guides literals but does not
validate a variable or call result. Check the actual index type
before building a K read, including scalar arrays and slices,
little-endian reads, take and tail extents, arena reads and
vector load offsets. Leave stores, row views and Beam unchanged.
Use an explicit conversion when the caller intends one.

[observed] The [regression](../crates/laser-cli/tests/outcomes/operators.rs)
tests ten valid calls and forty invalid combinations. Native
and Wasm builds refuse the float and the corrected source
builds again. All 23 assembled Exact3 inputs still checked with
the same site counts. These results describe those inputs only.
