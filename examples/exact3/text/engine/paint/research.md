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

## Buffer reuse experiment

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

[observed] The [longer rerun](bench.json) used a 24-line cached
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
