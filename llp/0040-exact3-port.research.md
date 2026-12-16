# LLP 0040 — Port all Rust in Exact3 to K

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Compiler, Interop, Verification
**Author:** Codex
**Date:** 2026-12-14
**Related:** [Systems architecture](0034-k-systems-architecture.research.md), [Authoring K](0037-writing-k.research.md), [Integrated text](0038-exact3-line-breaking.research.md#shared-box-runs), [Numeric conversions](0040.000-numeric-conversions.rfc.md)

## Scope

[confirmed] On 2026-12-14 Charlie Cheever asked for all Rust in Exact3
to be ported to Laser K before 21:00 Pacific on Wednesday 16 December,
and requested parallel implementation. The scope includes platform
hosts, application code, tooling, tests and the separate game workspace.
A correct experimental port can advance with recorded performance debt.
The [replacement rule](../AGENTS.md#reassess-each-laser-k-port) still applies.

[observed] Laser-Exact3.ANQppM/results/size.txt counts 7,263 tracked
Rust files at 4069962b88, the revision used by the first three authors.
The export matched every source blob. At d446a92f8d, the main revision
from 21:00 Pacific on 14 December, the count is 7,269 files containing
2,773,725 physical lines. Of these, 2,490,967 lines remain after dropping
blanks and lines beginning with // after trimming. This includes braces,
block comments, embedded data, generated code and tests. There are 308
nearest manifest directories and five paths outside them. The two
revisions differ at 126 Rust paths. See results/latest-inventory.json
and results/drift. The new revision is the integration target.

[inferred] Count each subsystem by owned behavior with explicit
remaining host duties. A crate with a Rust implementation hiding
behind a K entry point remains Rust. A K algorithm consumed by a Rust
adapter is partial. Even an empty adapter with Rust tests leaves those
tests to port. Check the source and build inputs again at cutover.
Use a clean snapshot for each integration run. Verify each stage
alone and under actual downstream consumers. Keep a native Rust
control, match inputs and charges and record costs separately from
coverage. Carry the text optimizations, ownership constraints and
fallible paths forward. Do not treat the date as evidence of parity.

## Arithmetic shared across packages

[observed] Layout units and the resumable flex solver independently
needed floating point to signed integer conversion. Flex converts
remaining space back to binary64 before applying a weight and rounding
ties away from zero. Numeric edge behavior is part of the layout, so
the [trial](0040.000-numeric-conversions.rfc.md#numeric-conversions)
uses explicit, typed operations with tests at representational limits.

## Framework coverage

[observed] The [combined experiment](../examples/exact3/README.md)
links the text line engine, style book, grapheme segmentation,
line balancing and shape exclusions with the new layout, color
and motion work. All of these have Rust owners or consumers. The
[game study](0040.001-game-workspace.research.md) tracks the separate
game workspace and its simulation checks.

[observed] A syntax walk at d446a92f8d in results/functions.tsv
found 100,542 bodies including 24,840 with a plain test attribute.
The visitor counts functions, methods and trait defaults and enters
inline modules. Macro expansion and local functions inside function
bodies are outside the count. A filter for simple non-test scalar
signatures found only 920. This describes the input corpus. It
cannot measure the percentage of behavior ported.

[inferred] Prioritize complete operations across one boundary, with
K deciding the work and Rust doing only those host tasks still
required. Reassess what can cross in each direction. Reserve
replacement for an integrated win with the same semantics and no
ownership loss. No whole manifest directory is claimed complete here.
A merged or installed Rust adapter would still count against the goal.

## Combined validation

[observed] The first joined trial passed 765 tests with 38 ignored
across the direct packages, downstream layout and one explicitly
selected 600-tree test. The separate optional Rust float audit reported
19 mismatches against five in the unmodified snapshot. The 14 new
ones were in the shaper and shape adapters. The [inventory patch](../examples/exact3/float-uses.patch)
names the moved reference functions, records the changed Rust uses and
identifies the generated Glyph boundary. It leaves the audit code and
all five unrelated findings alone. The subsequent grid run passed
766 tests with 38 ignored and the initial axes run passed 770 with
38 ignored. Both reproduced exactly the five original findings in
that separate audit. See results/{united,merged,together} and
results/stock/findings in Laser-Exact3.ANQppM. These are overlapping
runs. Do not add them together.

[inferred] The remaining float inventory gap includes the K source
and bindings. A correct inventory should count arithmetic and
conversions at their actual site while identifying shared
representations only once. For now inspect both sides by hand and
keep the stock Rust findings separate from port regressions.

[observed] The first motion combination passed 1,046 tests with 38
ignored. The subsequent flex revision failed the downstream source
scan in exact-layout-block. Its test-only failure injector used thread
local storage inside the production source directory. Moving the
instrumentation into tests/support retains the same ownership checks
and leaves the scanner unchanged. See results/{rehearsal,joint2}.

[observed] The game integration uses the frozen checkpoint from
Exact3-K-Game.jHeLi4 with manifest SHA-256
451736f384a4d97aea15f8f24f4976ad7de7d4fb1464fba6e064575e1393a10c.
The main integration independently rebuilt native bindings and Drift.
All six 600-tick traces including initial state agreed with Rust, and
the pinned hash was 0x7efc745c7cd2ed23. The release subset had 55
passing tests and one ignored. See results/game-native.trace,
results/game-integrated.hash and results/logs/game-native-tests.log.
The [workspace report](0040.001-game-workspace.research.md) records
the separate Wasm and numerical tests. No x86 execution is claimed.
Six files have partial implementations and one hosts an adapter.
No game crate has fully moved. The two game workloads regressed.

[observed] The consolidated axes build in results/frozen passed
1,075 tests with 38 ignored, including the separately selected
600-tree comparison. The separate optional float audit returned
the same five findings as the stock run. The placement successor
remains separate. Streaming music adds four partial game paths
including a test. The second manifest in checkpoint-music has digest
3401b4ca29a0b601901f8ded0450b29b4b8d6594a9911e99caafd542b77fbabe.
The combined delivery has ten partial game files, one adapter and
2,075 untouched Rust files. The independent music replay passed four
release tests and matched the direct and edge comparisons, including
40,960 queue operations and 285,760 ring states. See results/logs/music-replay.log.

[observed] The cumulative spatial handoff is the game revision in
this branch. All 449 manifest entries checked. Its SHA-256 digest is
94c903676e553edaf58a509b7fbdaeb7f37419ef2d7d64aec8b921b415fa6a1a.
The [game report](0040.001-game-workspace.research.md)
covers signed-zero differences across targets and the cost of grid
lookups. The tally at this point is 16 partial files, one adapter,
2,069 untouched and no complete game crate. The release layout
assertion fails in both arms. Keep it visible.

## Layout units

[observed] The [K implementation](../examples/unit/unit.lsrk) owns the
fixed-point operators, saturation, conversion diagnostics, device edges,
integer shares and freeze rounds of layout/unit at d446a92f8d. The
resumable layout/flex solver has different rules. The revised
[adapter](../examples/unit/overlay.patch) keeps public const add and sub
methods in Rust, including direct runtime calls. Operators use K.
Rust retains constructors, accessors, data, diagnostics, packing and
allocation. Both enums map exhaustively. Inputs beyond u32::MAX trigger
an assertion before allocation. The public result lacks a capacity
error. K borrows disjoint buffers for one call. Each share fits i32
because portions are monotone and bounded by the signed total. Flex
sizes clamp to the i32 bounds before returning.

[observed] Lean approved 131/131 checked sites. All 14 exports passed
the compiler's no-trap and no-allocation requests. These checks cover
neither arithmetic equivalence nor the generated boundary. Public modes
above 3 now fail explicitly. Private snapping rounds ties upward. Eight
K checks passed in Pilot, optimized C and ASan/UBSan. All six
[parity tests](../examples/unit/parity.rs) passed with and without
forced checks. Coverage includes downstream const use, 50,000 scalar
tuples, 8,000 pairs of distribution inputs, values just below i32::MIN,
small denominators and ties, large endpoint cancellation, malformed
lengths and dirty reuse. All 12 arithmetic, six audit and one oversized
length test passed in debug, release and no-std configurations. The
ignored workspace audit retained stock's five unrelated mismatches.
The scanner only sees the Rust boundary.

[observed] In Laser-Exact3.ANQppM see unit/protocol.md and
unit/results/{table.txt,kernel.jsonl,block.jsonl}. Each percentage
is the median of 18 shuffled pairs with reversed order, with ranks
5 and 14. Negative favors K. The matched Rust column uses the same
packing and scratch as K, then single-word division after cancelling
common powers of two when the weights fit u64. The scalar and block
controls use stock Rust. Block tree dumps and allocation counts matched.

| Work | vs stock % | vs matched Rust % | stock → K allocations / peak bytes |
|---|---:|---:|---:|
| 256 quantizations and sums | +339.2 [322.7,352.9] | same | 0 / 0 → 0 / 0 |
| 256 ratios and spans | +4.7 [-2.6,10.3] | same | 0 / 0 → 0 / 0 |
| 17 shares | -60.6 [-65.6,-56.2] | +23.1 [7.6,34.2] | 3 / 612 → 1 / 68 |
| 32 flex items | -75.7 [-77.7,-74.0] | -4.8 [-13.5,1.9] | 19 / 2592 → 3 / 800 |
| 63 wide shrink weights | -42.0 [-44.7,-41.0] | -48.8 [-49.7,-43.7] | 18 / 5136 → 3 / 1575 |
| Float, long, nested, narrow blocks | +2.9, +8.7, +11.9, +10.2 | same | unchanged |

[observed] The panel's stronger Rust control reduced a 43.1% flex
advantage over packed i128 Rust to an unresolved 4.8%. A fourth
control cancels the common divisor of wide weights, including their
odd factor. K took **264.3% longer** [236.4,300.0] on that case. All
four controls passed the differential tests. The nested block regression
cleared the noise band [7.0,24.6]. The other block results remain open.

[inferred] Keep the experiment and retain shipping Rust. Try batched
conversions maintaining diagnostics and sequential saturation. Test GCD
cancellation against varied workloads before paying for it everywhere.
Named arguments helped distinguish rounding and sign. Wide products and
remainders needed two words. Two locals let the verifier resolve
division checks left open on record fields. Evaluate a reusable wide
primitive with another consumer before expanding syntax.

## Flex distribution

[observed] The [experiment](../examples/flex/README.md) evaluates
a compact Rust control, one K call per credit and a K loop over
[editable records](0040.002-editable-records.rfc.md#editable-records).
The final example is the loop variant. The single-credit study is
preserved under flex/results in Laser-Exact3.ANQppM. It informed
the loop contract and remains the performance control.

### Charging a batch of flex work

[observed] The revised experiment in examples/flex targets Exact3
4069962b88. General CSS §9.7 distribution passes a mutable slice of the
generated 40-byte records straight from the frame. Each K call borrows
one line and its 80-byte cursor. No wrapper casts, allocation, or
retained loans. Rust still owns admission, CSS inputs, late minima
before the first credit, frame storage, scheduling and publication.
The stack shortcut and synchronous compact items still call scalar K.
Lean approved 31/35 sites. Four checks remain. Neither mutable contents
nor CSS equivalence is formally proved.

[observed] A shared budget cannot be rolled back across polls. The
initial native trial saw progress survive a trap, which is no portable
guarantee. In the revision K checks result signs after explicitly
wrapping each fallible row sum or difference. A signed sum overflows
exactly when like signs produce the other sign. A difference overflows
when unlike signs change the first sign. K returns ordinary status 3
on overflow or 0 for a rejected transition. The raw scalar Boolean
reports false in either case. The checks precede changes for that row.
This arithmetic argument is separate from the Lean approval count.

[observed] Each attempted row or boundary consumes one credit, even on
ordinary rejection. The frame caps the offer by step allowance and
remaining budget and reads progress only after an ordinary return. It
then refuses the entire unpublished job on status 0 or 3. Earlier edits
may survive inside discarded storage. An unexpected native error also
refuses the job without reading cursor, rows or progress. In that case
exact charge is unavailable. Only the ordinary scheduler fallback for
an otherwise idle frame applies (layout/api/src/job.rs, step_frame).
Both runners retire refused work. Overflow maps to InvalidLength(Saturated).
Other failures use the coarse UnsupportedSpace. A DONE phase makes
repeated completed calls free. A zero offer pauses an unfinished line.
The stack charges each step before native work and guards index zero.
The inline fallback returns None. Only total factor conversion and
clamping assume a working ABI. Raw callers must preserve line identity
and cursor history. Public fields and local guards cannot enforce this.

[observed] The panel found a real inline reuse regression. One item of
base 10, grow 1 and shrink 0 solved at capacities 25 then 5 gave 25 then
25 in the first overlay. Preserving the original hypothetical gives 25
then 10, matching Rust, with SimpleItem still 216 bytes. This reproduces
direct reuse, without establishing whether stock scheduling triggers it.
On a synthetic growing line of capacity i64::MAX and base 1, rounded
space reaches 2⁶³. Adding the saturated share fails at credit five.
Checked Rust panics there and optimized Rust wraps to a final size of
zero. The old adapter panicked too. The revised frame charges five and
refuses across every tested split. Stack subtraction MIN−1 now traps
like checked compact Rust, where stock release wraps to MAX and the
first K shortcut returned zero. Main size, two margins and one edge
are i32, bounding one real item's capacity magnitude by 2³³
(layout/flex/src/layout.rs, add_to_line and Phase::Resolve).
There is no corresponding proof for an arbitrarily long line.
The earlier MIN magnitude comparison still follows optimized Rust.

[observed] Both Lean and forced checks matched stock over 4,101 lines
and 1,435,133 credits. For 53 lines, 16,351 split points covered each
prefix against stock and scalar K, zero polls, cancellation, restart,
relocation and completion. Negative controls covered overlapping Rust
loans (E0499), invalid cursors, a rejection after one edit and signed overflows
on attempts two and five. The overlay passed 75 release and 76 debug
tests, the ignored 600-tree comparison and a no_std build. The optional
float audit still has five preexisting findings outside flex and cannot
see K or generated code. The native driver uses -ffp-contract=off.
Only the Apple Arm64 host was executed. A standalone process exercised
all four rounding modes with flush-to-zero disabled and enabled. The
latter zeroed the smallest positive binary32 subnormal. At ±(2⁵³+1),
upward changed the positive share from 2⁵³ to 2⁵³+2 and downward
changed the negative share symmetrically. Calls left FPCR unchanged.
Use nearest-even and gradual underflow. The boundary does not enforce
this environment. A Pilot/native differential remains outstanding.

[observed] On this shared host we timed 18 randomized orders with their
reverses after warmup. Each percentage compares paired times. Ranges
use ranks 5 and 14. We require both ranks outside a duplicate-stock
noise band of at least 3% and all three six-pair groups agreeing.
The Rust control implements the same checked compact protocol with
inlined Rust functions. K links a separate native library.

| Rows | Stock ns | Compact Rust ns | Scalar K ns | Batch K ns | Batch vs stock | Batch vs compact |
|---|---:|---:|---:|---:|---:|---:|
| 3 | 32 | 41 | 80 | 100 | +207% [187,243] | +142% [137,154] |
| 16 | 100 | 117 | 224 | 266 | +164% [156,196] | +125% [116,132] |
| 64 | 732 | 871 | 1460 | 1769 | +142% [138,143] | +102% [100,109] |
| 256 | 1693 | 2021 | 3337 | 3941 | +132% [124,140] | +93% [89,98] |

[observed] With 64 credits per call the revised K took 18–24% longer
than the original scalar K in paired comparisons. Budgets 1 and 4096
also lost. Before the recovery revision, direct synchronous resolve_line_flex on actual compact items took
134–352% longer than stock and 80–148% longer than matched Rust across
the same row counts. Both isolated studies recorded zero allocation
calls on prepared storage.

| Complete LayoutJob | K vs stock % | K vs compact % | Calls | Peak bytes stock / K |
|---|---:|---:|---:|---:|
| Grow 16 | −0.8 [−2.2,+0.6] | +2.0 [+0.5,+3.3] | 143 | 72600 / 72616 |
| Shrink 64 | +0.0 [−2.0,+4.7] | +2.3 [+0.6,+4.7] | 497 | 229296 / 228288 |
| Wrap 32 | −0.1 [−1.7,+1.6] | +0.8 [−0.2,+2.0] | 289 | 131792 / 131296 |
| Cascade 256, budget 256 | +14.4 [+12.6,+15.5] | +14.9 [+12.4,+16.1] | 1713 | 788584 / 788600 |
| Cascade 256, budget 1 | +12.7 [+11.1,+14.3] | +13.2 [+11.3,+16.0] | 1722 | 788584 / 788600 |

[observed] The cascade forces progressive clamping using 32 decreasing
growth weights and maxima across a 256-row line. This exposes a
regression the first three stock comparisons could not resolve. Across
all five complete jobs every arm agreed on each yield, charged and
remaining credits, canonical tree and allocation count. Compact Rust
matched K peak requested bytes.

[observed] The pre-recovery batch copied a 40-byte row through the stack and
calls flex_step on every visit. Clang 22.1.8 replay matched the emitted
Arm64 disassembly. Editing generated C in isolation for a scoped direct
row argument saved 14–22% at budget 64. Forcing inlining saved 11–36%.
Combining both saved 27–36%, increasing object text from 2884 to
3760 bytes. Every arm passed the split suite. The combined control
remained 70–111% slower than stock and 48–56% slower than compact Rust.
These manual edits carry no additional verification.

[inferred] Keep the corrected contract experimentally. Keep shipping
Rust. A scoped row edit would remove repetitive load, edit and writeback
syntax. Measure it against split storage before extending K. The direct
control depends on this step computing all failing arithmetic before
editing. Generic copy elision could expose partial writes. Investigate
specializing by traversal phase and reducing checked arithmetic through
proved input bounds. The separate synchronous path needs its own study.

## Flex axes

[observed] The independent examples/flex_axes overlay replaces the
packing rules in layout/flex/src/alignment.rs at Exact3 4069962b88.
K resolves start and end, baseline fallbacks, static alignment, offsets
and the logical prefix of equal shares. It also handles flex and writing
reversals, ordered saturated edge sums, physical coordinates and stretch
eligibility in geometry.rs. Rust still owns keyword translation, CSS
measurement, sizing, placement scheduling, fragments and the solver.
The separate distribution and axes overlays compose.

[observed] A literal port of the signed i128 numerator was unavailable.
The common u32 count uses a quotient and remainder split in u64. For
larger counts K doubles a reduced residue and conditionally adds the
index for each bit. Positive ties round up in logical order before
reflection. Even negative free space follows Rust's truncation after
adding half. We checked 100,000 signed prefixes, including u64 boundary
counts, against Python arbitrary-precision arithmetic on both Lean and
forced-check builds and the matched Rust control. Extreme artificial
counts test the intended formula beyond the range of a real layout line.
The test does not assert that stock Rust can represent every intermediate
for such counts. Lean approved 21/24 sites. The explicit wrapping
operations in prefix carry no proof of the underlying identities.

[observed] Coordinate conversion uses checked i64 arithmetic before the
final i32 clamp. Overflow refuses the job with Saturated, where optimized
Rust could wrap. The original relative-offset error and this new error
share cleanup. A FragmentArena test drains releases and checks both
take_final ownership and borrowed child answers. Additional tests cover
all writing direction bits, static alignments, negative space, reversed
ties and 4,096 random edge tuples in both orientations. Standalone
tests passed 71 release and 72 debug plus the separate 600-tree test
and no_std build. Combined with batched distribution, 81 release tests
and the 600-tree comparison passed.

[observed] On a shared Apple Arm64 host, 18 randomized orders with their
reverses after warmup gave these paired changes. Brackets are ranks 5
and 14. A resolved change requires both outside the duplicate-stock
band of at least 3% with agreement across all three six-pair groups.
A matched Rust control uses K's same split arithmetic, tags and fallible
signatures inlined in Rust. K links a separate native library.

| Workload | K vs stock % | K vs matched % | Calls | Peak requested bytes |
|---|---:|---:|---:|---:|
| 64 prefixes and around offsets | +16.52 [+11.09,+18.24] | +50.60 [+46.68,+53.93] | 0 | 0 |
| 64 physical points | +80.80 [+66.07,+87.35] | +157.83 [+140.09,+169.42] | 0 | 0 |
| 16 packed points | +74.09 [+69.94,+77.40] | +109.28 [+102.91,+112.78] | 0 | 0 |
| Grow 16 | −0.15 [−2.21,+1.06] | −0.93 [−2.91,+0.68] | 143 | 72600 |
| Shrink 64 | +1.54 [+0.54,+2.41] | −0.51 [−1.46,+0.99] | 497 | 229296 |
| Wrap 32 | +2.81 [+1.33,+3.93] | +0.21 [−0.97,+1.33] | 289 | 131792 |
| Cascade 256, budget 256 | +2.12 [+0.12,+3.03] | −0.36 [−1.53,+1.03] | 1713 | 788584 |
| Cascade 256, budget 1 | +2.30 [+0.54,+3.64] | +1.26 [−0.13,+3.32] | 1722 | 788584 |

[observed] Timings isolate this overlay with distribution left in Rust.
All arms matched allocation counts and peak requested bytes, canonical
trees and each yield's charged and remaining credits. Every whole-job
comparison is unresolved. All three
isolated operations were slower against both controls. The initial
unresolved prefix comparison turned into a measured regression on the
revised guard and coordinate build. The duplicate bands for this rerun
were 3–4.6%. These trials do not isolate a single cause.

[inferred] Keep shipping Rust. Explicit axis names and checked failures
read clearly in K. The bit loop and repeated mapping to raw tags are
more error-prone than the original wide formula and enum patterns.
Investigate a reusable verified rounded multiply-divide and shared
typed tags before replicating this logic. Try combining main and cross
placement work into one K operation while keeping the frame in charge
of publication and cancellation.

### Axes review revisions

[observed] Public prefix calls now require count > 0 and
index ≤ count. Spaced placement requires index < count, including
reversed lines. Even spacing rejects u64::MAX buckets before adding
one. Invalid axis directions are rejected. Tests check generated
ContractViolation errors. Rust still maps each CSS enum explicitly.
The optional build prepends no_std to the generated Rust binding.

[observed] The point calculation now sums the i32 bias terms before
combining them with position. With at most four terms, the bias has
magnitude at most 2³³. Thus only an unrepresentable final i64 coordinate
is rejected. For reversed MIN, zero inner, child 1 and zero origin,
the exact result is MAX, which clamps to i32::MAX like optimized Rust.
Left-associated checked arithmetic used to reject this example. A
final mathematical value outside i64 still refuses, while optimized
Rust may wrap. This is an explicit experimental difference.

[inferred] For a line or container with N ≤ 2²⁸ formatted children
and at most N lines, let M = 2³¹ bound each LayoutUnit magnitude.
The main cursor through a before margin is bounded by 4NM + M,
from at most one size, two margins and a gap per item. Free space has
magnitude at most M + 5NM, using a further edge in extras.
An alignment or automatic margin offset is bounded by that free
magnitude. The sum, plus 4M of physical bias, fits i64. Along the
cross axis the cursor is bounded by 2NM, free by M + 2NM, and
an item delta by 4M. Thus a small valid job cannot trigger the
coordinate overflow. This sufficient bound is not enforced on every
general layout and relies on representable upstream line inputs.
The synchronous vector cap is 16,384.

[observed] The real frame probe forces both coordinate overflow and a
relative inset NaN after a sibling succeeds. An automatic-height root
exercises take_final. A definite-height root exercises the borrowed
answer. In each of four cases the test retains an independent reference,
checks refusal, cancels, drains releases, confirms the original canonical
tree and retires the job a credit at a time. Exactly one reference remains
and releasing it empties the arena. The fault injection is test-only.
A separate differential compiles the original geometry.rs alongside
the candidate. It matched axes, edges and points on 600 combinations of
five writing modes, two directions, four flex directions, three wrapping
modes and five offsets with asymmetric padding and borders.

### Prefix arithmetic argument

[inferred] Write m = unsigned magnitude of free, i = logical index,
n = positive count and 0 ≤ i ≤ n. The target before rounding is
m i = q n + r with 0 ≤ r < n. In the short path the residue product
(m mod n)i is less than 2⁶⁴ because both factors fit u32. Its quotient
plus floor(m/n)i is exactly q ≤ m ≤ 2⁶³. Both the multiplication and
the addition fit.

[inferred] For a processed binary prefix h of m maintain
h i = q n + r, q ≤ h. The empty prefix is zero. For the next bit b
first double q and r. When r ≥ n−r, replace r by r−(n−r)
and increment q. Otherwise 2r < n. For b = 1 add i by the same
carry rule using n−i. The new residue is in [0,n), and q is at most
2h+b ≤ m. Each intermediate quotient is bounded by the new quotient.
All subtractions follow their comparisons, so even n = u64::MAX
uses no overflowing residue addition. The bit shift intentionally
discards the processed top bit. After 64 steps h = m.

[inferred] For nonnegative free, a remainder at least ceil(n/2)
increments q. If q already equals m, r = 0 and it cannot increment.
For negative free, truncating −q−r/n+½ toward zero reduces a nonzero
magnitude by one exactly when r < ceil(n/2). A zero magnitude stays
zero. The resulting signed prefix lies between zero and free, so
reflection also fits. This is a paper argument about the source,
independent of the Lean check-site count.

### Line packing and item placement

[observed] The [placement extension](../examples/flex_placement/README.md)
is separate from the combined build. The panel found unresolved
preconditions at maximum counts, cursor updates before a fallible
relative offset, collapsed error categories and incomplete cancellation
coverage. Preserve this as an experimental alternative only. The
[axes version](../examples/flex_axes/README.md) is the integrated one.

[observed] The placement alternative extends the axes module at
Exact3 4069962b88. It takes one K call per packed line and one per
child, in both the resumable frame and the synchronous shortcut.
K advances the line cursor, stretches lines, distributes automatic
margins, computes baseline and alignment offsets and maps logical
positions to physical points. The synchronous path adds a saturated
origin to an already narrowed coordinate. The frame adds padding and
border before narrowing. A test distinguishes these orders.

[observed] The frame keeps CSS lookup, sizing, fragment borrowing,
relative offsets, scrolling, placement scheduling, cancellation and
publication. One item borrows three immutable records of 96, 40
and 32 bytes. A 24-byte result carries both cursor updates and both
coordinates. No loan survives return. No output from a failed call
is read. The host retains responsibility for valid line and item
history. The API checks the index, count and automatic-margin slots
needed for this item. The reused frame test forces errors while placing
an owned or borrowed child after a sibling. It drains releases and
checks the previous root remains published.

[observed] Lean approved 38 of 59 check sites. Neither the contents
of caller-managed records nor CSS equivalence are formally proved.
On both Lean and forced-check builds, 100,000 line packs and 100,000
placements matched an independent checked Rust implementation.
Placements included 88,348 valid results, 6,778 arithmetic overflows
and 4,874 invalid inputs. This is a matched representation control.
The Rust implementation shares the same prefix arithmetic design.
A separate stock comparison is necessary.

[observed] The placement overlay passed 74 release and 75 debug
tests, the separate 600-tree comparison and a no_std build. With
the revised distribution overlay it passed 84 release tests and the
600-tree comparison. The 12 isolated unit tests also passed on the
checked Rust implementation.

[observed] The isolated timing harness extracted each implementation's
actual pack method and placement arithmetic from Layout::place, passing
prepared Item, Line and Container values. It excludes arena lookup and
subsequent publication, resets the cursors and line sizes for each run,
clones the parent style and consumes every point. The 64-item cases
use four lines, mixed baseline and margin rules and distinct writing
directions. The matched Rust control uses the same checked operations
and record interface with inlined Rust functions. K links a native
library. Complete jobs include tree creation through canonical readback
and destruction. Each arm matched every yield, remaining budget, charge,
canonical tree and allocation count. Measurements on this shared Apple
Arm64 host used 18 randomized orders paired with their reverses after
warmup. Intervals are ranks 5 and 14 of paired percentage changes.
Require both ranks outside the duplicate-stock band of at least 3%
with agreement in all three six-pair blocks.

[observed] Distribution stayed in Rust in the first comparison.

| Workload | K vs stock % | K vs matched % | Calls | Peak bytes stock / K |
|---|---:|---:|---:|---:|
| Row 16 | +122.95 [+105.66,+149.56] | +114.59 [+108.49,+127.18] | 0 | 0 / 0 |
| Auto margins 64 | +115.89 [+106.94,+138.10] | +114.31 [+100.37,+128.16] | 0 | 0 / 0 |
| Reversed 64 | +122.99 [+106.59,+131.41] | +96.76 [+89.34,+122.64] | 0 | 0 / 0 |
| Grow 16 | +3.37 [−4.77,+11.97] | −1.60 [−10.22,+4.12] | 143 | 72600 / 72600 |
| Shrink 64 | −2.92 [−13.49,+18.72] | +0.99 [−9.52,+20.48] | 497 | 229296 / 229296 |
| Wrap 32 | −1.98 [−12.07,+12.51] | +7.77 [−6.69,+13.05] | 289 | 131792 / 131792 |
| Cascade 256, budget 256 | +10.31 [−10.20,+22.86] | +0.59 [−8.24,+8.82] | 1713 | 788584 / 788584 |
| Cascade 256, budget 1 | +3.29 [−4.24,+13.42] | −0.76 [−10.54,+7.91] | 1722 | 788584 / 788584 |

[observed] Placement took 116–123% longer than unmodified Rust and
97–115% longer than the checked Rust control on the isolated subsets.
All five whole-job comparisons remained unresolved, with duplicate
bands reaching 22%. The following separate run also changes
distribution. Here the matched control implements both modules in Rust.

| Workload | K vs stock % | K vs matched % | Calls | Peak bytes stock / K |
|---|---:|---:|---:|---:|
| Grow 16 | −14.41 [−33.65,+15.05] | −11.15 [−29.73,+16.40] | 143 | 72600 / 72616 |
| Shrink 64 | +1.47 [−28.00,+45.58] | −2.87 [−16.01,+23.41] | 497 | 229296 / 228288 |
| Wrap 32 | +7.37 [−15.14,+47.52] | −5.44 [−20.41,+16.91] | 289 | 131792 / 131296 |
| Cascade 256, budget 256 | +18.67 [−0.56,+51.19] | +17.19 [+1.30,+38.72] | 1713 | 788584 / 788600 |
| Cascade 256, budget 1 | +12.48 [−16.23,+19.36] | +19.59 [−22.08,+51.07] | 1722 | 788584 / 788600 |

[observed] The combined run remained unresolved. Duplicate-stock
bands reached 52.5%. This noisy result leaves the earlier regressions
open. The ownership probe now lives in tests/support, separate from
the production source scan.

[inferred] Keep this an experiment. Shipping Rust should stay in place.
The two K functions make the order of alignment and saturation explicit,
but assembling three records at each call is verbose. The object still
calls separate prefix, spacing, cross-delta and coordinate functions.
Reducing boundary crossings alone did not recover performance.
A generated view over existing host fields could reduce repacking.
A line-wide operation needs a credit and ownership protocol for child
answers that can pause. No such operation was tested here.

## Color values

[observed] The [color overlay](../examples/color/README.md) sends the
18 CSS spaces and 15 interpolation spaces through [K](../examples/color/color.lsrk).
K handles the matrices, transfer curves, missing components, premultiplication,
hue arcs, quantization, HDR, syntax, keyword table, serialization and
diagnostic repairs. Decimal conversion uses exact_num. A conversion
can ask the host for up to two vector math replies. That preserves
libm 0.2.16 for powers, cube roots, exponentials, logarithms, angle,
sine and cosine, including the rounding of the HLG white reference.
The host keeps storage and callers. All slices end with the call.
Invalid writes discard the private buffer. Two replies suffice even
for a PQ transfer or a conversion from linear sRGB to polar Lab.

[observed] At 4069962b88, untouched exact-color passed 22 tests. At
d446a92f8d the same tests plus nine boundary tests passed with K in
debug, release and release with forced K checks. They cover primary
matrices, white rounding, signed zero, byte spans, output capacity and sentinels.
Lean approved 554 of 554 safety sites in 88 functions. The
[witness](../examples/color/parity.rs.in) plus 30,000 mutated CSS
strings and 112,960 generated cases produced 261,977 identical
output lines against shipping Rust. In addition to 32,768 randomized
robustness mixes, the witness exercises all 256 pairs of parsed missing
masks over all 15 spaces and four arcs. A separate 26³ grid of edge
triples gave 738,192 matching conversion and hue results on the pin.
The generated C with ASan and UBSan passed the 31 tests plus the
witness with 30,000 mutations. The Rust host ran without sanitizers. It compares binary64 values with all
NaNs canonicalized, keeps signed zero and checks CSS strings and
diagnostics. This single Apple arm64 comparison and the Lean safety
checks do not prove numeric equivalence. The generated cases first
caught 64 divergences on negative zero. Rust on this host normalized
chroma to positive zero in Lch and Oklch. The grid caught another
72 differences in Hsl and Hwb. K now matches arm64 Rust on opposite
zero signs for minimum and maximum. Other targets remain untested.

[observed] Two unexpected results are shared by both implementations.
The midpoint of two hsl(none 100% 50%) endpoints along the longer arc
is cyan. At weight one, an opaque linear sRGB black interpolated to
red with alpha 2⁻⁵⁵ yields alpha zero and red 2⁻⁵⁵. Preserve both here
and resolve their contracts separately.

[observed] Laser-Exact3.ANQppM/color contains the inputs, logs and
raw timings. Each optimized arm runs the same public calls. The K arm
includes the adapter. Uppercase and mixed inputs enter the differential
test. The timed keyword case uses lowercase names. Compare 18 randomized
rounds paired with reversed arm order per workload. Ranks 5 and 14
must clear the larger of 3% and the absolute control ranks, and the
three six-round medians must agree. The control is a second process of
the shipping Rust binary. Negative favors K. Times are per operation,
calls include Rust reallocations, and peak requested bytes are above
the starting live count for each batch in a separate run. Live counts
returned to baseline throughout. Benchmark Mach-O __TEXT increased by
32,768 bytes. Clang 22 reported 672 bytes for the largest static
frame in a separate -O3 build of the generated C, color_convert.
This excludes callees and the Rust stack. The revised harness consumes
all components or text bytes. Mixing and the pipeline cross eight
inputs with eight partners and four spaces. HDR uses linear-light
channels and includes super-white values.

| Workload | Rust ns | K ns | Δ % [5, 14] | Noise ±% | Calls Rust → K | Peak B Rust → K | Result |
|---|---:|---:|---:|---:|---:|---:|---|
| keyword | 75.9 | 21.3 | -71.4 [-73.0, -71.0] | 3.4 | 2 → 0 | 40 → 0 | faster |
| parse | 111.2 | 97.4 | -13.1 [-16.2, -11.6] | 3.8 | 3 → 0 | 159 → 0 | faster |
| pixel | 143.8 | 218.5 | +49.5 [+43.6, +54.7] | 3.8 | 0 → 0 | 0 → 0 | slower |
| hdr | 201.0 | 222.8 | +14.2 [+6.7, +19.4] | 6.4 | 0 → 0 | 0 → 0 | slower |
| mix | 305.4 | 446.9 | +42.2 [+33.4, +47.6] | 5.0 | 0 → 0 | 0 → 0 | slower |
| pipeline | 671.9 | 808.9 | +19.2 [+17.0, +24.9] | 7.8 | 6 → 0 | 159 → 0 | slower |
| serialize | 289.5 | 217.4 | -25.5 [-27.1, -22.5] | 4.0 | 8.875 → 4.875 | 117 → 164 | faster |
| refusal | 432.9 | 236.3 | -45.9 [-46.7, -44.6] | 4.6 | 14 → 2 | 380 → 38 | faster |

[observed] The pipeline parses two colors, mixes them and emits an
sRGB pixel. All the timing rows compare with shipping Rust, whose
algorithms and allocations can differ from those in the mixed build.
There is no separate Rust implementation of the K protocol here.
The measurements identify end-to-end costs without isolating the ABI.
The initial version with Rust serialization and repairs averaged 8.875
and 8.25 allocation calls respectively. Moving those decisions into
K with a combined host number buffer cut the counts. Serialization
peak live bytes went up. See baseline/table.md.

[observed] A separate instrumented binding counted calls per operation.
Entries include math replies. Each reply consumes one or more results
from libm, counting sine and cosine separately.

| Workload | K entries | Replies | libm calls |
|---|---:|---:|---:|
| pixel | 4.75 | 1.75 | 4.75 |
| hdr | 3 | 2 | 6 |
| mix | 10.24 | 4.49 | 10.82 |
| pipeline | 18.24 | 5.49 | 13.66 |

[observed] No timed case returned a request with zero scalar operations.
Skipping empty requests alone cannot explain or close these gaps.
The adapter now checks representability before allocating repair
buffers. A reduced-width fixture tests the capacity calculation. Pixel
output has its own record. Removed two unused phases and added arm64
layout, tag and interpolation capacity guards.

[inferred] Keep this as an experimental overlay. Named arguments
helped with three-channel arithmetic. A checked scalar host-call
interface for pinned math is worth investigating before changing
general optimization policy. The manual operation tags and split
formulas were time-consuming. Measure a batched adapter and the same
two-stage protocol in Rust before attributing the math gap to calls.
No new syntax is required by the present implementation.

[observed] This is a partial port. The [adapter](../examples/color/overlay.patch)
still uses Rust public types and metadata, ABI conversion, math
dispatch, the original tests, strings, profile selection, trimming,
diagnostic messages, mixed-percentage text repair and decimal I/O.
The slice ABI cannot represent input beyond u32::MAX bytes, so such
input can be rejected even where Rust could accept it. Space and
hue tags depend on enum order. Rust remains the shipping implementation.

[observed] Follow-up for Fable and Neon. The discarded transfer
phases were DECODE_SINGLE and ENCODE_SINGLE. Size assertions emitted
by the bindings put ColorStep and ColorEndpoint at 48 bytes each.
Separate probes (fable.in, extra-check.sh) through stock, release K
and forced K agreed on 16 MiB padding in rgb and its diagnostic,
all-none display-p3-linear, a four-part HSL repair and 1,512 matrix
and threshold outputs. The checks exercise transformed values. A
coefficient-by-coefficient inverse audit remains open. Parser adapters
generally collapse K errors to absence. Serialization and arithmetic
instead expect success. Neither policy constitutes a portable error
contract. The timing sample uses one long-lived process per arm,
excluding between-launch variance. There is no allocation-matched
Rust control even where allocations explain a plausible advantage
for K. The other open controls are Rust with the same cached chroma,
matrix constants and continuation protocol, target execution beyond
Apple arm64, and a representative integrated consumer.

[inferred] The representation work is the principal authoring cost.
K's named arguments make matrix stages clear. Maintaining packed spans,
operation tags and space-number tables across two languages demands
additional layout and discriminant tests. A checked scalar call to
a pinned math operation would let K own a complete transfer without
splitting it into request records. Measure that with fixed rounding
and contraction policy. For a second trial, compare an immutable table
against the generated keyword branches on mixed-case hits and misses,
including text size. The panel's min/max and copysign suggestion needs
a declared choice on signed zeros and NaNs before it can replace the
local helpers.

## Grid placement

[observed] The [K code](../examples/grid/grid.lsrk) moves line and
span resolution, group ordering, sparse and dense cursor decisions,
probe and mark loops, per-word masks, cleanup quotas and automatic
repeat requests from d446a92f8d into K. A sparse read pauses before
paying for that cell. The next call resumes the same 64-cell credit.
The [adapter](../examples/grid/overlay.patch) owns phase dispatch,
host styles and nodes, vectors, coverage and cursor maps, sparse storage,
retirement and BoxGeometry length resolution. Rust still splits strings,
stores names and expands groups. K scans template boundaries, checks
area rectangles and resolves named pairs. No pointers survive a call.
The three source files still have about 1,000 lines of Rust before
their original tests. Sizing and final positioning remain in Rust.

[observed] The [differential tests](../examples/grid/parity.rs)
reproduced the panel's refusal mismatch. The 1×1 grid with a two-track
limit ended at [1,1] in K versus [2,1] in Rust. The registered solver
refuses immediately. K now commits the first axis before validating
the second. The negative-start variant and retirement agree too. Both
mark and probe reject malformed walks. The host validates a mark action
before storing its mask and publishes bounds from one helper. K checks
parsed edges again before narrowing. Counting breadth comes from i32
LayoutUnit values in tracks.rs. The repeat ABI now accepts i64 directly.

[observed] Twelve differential and boundary suites pass both normally
and with forced checks. They include 256 placements, 256 repeat plans,
18,432 named pairs, long tokens and mapped names across 64 KiB windows,
malformed areas, 70×3 and 3×70 items, a sparse-word read at cell 63,
and retirement after every prefix including exactly 64 cleanup entries.
The template parser rejects the 4,097th fixed track before expansion
and rejects an empty group before division. Trimming leading whitespace
and consuming bracket groups before scanning ensures a valid token
cannot end at byte zero. Seven K groups passed in Pilot, optimized C
and ASan/UBSan. Lean approved 103/103 checked sites. All 25 exports
passed compiler no-trap and no-allocation checks. The host must still
supply reachable states. There is no proof of the cursor protocol,
arithmetic equivalence or machine code.

[observed] All 65 package release tests passed, including the hourly
2,000-item checkpoint case. The 64 ordinary tests passed in debug and
no-std configuration. See grid/protocol.md, grid/src/costs.sh and
grid/results/{table,words_control,names_control}.txt in Laser-Exact3.ANQppM.
Each median and ranks 5 and 14 use 18 shuffled pairs with reversed
order. Negative favors K. The matched optimized Rust arm also combines
masks and reuses one sparse word. Integrated results include tree
creation, the registered solver and deterministic leaves on 192 items.
Canonical trees and spent credits matched. All integrated comparisons
remain open. Every placement comparison with matched Rust lost.

| Case | vs stock % | vs matched % | Whole job vs stock % | Calls, peak bytes Rust → K |
|---|---:|---:|---:|---:|
| Sparse | +46.2 | +45.3 [33.7,64.4] | +2.0 [-0.9,5.5] | 2,285, 524128 → 524192 |
| Dense | +28.6 | +16.7 [12.7,33.6] | +0.0 [-6.1,5.6] | 2,172, 537112 → 537176 |
| Column, one credit | +27.9 | +23.6 [21.6,32.1] | -0.1 [-13.9,12.5] | 2,129, 490992 → 491024 |
| Wide | +10.6 | +22.1 [15.8,29.3] | +0.7 [-6.5,14.5] | 1,411, 437072 → 437136 |
| Auto-fit | +24.5 | +26.6 [19.7,34.9] | +2.5 [-9.3,12.1] | 1,935, 513344 → 513408 |

[observed] Placement allocations matched. Repeat counting took +21.1%
[16.6,31.8], with two allocations and 1,312 peak bytes each. Named
lines took −5.4% [−7.5,−4.1] against stock with 30 versus 286 calls.
K was 9.7% slower [8.5,11.2] when Rust also used a stack array,
at 30 calls and 2,751 peak bytes each. Net allocations were zero.

[inferred] Keep this experiment and retain shipping Rust. Mutating a
walk by exclusive borrow makes partial credit straightforward. Parsing
and resuming a word still require manual numeric tags. Test generated
tagged replies and infallible scalar bindings. Today the host maps
unexpected ABI errors to UnsupportedSpace and assumes positioned line
calls cannot fail. Batch axis and group decisions, preserving the
separate probe and mark credits and every cancellation point.

## Motion values

[observed] The [motion overlay](../examples/motion/README.md) moves
property classification and width, component arithmetic, axis packing,
premultiplied color, canvas spelling, easing and running eased samples
to [K](../examples/motion/motion.lsrk). Mixed colors meet in Oklab
through exact-color. The Rust host resolves held clocks and retains
validation, links, stop storage, public types, animation and engine
state and springs. For piecewise progress Rust handles more than
64 stops, nonfinite stop positions or a NaN argument. K still handles
empty, singleton or descending finite positions and nonfinite outputs.
Nonfinite clocks and unrepresentable canvas spellings retain Rust
fallbacks. K and Rust share numeric tags by convention.
The compound eased sample returns value, velocity and state in one
call. It preserves the central difference step of 1/240 second.
K borrows immutable channels and stop pairs until return. Scratch for
canvas output is exclusively borrowed and only complete strings escape.

[observed] On Apple arm64 at 4069962b88 the original 271 motion tests
passed unchanged. With both overlays enabled 275 passed in debug and
release and with forced motion checks. The four additions test short
output buffers and guard bytes, repeated and oversized stop lists,
central-difference timing, saturated tags and finite values. Lean
approved 97 of 97 safety sites across 39 functions. The
[witness](../examples/motion/parity.rs.in) emitted 53,298 identical
lines with Rust, motion alone, both overlays and both with motion
checks forced. It compares binary64 values with canonical NaNs,
including signed zero, and exercises interruption through the engine.
The Lean checks do not establish semantic equivalence or the safety
of the Rust adapter. A separate [trace](../examples/motion/trace.rs.in)
matches all 9,749 outputs between the original and either overlay
configuration. It compares private velocity, value, encoding flags
and completion at interruptions, delays, held clocks and discontinuities.
It also covers malformed stop lists, including separated duplicates
and 1,024 seeded lists, and a deliberately mixed running transition.
The fast path now explicitly checks matching encodings. Const assertions
pin every property and step discriminant. Debug and forced runs preceded
these adapter guards. Release ran again after them.
Two [negative cases](../examples/motion/rejected.rs.in) produced Rust
errors E0521 and E0499 for an escaping stop borrow and overlapping
mutable scratch. The adapter tests reuse scratch after partial writes.

[observed] Laser-Exact3.ANQppM/motion contains sources, raw timings,
allocation counts and checksums. These are public optimized calls
against shipping Rust. Motion uses the overlay with Rust color.
Both uses the two overlays. Timings include all adapters. Each of 18
rounds uses four fresh processes including a duplicate shipping control,
a warmup and seeded shuffled orders repeated in reverse. Entries report
median ns per operation and median paired percentage changes with
ranks 5 and 14. Negative favors the overlay. The interval must clear
the larger of 3% and both absolute control ranks and the three six-round
medians must agree for a direction. Every timed and counted checksum
agreed. An open result does not establish parity.

| Workload | Rust ns | Motion ns | Motion Δ % [5, 14] | Both ns | Both Δ % [5, 14] | Noise ±% |
|---|---:|---:|---:|---:|---:|---:|
| values | 3.5 | 14.1 | +325.6 [+265.9, +337.5] slower | 14.0 | +321.1 [+270.2, +337.0] slower | 7.2 |
| canvas | 151.2 | 104.1 | -30.4 [-32.3, -29.5] faster | 75.8 | -49.3 [-52.1, -48.4] faster | 6.0 |
| mixed | 228.0 | 262.7 | +8.8 [+5.9, +21.5] open | 346.8 | +53.1 [+43.4, +59.4] slower | 6.5 |
| bezier | 7.8 | 9.4 | +8.0 [+7.0, +16.5] open | 8.6 | +8.0 [+2.2, +21.8] open | 11.2 |
| steps | 3.3 | 7.0 | +95.0 [+57.4, +149.0] slower | 5.8 | +76.7 [+60.1, +98.2] slower | 5.6 |
| piecewise | 8.2 | 33.9 | +304.3 [+292.7, +318.5] slower | 33.2 | +299.3 [+288.1, +314.1] slower | 3.0 |
| engine | 1457.6 | 1552.2 | +3.0 [-9.8, +11.4] open | 1572.8 | +3.5 [+1.0, +7.8] open | 4.0 |
| stack | 101.0 | 103.0 | +2.8 [+0.2, +4.7] open | 74.5 | -27.3 [-33.0, -23.4] faster | 3.9 |
| packed | 27.8 | 25.5 | -8.9 [-11.0, -7.6] faster | 26.5 | -3.2 [-9.5, +0.9] open | 3.0 |
| engine_stops | 1505.3 | 2221.8 | +42.2 [+35.2, +56.3] slower | 2180.7 | +43.9 [+35.1, +49.9] slower | 8.1 |

[observed] Values constructs two byte colors and interpolates. Canvas
parses and serializes legacy colors. Mixed interpolates an sRGB byte
color and an Oklab value and quantizes the result. The piecewise
fixture uses 16 stops. Each engine operation advances and collects a
frame for 24 active transitions across translate, color and opacity.
The engine_stops case alternates steps with 16-stop transitions.
Setup and initial conversions occur before timing. Short timings
on this busy host have broad intervals. Two Rust controls run as
separate workloads in each process. Stack uses a bounded formatter
in place of the shipping formatter. Packed copies stops into a
128-double array and uses a linear scan. Their checksums match
canvas and piecewise respectively.

[observed] Across jobs in the same rounds with the shipping parser,
motion canvas takes 1.9% more time than stock plus the bounded Rust
writer (ranks −4.7 and +5.0%). This leaves the formatting comparison
unresolved. Adding color changes the parser and cuts the paired
difference to −25.3% [−28.6, −21.9]. Motion piecewise against packed
Rust costs +21.2% [+19.0, +24.4]. Both cost much more than reading
the existing Rust stop slice directly. The controls use different
code paths from K and these descriptive ratios span separate timed
jobs, so they cannot isolate call overhead.

[observed] Canvas allocation and reallocation calls per operation
were 4.75 in shipping, 3.5 for motion and 1 for both overlays.
Peak requested live bytes above the starting count were 149, 149 and
23. Both frame cases in all three builds used nine calls and peaked at 2,176 bytes.
Stack used 3.5, 3.5 and 1 calls at peaks of 149, 149 and 23 bytes.
All other cases allocated zero. Live counts returned to baseline.
Mach-O benchmark text was 524,288 bytes in shipping, 540,672 in motion and
573,440 in both. Clang 22 reported 208 bytes as the largest static
frame in a separate -O3 build of generated C. This excludes the host
and nested calls. K currently rejects a slice of stop records. The
host packs validated pairs in a 1,024-byte stack array per call.

[inferred] Keep this partial port experimental. The initial engine
comparison is unresolved. The steps and stops case regresses. Withdraw
the proposal to ship individual property and value operations as foreign
calls. Retain those paths for experiments while moving work into frame
sampling. Adding color can incur multiple pinned math replies per call
on mixed color values. The timings do not isolate that cost. Value constructors and operators pay for
multiple scalar calls, and piecewise easing repacks inputs. Try a checked
slice of layout-compatible records, move the common value operations
inside the caller and repeat with larger stop lists. The Rust controls suggest most of the canvas gain comes from
the formatting strategy. A validated engine could cache borrowed
stops and search for the last matching input. Keep the full scan for
unvalidated public calls with nonmonotone positions. The use of typed return records helped keep the sampled
value and its derivative together. Fallback logic for out-of-domain
inputs and manually mapped wire tags took more work than the arithmetic.

## Spring sampling

[observed] The timing tables and original tests below describe the
first version. The revised [spring](../examples/spring/spring.lsrk)
has 52 of 52 sites approved, a bounded history of 16, malformed
packet checks, masked retries excluded from resting and a test for
independent first rest. It passed 282 standalone and 286 combined
tests, 113,112 public comparisons, three borrow rejection tests and
generated C sanitizer checks. See spring/{test,together,sanitized}.log.
The general Rust control removes the original apparent speedups.
Revised timings, forced checks and private trace comparison remain
open. No performance conclusion transfers between revisions.

[observed] The [spring overlay](../examples/spring/README.md) shares
one evaluation of the pinned basis across the active coordinates of
a release. [K](../examples/spring/spring.lsrk) classifies coefficients,
samples underdamped, critical and overdamped motion, recovers from
overflow, identifies resting components, selects pointer updates and
computes recency-weighted velocity. An overdamped retry mask asks the
host for the alternate basis only when needed. Successful lanes retain
their original bits. A first-rest mask retires each component separately.
The latest first rest wins even when a retired component would move again.

[observed] Rust retains public types, tracker storage and updates,
the clock and first-rest scan, Vec allocation, pinned libm 0.2.16
calls, validation error mapping, keyframe lowering and engine state.
The tracker lends at most 48 stack doubles. Coefficients, basis and
outputs are owned values. No borrowed data survives a call. This is
a partial experimental port.

[observed] On Apple arm64 at 4069962b88, 275 exact-motion tests passed
with spring alone. The spring, motion and color overlays together passed
279 in debug, release and release with forced spring checks. New tests
exercise first rest, isolated retries, overflow at release and pointer
sample replacement. The [witness](../examples/spring/parity.rs.in)
matched 109,015 output lines in shipping Rust and all three release
variants. This includes keyframe offsets and values, engine interruptions,
16,384 generated binary64 input sets and 8,192 pointer updates. NaNs
are canonicalized and both signs of zero retained. Lean approved all
50 portable safety sites in 13 functions. Numerical equivalence and
the native and Rust boundaries remain outside that check.

[observed] Laser-Exact3.ANQppM/spring holds the inputs, raw samples,
memory results and checksum comparison. Compare optimized shipping Rust,
spring alone and all three overlays. For each of 18 rounds launch fresh
processes including a duplicate shipping binary. Warm up, then pair two
orders, one the reverse of the other. Times are median ns per operation.
Negative paired changes favor the overlay. Ranks 5 and 14 must clear
the larger of 3% and both absolute control ranks, with all six-round
median signs agreeing. Every timed and metered checksum matched.

| Workload | Rust ns | Spring ns | Spring Δ % [5, 14] | All ns | All Δ % [5, 14] | Noise ±% |
|---|---:|---:|---:|---:|---:|---:|
| sample | 11.2 | 33.8 | +200.4 [+198.6, +203.9] slower | 33.7 | +201.7 [+198.5, +203.3] slower | 3.0 |
| settle | 4232.6 | 4753.7 | +12.3 [+11.9, +12.7] slower | 4780.1 | +12.8 [+12.0, +13.5] slower | 3.0 |
| keyframes | 8213.1 | 8762.2 | +6.5 [+5.4, +7.2] slower | 8711.2 | +6.1 [+4.8, +6.4] slower | 3.0 |
| velocity | 57.0 | 29.3 | -48.4 [-49.1, -48.0] faster | 29.2 | -48.6 [-49.3, -48.3] faster | 6.5 |
| weighted | 33.8 | 34.1 | +1.1 [+0.7, +1.3] open | 34.1 | +1.0 [+0.5, +1.6] open | 3.0 |
| channel | 48.5 | 45.6 | -6.1 [-6.7, -5.1] faster | 45.5 | -6.3 [-7.0, -5.1] faster | 3.0 |
| batch | 19.1 | 18.9 | -1.2 [-2.7, -0.2] open | 18.9 | -1.2 [-2.6, +0.5] open | 3.0 |
| frame1 | 1243.1 | 1707.7 | +35.3 [+34.5, +40.3] slower | 1892.4 | +52.1 [+49.6, +54.8] slower | 3.0 |
| frame4 | 2129.7 | 1810.2 | -14.7 [-16.0, -13.2] faster | 1998.2 | -5.9 [-6.7, -4.6] faster | 3.0 |

[observed] Sample, settle and keyframes cycle through three damping
regimes. Each frame advances and drains 24 translating nodes, with
either one or four active coordinates. Setup and release are outside
timing. The channel case calls the private four-component solver.
Batch is an out-of-line Rust comparison specialized to the finite
underdamped fixture. It shares the same basis and lacks the general
overflow and recovery path. Weighted is a second Rust velocity
implementation over borrowed events without a temporary Vec.

[observed] Against the weighted Rust control, spring alone took
13.0% less time [−14.1, −11.1]. Against batch, its channel solver
took 138.6% more [+136.9, +140.2]. These are descriptive comparisons
across workloads within rounds. They cannot separate dispatch from
specialization. The comparison with shipping Rust includes a reduction
in repeated math calls as well as language and ABI differences.

[observed] Velocity went from 2.503 allocation or reallocation calls
per query and 128 peak requested bytes above baseline to zero on both
measures. Its packing array costs 384 stack bytes. Keyframes used one
allocation and peaked at 11,312 bytes. Frames used nine calls and
peaked at 2,176 bytes. All other cases allocated zero and no live heap
delta remained. Mach-O benchmark text was 475,136 bytes in every arm.
Clang reported 176 bytes for the largest static frame in a separate
-O3 build of generated C. This excludes callees and Rust stack.

[inferred] Keep Rust in production. Sharing one basis helps the
four-coordinate frame while penalizing the single active coordinate.
Measure cached coefficients and eliminate the extra rest-check call
on scalar scans. Compare an equally general Rust batch before claiming
a language advantage. The simple record return made the normal case
readable. Manually keeping a tagged retry protocol consistent across
two languages and packing pointer data took most of the boundary work.
A checked math import and borrowed slice of compatible records would
help here as in the earlier color and easing trials.

## Column layout

[observed] The table and discussion below describe columns/panel1.
The [revised trial](../examples/columns/columns.lsrk) adds validation
for the peak, phase and counts, checked spacing, a two-run formula
and explicit restart. The adapter no longer silently substitutes a
right-to-left extent. It passed 73 of 73 verification sites, nine
differential groups with and without forced checks and against the
corresponding Rust control, and 22 package tests in each of release
and debug. See columns/results. Ownership fault injection and revised
timings remain open. Do not apply panel1 timings to this code.

[observed] [K](../examples/columns/columns.lsrk) at d446a92f8d chooses
track count, width, offsets, row height, alignment and intrinsic content
sizes. It drives every balancing decision from forced runs to the first
trial, shortage restarts, successful fit, height cap and pass refusal.
The [adapter](../examples/columns/overlay.patch) retains one Rust cut
per run or probe credit. It releases the cut before calling K. The seed
credit borrows a packed run slice synchronously. Rust still owns the
frame, continuations, arena, fragmentation, exact gap sums, style and
metric resolution, spanners, placement, records, publication and cleanup.

[inferred] A run of length R needs max(1, ceil(R/H)) columns to fit
height H. The shipping greedy splitter cannot give a run already at H
another column while any run exceeds H. Thus the least feasible positive
H gives the same tallest share, regardless of ties. All-zero runs give
zero. K needs at most 31 scans, one division for a single positive run
and just the peak once runs reach the column count. The sum of available
inline space and gaps is at most 2³²−2. Multiplication by a u32 index
plus half a u32 count fits u64, allowing single-word offsets.

[observed] [Tests](../examples/columns/parity.rs) compare 16,368 small
splits to greedy, 5,000 run and probe sequences credit by credit, pass
64 refusal, leading margins, 50,000 geometry samples against i128 and
20,000 row and intrinsic cases. All five groups passed with normal and
forced checks and in the Rust control. Seven K groups passed in Pilot,
optimized C and ASan/UBSan. All 22 package tests passed in debug and
release including the deep refusal and restart cases. Lean approved
56/56 sites. Compiler no-allocation and no-trap checks passed on 12
exports. The adapter must supply valid state and matching lengths.
Algorithmic equivalence and native behavior remain unproved.

[observed] Laser-Exact3.ANQppM/columns/{protocol.md,src,results/table.txt}
records 18 shuffled and reversed pairs against shipping Rust and an
inlinable Rust implementation of the packed search and geometry in the
same overlay. Entries are median percentage differences with ranks 5
and 14. Negative favors K. Kernel costs include packing and retirement.
The offset sweep contains 257 positions. Job costs cover tree creation
through completion. Canonical trees and credit trace hashes matched.
Job calls and peak requested bytes matched across all arms. Net was
zero throughout. Matched Rust used the same kernel memory as K.

| Runs / columns or job | vs stock % | vs matched % | Calls, peak bytes stock → K |
|---|---:|---:|---:|
| 1 / 3 | +9.7 [2.3,18.0] | +16.2 [7.4,26.3] | 1,64 → 1,16 |
| 2 / 4 | +77.2 [73.3,84.3] | +6.4 [1.7,11.5] | 1,64 → 1,16 |
| 8 / 32 | −60.9 [−64.6,−58.8] | +3.9 [−6.0,18.4] | 2,128 → 2,32 |
| 16 / 256 | −94.2 [−94.8,−92.8] | +1.5 [−12.2,24.5] | 3,256 → 3,64 |
| 16 / 4 | −52.5 [−54.6,−47.8] | +66.0 [62.6,83.0] | 3,256 → 1,16 |
| Offsets | −64.0 [−64.6,−61.4] | +45.9 [36.5,52.1] | 0,0 |
| Balanced 12 blocks | +9.4 [3.9,17.1] | +6.9 [−5.4,19.8] | 616,36324 |
| Balanced 128 blocks | +0.8 [−4.7,3.4] | −4.8 [−7.6,0.3] | 71919,300004 |
| Forced, one credit | +1.0 [−3.0,5.2] | +4.4 [−10.1,7.6] | 11063,176028 |
| Automatic fill | −3.3 [−9.5,2.7] | +3.1 [−8.6,7.8] | 4216,291812 |
| RTL percentage gap | +6.0 [−8.0,12.8] | +7.5 [−1.8,16.1] | 2917,116564 |

[inferred] Keep the experiment and retain shipping Rust. The larger
splits reward the algorithm. None beats matched Rust under the duplicate
noise gate, and every integrated comparison remains open. Try a small
split shortcut and a cheaper binding for arithmetic. Exclusive edits
make restart state straightforward. Manual tags and unexpected errors
collapsed to UnsupportedSpace complicate the adapter. Splitting a
combined zero-count guard into two branches discharged a division site.
Useful next tests include generated stage tags and proof reuse across
disjunctions.

## Decimal input

[observed] The [reader](../examples/decimal/decimal.lsrk) handles both
formats at the public Exact3 num parser boundary. Results cross as
integer bits with a status for empty or malformed input. It borrows the
input for one call and has no allocator. Rust retains the API, input
larger than the u32 descriptor, formatting and error display. The fast path requires
round-to-nearest ties-to-even.

[observed] Small numbers use one rounded floating operation on exactly
representable factors. For up to 19 significant digits and powers of
ten from −27 to 27 the next path uses a 64 by 64 bit product. Negative
powers truncate a normalized reciprocal. Including the discarded
product half, the error in units of the high word is less than two.
If that uncertainty reaches a half-way boundary, use long division.
The exact path uses the original 800-digit bound plus a sticky tail.
Its two 120-word workspaces hold the numerator and denominator.
Clang's static stack reports on arm64 were 192 bytes for the entry,
608 for decimal_slow and 624 for exact. Those are individual frames.
The two arrays alone need 960 bytes. This exchanges heap pressure for
stack on the rare path.

[observed] The 17 exact-num tests and all eight groups in
[parity.rs](../examples/decimal/parity.rs) passed. Those groups run
with normal and forced checks. They compare both formats against
Rust standard parsing including signed zero and NaN, discarded decimal
tails on either side of the retention limit, exponent boundaries,
malformed input and a seeded sweep of 57 scales. The compiler recorded
79 of 159 sites approved by Lean and emitted 80 checks. This does
not prove correct rounding, the table, the ABI or stack bounds.

[observed] Laser-Exact3.ANQppM/decimal/{bench.rs,time.py,samples.json}
records pre-review release measurements on the pinned snapshot. After a warmup,
each of 18 blocks runs a shuffled order and its reverse. Reported
nanoseconds are medians of the two-run means. Changes use the paired
block ratios, with ranks 5 and 14 as a descriptive range. Both parses
contribute bits to a checksum. The CSS row times one parse through
unmodified exact-color with only the numeric reader changed.

| Work | K ns | Shipping Rust ns | K change | Rust standard parser ns |
| --- | --- | --- | --- | --- |
| Short numbers, both formats | 20.4 | 15.0 | +36.4% [34.2, 41.2] | 10.4 |
| Scientific, both formats | 68.9 | 56.7 | +21.2% [18.8, 22.3] | 18.1 |
| 927 digits, both formats | 11347 | 24592 | −53.8% [−54.3, −53.3] | 251.6 |
| CSS | 123.7 | 112.4 | +10.3% [8.8, 13.0] | unmeasured |

[observed] Repeating the stock binary produced median changes within
1.3%. Separate allocator instrumentation reported zero allocations on
both short workloads in each implementation. Across 512 long pairs,
stock made 13,760 allocations with 3,044 peak incremental live bytes,
K zero. Both CSS runs made 54,000 allocations for 18,000 parses and
peaked at 159 additional live bytes. See decimal/{work,stock}.mem.

[inferred] Keep the experiment and retain Rust. The medium path reduced
the scientific penalty from roughly 771% in the first run. The long
win disappears against the standard parser. A comparison with the same
algorithm in Rust is outstanding. Repeated limb splitting, manual
constants and separate rounding paths are the largest authoring costs.
Try a shared generated table and a tested high-product helper before
changing the language. No new intrinsic is justified by these data.

[observed] Review led to a Rust fallback on native errors and unknown
statuses. Direct calls still treat any such error as a failure. The
independent tests regenerate all 27 reciprocals, exercise the two
ambiguous high words and their neighbors for each scale and check
a 768-digit midpoint with a perturbation at position 802. The earlier
Rust comment understated the maximum by one. Exponent cancellation
after 700,000 zeros gives zero or infinity in both K and the pinned
standard parser despite the mathematical value being one. This is
a compatibility limit. A native sanitizer run exercised 4,608 lengths
and an empty null slice. Directed rounding changed 0.1 in both formats
under downward rounding. See decimal/{check.log,probe.c,probe.log}.
Wasm stack, frequency of fallback and same-algorithm controls remain
open. The long workload includes binary32 underflows.

## Review and decisions

[observed] Each design review used the same input independently for
Astra 6.3, Fable through Claude CLI on the Anthropic plan, and Neon
through OpenRouter. The packet hashes and assessments are preserved
with each review. The reviewers saw intermediate candidates. The
following dispositions use the later measurements and revisions.

| Packet | Astra | Fable | Neon |
| --- | --- | --- | --- |
| Layout numbers | [Review](reviews/0040-numeric132.astra.md) | [Review](reviews/0040-numeric132.fable.md) | [Review](reviews/0040-numeric132.neon.md) |
| Layout units and distribution | [Review](reviews/0040-units133.astra.md) | [Review](reviews/0040-units133.fable.md) | [Review](reviews/0040-units133.neon.md) |
| CSS color | [Review](reviews/0040-color134.astra.md) | [Review](reviews/0040-color134.fable.md) | [Review](reviews/0040-color134.neon.md) |
| Revised compiler and flex | [Review](reviews/0040-rows135.astra.md) | [Review](reviews/0040-rows135.fable.md) | [Review](reviews/0040-rows135.neon.md) |
| Grid placement | [Review](reviews/0040-grid136.astra.md) | [Review](reviews/0040-grid136.fable.md) | [Review](reviews/0040-grid136.neon.md) |
| Flex axes and motion | [Review](reviews/0040-axes137.astra.md) | [Review](reviews/0040-axes137.fable.md) | [Review](reviews/0040-axes137.neon.md) |
| Spring and velocity | [Review](reviews/0040-spring138.astra.md) | [Review](reviews/0040-spring138.fable.md) | [Review](reviews/0040-spring138.neon.md) |
| Decimal input | [Review](reviews/0040-decimal139.astra.md) | [Review](reviews/0040-decimal139.fable.md) | [Review](reviews/0040-decimal139.neon.md) |
| Column layout | [Review](reviews/0040-columns140.astra.md) | [Review](reviews/0040-columns140.fable.md) | [Review](reviews/0040-columns140.neon.md) |
| Flex placement | [Review](reviews/0040-placement141.astra.md) | [Review](reviews/0040-placement141.fable.md) | [Review](reviews/0040-placement141.neon.md) |


[inferred] Keep all port work experimental. Preserve the full target
and count remaining Rust, even where a model suggested dropping the
deadline. A schedule cannot establish correctness or performance.
The fastest new isolated results often come from layout, less work
or avoiding allocation. The advantages shrink or reverse against a
matched Rust control. Do not claim a general compiler advantage.

[observed] Arithmetic review led to direct Wasm word tests, explicit
floating environment requirements and a portable rounding run under
optimization. Layout review restored const operations, exposed a
faster Rust wide-weight algorithm, caught stale hypothetical sizes in
inline flex and required a terminal cursor and progress on refusal.
The two [numeric](0040.000-numeric-conversions.rfc.md) and
[row](0040.002-editable-records.rfc.md) trials record the remaining
trust and portability limits. Color review exposed opposite-zero
results, an allocation before the length check, unreachable transfer
phases and an unfair comparison with allocating Rust. The stock color
endpoint and hue cases are preserved for the equivalence trial.
A source-language fix for those shared behaviors needs a separate
semantic decision.

[inferred] Defer new math imports, exposure of private record schemas
across modules, automatic inlining and native code specialization.
The current evidence favors making one complete call over admitted
data and matching storage and accounting on both sides. Revisit the
language after testing the integrated path. The game study has its
own review and [import proposal](0040.001.000-native-record-imports.rfc.md).

[observed] The placement review led to keeping that extension outside
the combined overlay. The spring and column reviews changed contracts
and fixtures. Their initial performance tables need fresh measurements
on the revisions. The decimal review added an independent reciprocal
check, midpoint and concurrency cases, an environment probe and a
fallback for native errors. These controls can expose a defect even
when a combined build returns the expected result via Rust.

[inferred] Keep all three as partial experiments. Preserve the cheaper
Rust controls for remeasurement. No production replacement follows from
these trials. The [cross-port study](0041-before-parallel-ports.research.md)
collects language changes prompted by the combined evidence.
