# Paint measurements (draft research, LLP 0042)

Scope follows LLP 0041#parallel-handoff and LLP 0041.004#conversions.
Use explicit u32 cursors, checked row loans and staged results. Keep
the Rust baseline through integration, including the budget and the
test-only duplicate work switches. LLP 0037#what-remains-expensive
motivates charging for copies made at the foreign boundary.

## Measurement plan

Compare logical cluster advance in both directions over 4096 glyphs
with three glyphs per cluster, including a short final cluster. Measure
the stock Rust loop, that loop on the same packed representation as
K, the exported K kernel, and K including the adapter copy. Use optimized
native builds, identical input and exact result bits. Alternate order,
drop warmup, retain paired nanoseconds and a repeated Rust control.
Report the median ratio and the range of paired observations. Count
live input and projection bytes separately. An overlapping range or
a loss cannot establish parity. Repeat the integrated workload after
the driver changes. Do not use these runs for adoption.

[observed] The first replay matched 833 vectors and the stock suite.
[Baseline](baseline.json) records 11 pairs per direction. Median K
times including projection were 2.37 and 1.46 times the stock loops
(LTR, RTL). Projection adds 32,768 bytes to 81,920 bytes of glyphs.
The control varies widely. Keep Rust. The cursor records each charged
read before yielding, which lets the end tests distinguish lost work
from wrong output. The first integration retained private Rust state
for every other walk. No reviewer sessions are permitted in this lane.

## Alignment

[observed] K resolves one group at a time and takes 100 combinations
of box and slot alignments through two nested boxes. The original
8 and 64 sibling tests also detect deliberately repeated work. A
parent link replaces the active stack. Rows carry numeric links like
the shared map, using a caller loan because native and Wasm builds
must share the step. Rust supplies storage and the existing layout
resolver for authored percentages and calc. The attachment state is
portable, including ties where the first required height wins.

## Piece publication

[observed] A second replay adds sixteen decorated parent and child
fixtures. They vary direction, clipping, fragmentation and atomic lookup.
K links rows by index, preserves the optional level separately from 255,
ignores repeated descendants and stably merges by source and visual left
edge. Pending runs and fragments use a shared per-line allocation each.
Merging uses 32 u32 heads because each carry doubles the number of rows.
The reader borrows atomic geometry. The adapter currently copies that
projection and owns the backing vectors, including transfer to retirement.
This remains a cost and a limit on the ownership claim.

## Cached lines

[observed] The original fast versus slow test passes through the new
cache admission and glyph emission code. Another 36 recorded lines
compare origin, source ranges, height, baseline and glyph positions.
The line owner calls the shaping provider only for a segment accepted
by K. The adapter copies complete cell and glyph projections and no
longer offers the original allocation-free metrics path. For n cells,
g glyphs and r run slices the live projections alone can cost 20n +
20g + 20r bytes before vector slack and output. Treat this as a memory
regression. The logical pen is unchanged from the paired measurement.

## General walk

[observed] The adapter drives the same K cursor for synchronous and
budgeted painting. The original tests directly overwrite the Rust
ObserveBox view, so the test bridge restores that phase on entry.
The differential replay adds five phase traces for plain text, boxes,
tabs, a newline and a directional mark. Replies for phases that call
other owners are reconstructed from the original transitions. This
checks scheduling and cursor progress independently of final output.
It does not prove that those owners are themselves in K.

## Integrated timing plan

Measure 64 complete layouts of one prepared paragraph per sample.
Use one left-aligned, cached Latin line workload and one mixed-script
break-spaces workload with justification and a tab. Each executable
first computes a reference and checks every timed layout for equality.
Compare that reference across builds outside the timer. Run stock
twice for a control and the staged adapter once per pair, alternating
order for nine pairs after warmup. Count process high-water RSS
including allocator slack, the executable and format buffer. Record
raw nanoseconds and the median and full range of ratios. Shared-host
noise and any observed regressions rule out adoption.

## Buffer reuse before the shared owner

[observed] The first integrated profile separates packing from a
prepacked kernel. The adapter also packed each cached slice twice,
once to measure and once to emit. The [original samples](before-reuse.json)
are the 64-layout control. Retain a single scratch buffer across spans
and reuse the final measured projection for the first emitted span
when the indices agree. Reuse the output buffer too. Decline the fast
path if the two-word projection would exceed the K slice limit.

