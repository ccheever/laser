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
