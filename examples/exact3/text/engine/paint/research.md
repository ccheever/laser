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