[observed] The [same short run](after-reuse.json) matched both line
digests. The cached time ratio moved from 1.56 to 1.46 and the mixed
ratio from 1.38 to 1.03. One stock control ratio was 0.084. The noise
precludes attributing either change to reuse. Increase the timed batch
from 64 to 2048 layouts with the same checks, pair order, nine samples
and decision rule. Keep the short series as well.

[observed] The [longer rerun](before-shared.json) used a 24-line cached
paragraph and a 16-line mixed paragraph. Each layout matched in both
builds. Ratios below are elapsed K or adapter time divided by Rust.
Controls compare two stock runs. Ranges are paired observations.
They describe uncertainty on this shared host without assuming that
samples are independent or normally distributed.

| Workload | Pairs | Median | Range | Stock control range |
|---|---:|---:|---:|---:|
| LTR pen against packed Rust | 11 | 1.43 | 1.06–1.45 | 0.98–1.31 |
| LTR with copy against original loop | 11 | 2.21 | 1.87–3.46 | 0.98–1.31 |
| RTL pen against packed Rust | 11 | 1.09 | 0.99–1.12 | 0.39–1.04 |
| RTL with copy against original loop | 11 | 1.37 | 0.40–1.53 | 0.39–1.04 |
| Cached layout | 9 | 1.68 | 1.16–2.99 | 0.86–1.25 |
| Mixed layout | 9 | 1.47 | 0.65–2.60 | 0.46–1.33 |

The integrated reference is the unmodified release package. The
section extracts its cluster loop and also runs it on packed rows.
The repeated control uses the original representation. The K kernel
includes its binding cost. Median peak process memory in bytes was
3,129,344 stock and 3,342,336 adapted for cached layout, 3,391,488 and
3,440,640 for mixed. All three integrated series have identical
reference digests for each workload. The longer samples still do
not establish parity. Keep shipping Rust. An owner that keeps the
projection next to the prepared glyphs could avoid both repacking and
per-span allocations. Measure its retained bytes across edit epochs
before treating that as a win.

## Ownership and evidence before the shared owner

[observed] In the original group run the 1,062 records cover
ten probes. The 29 replay tests also check invalid spans, attachment
order, coverage of cached glyphs and all 24 whitespace and break-kind
pairs. The package tests cover the eight original paint cases. The
probes do not serialize every provider object or all intermediate
states from those eight tests. Their full inputs run through the
staged adapter. The private K session adds three tests for charged
reads, exhaustion, failed replies, cancellation, double release and
four-span publication. It is isolated from the Rust runtime. Its
placement payload IDs require caller-owned arenas and the correct
arena for each tag. A sealed span cannot establish the validity of
an external glyph object.

[observed] All 45 targeted faults failed the replay. A separate
deterministic kmutate sample tried ten faults per implementation file.
Five earlier survivors in the emission and width branches required
tests. A test of kind zero alone still let the alternative kind
change, so the final test covers all 24 pairs. An invalid placement
tag also needed a guard test. Of the final 60, 59 were refused.
The only survivor compares a visual level to 256. Both forms reject
256 because the low bit must be one. That result applies to the original sample only.
These bounded samples cannot establish exhaustive branch coverage.
The instrumented adapter also refused each of 54 skipped calls and
a zero cost substituted after a successful trim step. This demonstrates
use of those entries, with no claim about unported Rust operations.

[observed] The original joined build added the other groups and
one more dependent. Both targets passed Lean certification with zero
counterexamples. Residual checks still execute at runtime. The lead's
base 007 copy matched the published snapshot. For 90 floor inputs the
platform and libm 0.2.16 gave identical extent bits. K uses the
vendored base implementation. Local numeric index trees and stable
linked merges replace the Rust map, deduplication and sorting helpers.
The lead supplies layout units, whitespace, shared types and flow.

## Authoring and review

The four private storage seams are tracked in [BLOCKERS.md](BLOCKERS.md).
Numeric row edits make the poll boundary explicit. Keeping the
one writer per step is useful. Without temporary immutable reborrows
it was easier to pass a copied parent row to the offset helper.
The internal session shows that ownership and release can stay in K
within a single invocation. Linking an existing owner and the layout
resolver is the next experiment. No syntax change is proposed here.
The lane brief forbids reviewers and remote commands. Astra 6.3,
Fable and Neon seats remain open, with no substitutes or rung 4 claim.

## Paint storage follow-up on 3214567e

The pre-edit whole check reproduced 1,062 vectors, 29 replay tests
and 3 session tests on each arm, 45 targeted failures and 54 live
dispatches. The optional joint run finished all 99 tests but read a
newer dispatch manifest at exit. Its event directory contained all
54 names at the baseline commit. The later joint run below includes both the new adapter and its manifest.

A native owner can keep buffers across calls behind a generated
Session. That narrows the earlier blocker. TeInkBank now stores glyph
links, raw offsets, advances, font bits and cluster ends. The provider
can revisit a slot, append a discretionary glyph, clear displaced ink
or drain in visual order. Source clipping runs in K. Native owner
methods refused a requires clause, so decorate checks its index before
editing. The caller still owns the enclosing typed job and queue.
The portable width state persists through the caller as one K record.
It counts eligible leading spaces as the line advances. Rust's separate
counting pass and the per-cell reconstruction of that state are gone.
The focused eight tests and 4,096 generated cases passed. All forty
sampled owner mutations were refused after adding a partially drained
chain followed by another append and a bad index case.

## Cached lines after Update 7

A typed TePaintPair replaces each pair of packed words, so the ABI can address one row per glyph. TePaintCache owns its first span inline. Extra spans still use caller backing. Both directions passed 4,096 generated comparisons and all eight paint tests.

## Alignment after Update 7

The K request names the cell, ancestor or box and the exact backing required. This removes the Rust retry loop and stack indexing. The initial shared TeExtent alias failed with E0609 in walk.rs because its fields are bits. TePaintExtent supplies the numeric fields the unchanged walker consumes. All eight paint tests, 31 portable tests and 4,096 generated extent comparisons passed.

## Published interfaces in the slow candidate

The native owner receives the exact shared sources through the join. A
PaintBank owns one projection per candidate. The shared core lease scopes
that projection only. The external PreparedCore still belongs to the caller.
Cell and column positions are relative to the line's first byte. The slot
pass records levels and styles, and later polls look up cluster positions
and metrics there. Trim publication consumes the completed walk once.
Pending shapes and cancelled jobs now go through shared wait and lease
operations. Shared placement spans track typed output IDs. Published
payloads remain in their host lists. Four K bank tests, eight Rust paint
tests and 4,096 generated slow cases passed.

## Cached safety after the lead publication

K now searches logical clusters and both physical glyph orders. The
owner inserts each visited run, locates the clipped span, and looks up
the needed safety words. Only a rejected cached path can request an
IsolatedShape from shaping. The fast projection borrows its rows from
the same cell, level and source operations and records glyph IDs before
publication. The focused gate passed 32 portable tests, five bank tests,
eight Rust tests and 4,096 generated comparisons.

## Shared group index

The owner opens and closes shared box ranges, records each group and
publishes resolved shifts by inline ID. The portable measurement step
no longer builds a second lookup tree. The owner compiler rejected
fields after methods, so all arenas are declared first. Six owner tests,
32 portable tests, eight Rust tests and 4,096 generated comparisons passed.

## Shared piece keys

The host leases one TePieceKey arena for indices and a separate one on
demand for each member with descendants. Dense handles travel in TeLeaf.
The former local search trees and host Leaf enum are gone. The line
retains one TePlacedAtomic list until publication. Signed-zero merges
follow the host choice and the last one-based visual position can finish
without narrowing 2^32. All eight Rust paint tests, 32 fixed tests and
4,096 randomized interval, split and leaf comparisons passed.

## End publication with the shared trim

The private walk is unchanged. The adapter supplies the final cursor
fields to the native owner and uses the fit, places and hyphen from
te_paint_take. It lends only the row requested by te_end_read. This
avoids a full window copy before the first bounded poll. A focused
4,096-case run compared individual charged reads, restoration, places,
hyphen, space and the skipped position with the stock walk. The
original 10-fault record for ends.lsrk is retained under its original
compiler and joined-input digest, as is the independent session sample.

## Shared owner verification

[observed] The [new run](evidence.json) keeps 1,062 stock vectors
from ten probes. Each native arm and Wasm ran 33 replay cases, three
session cases and 13 more checks of owner methods, guards and signed
zero. The last test takes all four input signs from an optimized Rust
probe on this host. The two targets agree with the host configuration.
There is no measurement on an x86 machine. Five seeded streams compare
a million inputs apiece with stock functions. The streams exercise
metrics and emission, logical pen and clusters, group measurements,
piece boundaries and end walks. They draw from prepared inputs, ranges
and numeric edge cases. A pair of NaNs agrees in the generated numeric
comparisons. Raw glyph words and signed zeros keep their bits.

[observed] A mutation of leading_count first passed all 32 tests. The
new width case distinguishes the skipped leading space from retained
spaces. All 46 targeted mutations now fail. The 200 new samples cover
40 per edited K file, with 145 refused on the initial checks. The
guard tests refused 49 more. A malformed left clip can insert a run
before its lookup fails in a mutant. Using a fresh bank for the right
clip prevents that insertion from masking the second error. The six
[equivalent changes](mutation-survivors.tsv) are scoped to the legal
input domain. The unchanged end and session suites retain ten refused
faults each. These samples cannot establish exhaustive branch coverage.

[observed] Each of the 81 entries has a passing witness, a rejected
skip, a rejected post-call error and a rejected substitution of the
untouched test result. The latter fails on the absent normal return.
A stock test process cannot return the original implementation of a
private K step to the adapter. A false answer substituted after the
marker could escape that check. The end test also rejects a successful
step with cost zero. The [joint build](joined.json) passed 99 cases
per build and recorded all 81 calls. The native owner is built out
of the same shared definitions that the portable join verifies.
[Blockers](BLOCKERS.md) records the change in Lean residuals.

The new evidence supports the operations listed in coverage.csv.
R9 still lacks typed stock substitution at each split ABI. R11
coverage is per family and cannot establish a million independent
inputs for each entry or all provider failures. R12 checks selected
limit transitions and refusal paths. Host indices converted from
usize and the entire spans lent to the ABI still require a bound or
chunking proof. The prepared byte contract alone says nothing about
the cardinality of generated glyph rows. No partial row is promoted.

## Shared owner timings and memory

[observed] The [paired data](bench.json) use the same section and
integrated workloads as the previous long run. The adapter omits
dispatch markers while measuring. Both layout reference digests
match the previous run. Every timed layout matched its reference.
Ratios are elapsed time divided by the Rust time in the same pair.
Ranges are observed minima and maxima. The last column uses the
repeated shipping Rust measurement as numerator.

| Workload | Pairs | Median | Range | Stock control range |
|---|---:|---:|---:|---:|
| LTR pen against equivalent packed Rust | 11 | 1.062 | 1.029–1.346 | 0.989–1.345 |
| LTR with copy against shipping loop | 11 | 1.796 | 1.767–2.697 | 0.989–1.345 |
| RTL pen against equivalent packed Rust | 11 | 1.000 | 0.997–1.004 | 0.996–1.005 |
| RTL with copy against shipping loop | 11 | 1.644 | 1.637–1.651 | 0.996–1.005 |
| Cached layout | 9 | 3.073 | 2.514–4.342 | 0.767–1.040 |
| Mixed layout | 9 | 1.625 | 1.382–1.806 | 0.897–1.111 |

The LTR and RTL sections each hold 81,920 bytes of stock glyphs and
32,768 bytes of projection. Cached median peak RSS was 3,129,344
bytes for stock and 3,358,720 for the adapter, up 229,376 bytes.
Mixed median peak RSS was 3,407,872 bytes in each build. Peak RSS
includes the entire process and cannot identify individual allocations.
The cached control has a substantial order effect. Even the fastest
paired adapted layout took longer on each workload. RTL on prepacked
data alone is a noisy tie. Keep shipping Rust.

A separate integrated profile should measure repeated owner crossings
and the number of bytes copied per prepared window. The host currently
projects a cell into a session and reads back its row to lend a slice
to the portable function. A shared prepared view with range loans would
remove that round trip. Compare retained memory, cancellation on every
poll boundary and both full layouts when those loans become available.
The published owner and typed rows are sufficient to test that design
without a change to K syntax. The missing payload APIs remain with the
lead and the layout owner. No language change is proposed in this run.
